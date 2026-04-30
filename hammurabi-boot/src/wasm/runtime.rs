// hammurabi-boot — WASM Execution Engine
//
// Executes the sovereign kernel using the pre-decoded instruction stream
// produced by decode.rs.  All branch targets are pre-computed — the main
// loop is a pure index-driven dispatch, O(1) per instruction, no scanning.
//
// Execution model:
//   - Linear memory:  Vec<u8>, 64KB pages, max 4GB
//   - Value stack:    Vec<Val>, dynamically sized
//   - Label stack:    Vec<Label> tracking block/loop/if nesting
//   - Call stack:     recursive Rust calls (one stack frame per WASM call)
//   - Globals:        Vec<Val> in Instance
//   - Tables:         Vec<Vec<u32>> (funcref tables for call_indirect)

use alloc::vec::Vec;

use crate::HammurError;
use super::decode::{Instr, Val, WasmModule, ConstExpr, ExportKind};
use super::host::HostEntry;

pub const WASM_PAGE: usize = 65536;
const MAX_MEMORY:    usize = 4 * 1024 * 1024 * 1024; // 4 GB
const MAX_CALL_DEPTH: usize = 512;

// ── Instance ──────────────────────────────────────────────────────────────────

pub struct Instance {
    pub memory:  Vec<u8>,
    pub globals: Vec<Val>,
    pub tables:  Vec<Vec<u32>>,
    module:      WasmModule,
    host_funcs:  &'static [HostEntry],
    call_depth:  usize,
}

impl Instance {
    /// Instantiate a module: allocate memory, initialize globals + tables + data.
    pub fn instantiate(
        module: WasmModule,
        host_funcs: &'static [HostEntry],
    ) -> Result<Self, HammurError> {
        // Linear memory
        let pages = module.memory.map(|m| m.min as usize).unwrap_or(1);
        let mut memory = alloc::vec![0u8; pages * WASM_PAGE];

        // Globals (evaluated left to right, no forward references in MVP)
        let mut globals: Vec<Val> = Vec::with_capacity(module.globals.len());
        for g in &module.globals {
            globals.push(eval_const(&g.init, &globals));
        }

        // Tables
        let mut tables: Vec<Vec<u32>> = module.tables.iter()
            .map(|t| alloc::vec![u32::MAX; t.min as usize])
            .collect();

        // Element segments
        for elem in &module.elements {
            let offset = eval_const(&elem.offset, &globals).as_i32() as usize;
            if let Some(tbl) = tables.get_mut(elem.table_idx as usize) {
                for (i, &fidx) in elem.indices.iter().enumerate() {
                    if let Some(slot) = tbl.get_mut(offset + i) {
                        *slot = fidx;
                    }
                }
            }
        }

        // Data segments
        for (_, offset_expr, data) in &module.data_raw {
            let offset = eval_const(offset_expr, &globals).as_i32() as usize;
            let end = offset + data.len();
            if end > memory.len() {
                return Err(HammurError::MemoryOutOfBounds);
            }
            memory[offset..end].copy_from_slice(data);
        }

        Ok(Self {
            memory,
            globals,
            tables,
            module,
            host_funcs,
            call_depth: 0,
        })
    }

    /// Call an exported function by name.
    pub fn call_export(&mut self, name: &str, args: Vec<Val>) -> Result<Vec<Val>, HammurError> {
        let export = self.module.exports.iter()
            .find(|e| e.name == name && e.kind == ExportKind::Func)
            .ok_or(HammurError::ExportNotFound)?;
        let idx = export.index;
        self.call(idx, args)
    }

    /// Run the module start function if present (called automatically by instantiate).
    pub fn run_start(&mut self) -> Result<(), HammurError> {
        if let Some(fidx) = self.module.start_func {
            self.call(fidx, alloc::vec![])?;
        }
        Ok(())
    }

    /// Dispatch a function call by absolute function index.
    pub fn call(&mut self, func_idx: u32, args: Vec<Val>) -> Result<Vec<Val>, HammurError> {
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(HammurError::CallStackOverflow);
        }
        self.call_depth += 1;
        let result = self.dispatch(func_idx, args);
        self.call_depth -= 1;
        result
    }

    fn dispatch(&mut self, func_idx: u32, args: Vec<Val>) -> Result<Vec<Val>, HammurError> {
        let import_count = self.module.imports.len() as u32;

        if func_idx < import_count {
            // Host function
            let imp = &self.module.imports[func_idx as usize];
            let entry = self.host_funcs.iter()
                .find(|h| h.module == imp.module && h.name == imp.name)
                .ok_or(HammurError::UnresolvedImport)?;
            return (entry.func)(self, args);
        }

        // Local function
        let local_idx  = (func_idx - import_count) as usize;
        let type_idx   = self.module.functions[local_idx];
        let result_arity = self.module.types[type_idx as usize].results.len();

        // Build locals: args + zero-initialized declared locals
        let mut locals = args;
        for &(count, ty) in &self.module.code[local_idx].locals {
            for _ in 0..count { locals.push(Val::zero(ty)); }
        }

        // Borrow the decoded instruction slice.
        // SAFETY: we clone the slice reference — the module is pinned in self.
        let code_ptr: *const [Instr] = self.module.code[local_idx].code.as_slice();
        let code: &[Instr] = unsafe { &*code_ptr };

        self.execute(code, locals, result_arity)
    }

    // ── Execution loop ────────────────────────────────────────────────────────

    fn execute(
        &mut self,
        code: &[Instr],
        mut locals: Vec<Val>,
        result_arity: usize,
    ) -> Result<Vec<Val>, HammurError> {

        let mut stack: Vec<Val> = Vec::new();
        // Label stack: (label_kind, stack_base, branch_target_pc)
        // branch_target_pc: for Block/If/Else = end_idx; for Loop = start_idx
        let mut labels: Vec<(LabelKind, usize, usize)> = Vec::new();
        let mut pc = 0usize;

        macro_rules! pop {
            () => { stack.pop().ok_or(HammurError::StackUnderflow)? };
        }
        macro_rules! i32_pop {
            () => { pop!().as_i32() };
        }
        macro_rules! i64_pop {
            () => { pop!().as_i64() };
        }

        'exec: loop {
            if pc >= code.len() { break; }

            match &code[pc] {
                Instr::Unreachable => return Err(HammurError::Unreachable),
                Instr::Nop => {}

                Instr::Block { end_idx } => {
                    labels.push((LabelKind::Block, stack.len(), *end_idx));
                }
                Instr::Loop { start_idx } => {
                    labels.push((LabelKind::Loop, stack.len(), *start_idx));
                }
                Instr::If { else_idx, end_idx } => {
                    let cond = i32_pop!();
                    if cond == 0 {
                        // Jump to else or end
                        let target = if *else_idx != 0 { *else_idx } else { *end_idx };
                        pc = target;
                        continue;
                    }
                    labels.push((LabelKind::If, stack.len(), *end_idx));
                }
                Instr::Else { end_idx } => {
                    // We're in the true branch; jump past the end of the if
                    labels.pop();
                    pc = *end_idx;
                    continue;
                }
                Instr::End => {
                    labels.pop();
                }

                Instr::Br { depth } => {
                    do_branch(&mut stack, &mut labels, &mut pc, *depth as usize)?;
                    continue;
                }
                Instr::BrIf { depth } => {
                    let cond = i32_pop!();
                    if cond != 0 {
                        do_branch(&mut stack, &mut labels, &mut pc, *depth as usize)?;
                        continue;
                    }
                }
                Instr::BrTable { targets, default } => {
                    let i = i32_pop!() as usize;
                    let depth = if i < targets.len() { targets[i] } else { *default };
                    do_branch(&mut stack, &mut labels, &mut pc, depth as usize)?;
                    continue;
                }
                Instr::Return => break 'exec,

                Instr::Call { func_idx } => {
                    let idx = *func_idx;
                    let type_idx = self.get_func_type_idx(idx)?;
                    let sig = &self.module.types[type_idx as usize];
                    let n = sig.params.len();
                    let mut args = Vec::with_capacity(n);
                    for _ in 0..n { args.push(pop!()); }
                    args.reverse();
                    let results = self.call(idx, args)?;
                    stack.extend(results);
                }
                Instr::CallIndirect { type_idx, table_idx } => {
                    let elem_idx = i32_pop!() as usize;
                    let func_idx = self.tables
                        .get(*table_idx as usize)
                        .and_then(|t| t.get(elem_idx))
                        .copied()
                        .ok_or(HammurError::TableOutOfBounds)?;
                    let sig = &self.module.types[*type_idx as usize];
                    let n = sig.params.len();
                    let mut args = Vec::with_capacity(n);
                    for _ in 0..n { args.push(pop!()); }
                    args.reverse();
                    let results = self.call(func_idx, args)?;
                    stack.extend(results);
                }

                Instr::Drop => { pop!(); }
                Instr::Select => {
                    let cond = i32_pop!();
                    let b = pop!();
                    let a = pop!();
                    stack.push(if cond != 0 { a } else { b });
                }

                Instr::LocalGet(i)  => stack.push(locals[*i as usize].clone()),
                Instr::LocalSet(i)  => { locals[*i as usize] = pop!(); }
                Instr::LocalTee(i)  => {
                    locals[*i as usize] = stack.last()
                        .ok_or(HammurError::StackUnderflow)?.clone();
                }
                Instr::GlobalGet(i) => stack.push(self.globals[*i as usize].clone()),
                Instr::GlobalSet(i) => { self.globals[*i as usize] = pop!(); }

                // Memory loads
                Instr::I32Load    { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I32(r_i32(&self.memory, a)?)); }
                Instr::I64Load    { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_i64(&self.memory, a)?)); }
                Instr::I32Load8s  { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I32(r_u8(&self.memory, a)? as i8 as i32)); }
                Instr::I32Load8u  { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I32(r_u8(&self.memory, a)? as i32)); }
                Instr::I32Load16s { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I32(r_i16(&self.memory, a)? as i32)); }
                Instr::I32Load16u { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I32(r_i16(&self.memory, a)? as u16 as i32)); }
                Instr::I64Load8s  { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_u8(&self.memory, a)? as i8 as i64)); }
                Instr::I64Load8u  { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_u8(&self.memory, a)? as i64)); }
                Instr::I64Load16s { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_i16(&self.memory, a)? as i64)); }
                Instr::I64Load16u { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_i16(&self.memory, a)? as u16 as i64)); }
                Instr::I64Load32s { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_i32(&self.memory, a)? as i64)); }
                Instr::I64Load32u { offset } => { let a = (i32_pop!() as u32 + offset) as usize; stack.push(Val::I64(r_i32(&self.memory, a)? as u32 as i64)); }

                // Memory stores
                Instr::I32Store   { offset } => { let v = i32_pop!(); let a = (i32_pop!() as u32 + offset) as usize; w_i32(&mut self.memory, a, v)?; }
                Instr::I64Store   { offset } => { let v = i64_pop!(); let a = (i32_pop!() as u32 + offset) as usize; w_i64(&mut self.memory, a, v)?; }
                Instr::I32Store8  { offset } => { let v = i32_pop!() as u8;  let a = (i32_pop!() as u32 + offset) as usize; mb(&mut self.memory, a, 1)?[0] = v; }
                Instr::I32Store16 { offset } => { let v = (i32_pop!() as u16).to_le_bytes(); let a = (i32_pop!() as u32 + offset) as usize; mb(&mut self.memory, a, 2)?.copy_from_slice(&v); }
                Instr::I64Store8  { offset } => { let v = i64_pop!() as u8;  let a = (i32_pop!() as u32 + offset) as usize; mb(&mut self.memory, a, 1)?[0] = v; }
                Instr::I64Store16 { offset } => { let v = (i64_pop!() as u16).to_le_bytes(); let a = (i32_pop!() as u32 + offset) as usize; mb(&mut self.memory, a, 2)?.copy_from_slice(&v); }
                Instr::I64Store32 { offset } => { let v = (i64_pop!() as u32).to_le_bytes(); let a = (i32_pop!() as u32 + offset) as usize; mb(&mut self.memory, a, 4)?.copy_from_slice(&v); }

                Instr::MemorySize => { stack.push(Val::I32((self.memory.len() / WASM_PAGE) as i32)); }
                Instr::MemoryGrow => {
                    let pages = i32_pop!();
                    let old = (self.memory.len() / WASM_PAGE) as i32;
                    if pages < 0 {
                        stack.push(Val::I32(-1));
                    } else {
                        let new_size = self.memory.len() + pages as usize * WASM_PAGE;
                        if new_size > MAX_MEMORY {
                            stack.push(Val::I32(-1));
                        } else {
                            self.memory.resize(new_size, 0);
                            stack.push(Val::I32(old));
                        }
                    }
                }

                Instr::I32Const(v) => stack.push(Val::I32(*v)),
                Instr::I64Const(v) => stack.push(Val::I64(*v)),

                // i32 comparisons
                Instr::I32Eqz => { let a = i32_pop!();                         stack.push(Val::I32((a == 0) as i32)); }
                Instr::I32Eq  => { let b = i32_pop!(); let a = i32_pop!();     stack.push(Val::I32((a == b) as i32)); }
                Instr::I32Ne  => { let b = i32_pop!(); let a = i32_pop!();     stack.push(Val::I32((a != b) as i32)); }
                Instr::I32LtS => { let b = i32_pop!(); let a = i32_pop!();     stack.push(Val::I32((a <  b) as i32)); }
                Instr::I32LtU => { let b = i32_pop!() as u32; let a = i32_pop!() as u32; stack.push(Val::I32((a <  b) as i32)); }
                Instr::I32GtS => { let b = i32_pop!(); let a = i32_pop!();     stack.push(Val::I32((a >  b) as i32)); }
                Instr::I32GtU => { let b = i32_pop!() as u32; let a = i32_pop!() as u32; stack.push(Val::I32((a >  b) as i32)); }
                Instr::I32LeS => { let b = i32_pop!(); let a = i32_pop!();     stack.push(Val::I32((a <= b) as i32)); }
                Instr::I32LeU => { let b = i32_pop!() as u32; let a = i32_pop!() as u32; stack.push(Val::I32((a <= b) as i32)); }
                Instr::I32GeS => { let b = i32_pop!(); let a = i32_pop!();     stack.push(Val::I32((a >= b) as i32)); }
                Instr::I32GeU => { let b = i32_pop!() as u32; let a = i32_pop!() as u32; stack.push(Val::I32((a >= b) as i32)); }

                // i64 comparisons
                Instr::I64Eqz => { let a = i64_pop!();                         stack.push(Val::I32((a == 0) as i32)); }
                Instr::I64Eq  => { let b = i64_pop!(); let a = i64_pop!();     stack.push(Val::I32((a == b) as i32)); }
                Instr::I64Ne  => { let b = i64_pop!(); let a = i64_pop!();     stack.push(Val::I32((a != b) as i32)); }
                Instr::I64LtS => { let b = i64_pop!(); let a = i64_pop!();     stack.push(Val::I32((a <  b) as i32)); }
                Instr::I64LtU => { let b = i64_pop!() as u64; let a = i64_pop!() as u64; stack.push(Val::I32((a <  b) as i32)); }
                Instr::I64GtS => { let b = i64_pop!(); let a = i64_pop!();     stack.push(Val::I32((a >  b) as i32)); }
                Instr::I64GtU => { let b = i64_pop!() as u64; let a = i64_pop!() as u64; stack.push(Val::I32((a >  b) as i32)); }
                Instr::I64LeS => { let b = i64_pop!(); let a = i64_pop!();     stack.push(Val::I32((a <= b) as i32)); }
                Instr::I64LeU => { let b = i64_pop!() as u64; let a = i64_pop!() as u64; stack.push(Val::I32((a <= b) as i32)); }
                Instr::I64GeS => { let b = i64_pop!(); let a = i64_pop!();     stack.push(Val::I32((a >= b) as i32)); }
                Instr::I64GeU => { let b = i64_pop!() as u64; let a = i64_pop!() as u64; stack.push(Val::I32((a >= b) as i32)); }

                // i32 arithmetic
                Instr::I32Clz    => { let a = i32_pop!() as u32; stack.push(Val::I32(a.leading_zeros()  as i32)); }
                Instr::I32Ctz    => { let a = i32_pop!() as u32; stack.push(Val::I32(a.trailing_zeros() as i32)); }
                Instr::I32Popcnt => { let a = i32_pop!() as u32; stack.push(Val::I32(a.count_ones()     as i32)); }
                Instr::I32Add    => { let b = i32_pop!(); let a = i32_pop!(); stack.push(Val::I32(a.wrapping_add(b))); }
                Instr::I32Sub    => { let b = i32_pop!(); let a = i32_pop!(); stack.push(Val::I32(a.wrapping_sub(b))); }
                Instr::I32Mul    => { let b = i32_pop!(); let a = i32_pop!(); stack.push(Val::I32(a.wrapping_mul(b))); }
                Instr::I32DivS   => { let b = i32_pop!(); let a = i32_pop!(); if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I32(a.wrapping_div(b))); }
                Instr::I32DivU   => { let b = i32_pop!() as u32; let a = i32_pop!() as u32; if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I32((a/b) as i32)); }
                Instr::I32RemS   => { let b = i32_pop!(); let a = i32_pop!(); if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I32(a.wrapping_rem(b))); }
                Instr::I32RemU   => { let b = i32_pop!() as u32; let a = i32_pop!() as u32; if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I32((a%b) as i32)); }
                Instr::I32And    => { let b = i32_pop!(); let a = i32_pop!(); stack.push(Val::I32(a & b)); }
                Instr::I32Or     => { let b = i32_pop!(); let a = i32_pop!(); stack.push(Val::I32(a | b)); }
                Instr::I32Xor    => { let b = i32_pop!(); let a = i32_pop!(); stack.push(Val::I32(a ^ b)); }
                Instr::I32Shl    => { let b = i32_pop!() as u32 & 31; let a = i32_pop!(); stack.push(Val::I32(a << b)); }
                Instr::I32ShrS   => { let b = i32_pop!() as u32 & 31; let a = i32_pop!(); stack.push(Val::I32(a >> b)); }
                Instr::I32ShrU   => { let b = i32_pop!() as u32 & 31; let a = i32_pop!() as u32; stack.push(Val::I32((a >> b) as i32)); }
                Instr::I32Rotl   => { let b = i32_pop!() as u32 & 31; let a = i32_pop!() as u32; stack.push(Val::I32(a.rotate_left(b)  as i32)); }
                Instr::I32Rotr   => { let b = i32_pop!() as u32 & 31; let a = i32_pop!() as u32; stack.push(Val::I32(a.rotate_right(b) as i32)); }

                // i64 arithmetic
                Instr::I64Clz    => { let a = i64_pop!() as u64; stack.push(Val::I64(a.leading_zeros()  as i64)); }
                Instr::I64Ctz    => { let a = i64_pop!() as u64; stack.push(Val::I64(a.trailing_zeros() as i64)); }
                Instr::I64Popcnt => { let a = i64_pop!() as u64; stack.push(Val::I64(a.count_ones()     as i64)); }
                Instr::I64Add    => { let b = i64_pop!(); let a = i64_pop!(); stack.push(Val::I64(a.wrapping_add(b))); }
                Instr::I64Sub    => { let b = i64_pop!(); let a = i64_pop!(); stack.push(Val::I64(a.wrapping_sub(b))); }
                Instr::I64Mul    => { let b = i64_pop!(); let a = i64_pop!(); stack.push(Val::I64(a.wrapping_mul(b))); }
                Instr::I64DivS   => { let b = i64_pop!(); let a = i64_pop!(); if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I64(a.wrapping_div(b))); }
                Instr::I64DivU   => { let b = i64_pop!() as u64; let a = i64_pop!() as u64; if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I64((a/b) as i64)); }
                Instr::I64RemS   => { let b = i64_pop!(); let a = i64_pop!(); if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I64(a.wrapping_rem(b))); }
                Instr::I64RemU   => { let b = i64_pop!() as u64; let a = i64_pop!() as u64; if b == 0 { return Err(HammurError::DivisionByZero); } stack.push(Val::I64((a%b) as i64)); }
                Instr::I64And    => { let b = i64_pop!(); let a = i64_pop!(); stack.push(Val::I64(a & b)); }
                Instr::I64Or     => { let b = i64_pop!(); let a = i64_pop!(); stack.push(Val::I64(a | b)); }
                Instr::I64Xor    => { let b = i64_pop!(); let a = i64_pop!(); stack.push(Val::I64(a ^ b)); }
                Instr::I64Shl    => { let b = i64_pop!() as u32 & 63; let a = i64_pop!(); stack.push(Val::I64(a << b)); }
                Instr::I64ShrS   => { let b = i64_pop!() as u32 & 63; let a = i64_pop!(); stack.push(Val::I64(a >> b)); }
                Instr::I64ShrU   => { let b = i64_pop!() as u32 & 63; let a = i64_pop!() as u64; stack.push(Val::I64((a >> b) as i64)); }
                Instr::I64Rotl   => { let b = i64_pop!() as u32 & 63; let a = i64_pop!() as u64; stack.push(Val::I64(a.rotate_left(b)  as i64)); }
                Instr::I64Rotr   => { let b = i64_pop!() as u32 & 63; let a = i64_pop!() as u64; stack.push(Val::I64(a.rotate_right(b) as i64)); }

                // Conversions
                Instr::I32WrapI64    => { let a = i64_pop!(); stack.push(Val::I32(a as i32)); }
                Instr::I64ExtendI32S => { let a = i32_pop!(); stack.push(Val::I64(a as i64)); }
                Instr::I64ExtendI32U => { let a = i32_pop!() as u32; stack.push(Val::I64(a as i64)); }
                Instr::I32Extend8S   => { let a = i32_pop!() as i8;  stack.push(Val::I32(a as i32)); }
                Instr::I32Extend16S  => { let a = i32_pop!() as i16; stack.push(Val::I32(a as i32)); }
                Instr::I64Extend8S   => { let a = i64_pop!() as i8;  stack.push(Val::I64(a as i64)); }
                Instr::I64Extend16S  => { let a = i64_pop!() as i16; stack.push(Val::I64(a as i64)); }
                Instr::I64Extend32S  => { let a = i64_pop!() as i32; stack.push(Val::I64(a as i64)); }

                // Float stubs — pop arity from type info would require lookahead;
                // for MVP float ops the arity is 1 (unary) or 2 (binary).
                // Since the sovereign kernel does not use floats, hitting this path
                // is an error. Phase δ can implement if kernel WASM ever needs them.
                Instr::FloatStub => {
                    return Err(HammurError::UnsupportedInstruction(0xFE));
                }
            }

            pc += 1;
        } // 'exec

        // Return top `result_arity` values
        let start = stack.len().saturating_sub(result_arity);
        Ok(stack.split_off(start))
    }

    fn get_func_type_idx(&self, func_idx: u32) -> Result<u32, HammurError> {
        let import_count = self.module.imports.len() as u32;
        if func_idx < import_count {
            match &self.module.imports[func_idx as usize].kind {
                super::decode::ImportKind::Func(ti) => Ok(*ti),
                _ => Err(HammurError::WasmDecode("import is not a function".into())),
            }
        } else {
            let local = (func_idx - import_count) as usize;
            Ok(self.module.functions[local])
        }
    }
}

// ── Label control ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum LabelKind { Block, Loop, If }

/// Perform a `br depth` branch.
/// For Block/If: jump to end_idx + 1 (past the End instruction).
/// For Loop:     jump to start_idx (re-enter the loop).
fn do_branch(
    stack:  &mut Vec<Val>,
    labels: &mut Vec<(LabelKind, usize, usize)>,
    pc:     &mut usize,
    depth:  usize,
) -> Result<(), HammurError> {
    if depth >= labels.len() {
        return Err(HammurError::WasmDecode("br depth out of range".into()));
    }
    let target_depth = labels.len() - 1 - depth;
    let (kind, stack_base, target_pc) = labels[target_depth];

    // Truncate the label stack (pops depth+1 labels for block/if, depth for loop)
    match kind {
        LabelKind::Loop  => {
            labels.truncate(target_depth + 1); // keep the loop label
            stack.truncate(stack_base);
            *pc = target_pc + 1; // re-enter after the Loop instruction
        }
        LabelKind::Block | LabelKind::If => {
            labels.truncate(target_depth);
            stack.truncate(stack_base);
            *pc = target_pc + 1; // jump past the End
        }
    }
    Ok(())
}

// ── Memory access helpers ─────────────────────────────────────────────────────

#[inline]
fn mem_check(mem: &[u8], addr: usize, n: usize) -> Result<(), HammurError> {
    if addr.saturating_add(n) > mem.len() { Err(HammurError::MemoryOutOfBounds) } else { Ok(()) }
}
fn r_u8 (m: &[u8], a: usize) -> Result<u8,  HammurError> { mem_check(m,a,1)?; Ok(m[a]) }
fn r_i16(m: &[u8], a: usize) -> Result<i16, HammurError> { mem_check(m,a,2)?; Ok(i16::from_le_bytes([m[a],m[a+1]])) }
fn r_i32(m: &[u8], a: usize) -> Result<i32, HammurError> { mem_check(m,a,4)?; Ok(i32::from_le_bytes(m[a..a+4].try_into().unwrap())) }
fn r_i64(m: &[u8], a: usize) -> Result<i64, HammurError> { mem_check(m,a,8)?; Ok(i64::from_le_bytes(m[a..a+8].try_into().unwrap())) }
fn w_i32(m: &mut Vec<u8>, a: usize, v: i32) -> Result<(), HammurError> { mem_check(m,a,4)?; m[a..a+4].copy_from_slice(&v.to_le_bytes()); Ok(()) }
fn w_i64(m: &mut Vec<u8>, a: usize, v: i64) -> Result<(), HammurError> { mem_check(m,a,8)?; m[a..a+8].copy_from_slice(&v.to_le_bytes()); Ok(()) }
fn mb<'a>(m: &'a mut Vec<u8>, a: usize, n: usize) -> Result<&'a mut [u8], HammurError> { mem_check(m,a,n)?; Ok(&mut m[a..a+n]) }

// ── Const expr evaluator ──────────────────────────────────────────────────────

pub fn eval_const(expr: &ConstExpr, globals: &[Val]) -> Val {
    match expr {
        ConstExpr::I32(v)        => Val::I32(*v),
        ConstExpr::I64(v)        => Val::I64(*v),
        ConstExpr::GlobalGet(i)  => globals.get(*i as usize).cloned().unwrap_or(Val::I32(0)),
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wasm::decode;

    /// Minimal WASM module: one function that adds two i32s and returns the result.
    ///   (module (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.add) (export "add" (func 0)))
    const ADD_WASM: &[u8] = &[
        0x00, 0x61, 0x73, 0x6D, // magic
        0x01, 0x00, 0x00, 0x00, // version
        // type section: func (i32 i32) -> i32
        0x01, 0x07, 0x01, 0x60, 0x02, 0x7F, 0x7F, 0x01, 0x7F,
        // function section: func 0 uses type 0
        0x03, 0x02, 0x01, 0x00,
        // export section: "add" -> func 0
        0x07, 0x07, 0x01, 0x03, b'a', b'd', b'd', 0x00, 0x00,
        // code section: one function body
        0x0A, 0x09, 0x01, 0x07, 0x00, // body size=7, 0 locals
        0x20, 0x00, // local.get 0
        0x20, 0x01, // local.get 1
        0x6A,       // i32.add
        0x0B,       // end
    ];

    #[test]
    fn wasm_add_executes_correctly() {
        let module = decode::parse(ADD_WASM).expect("parse failed");
        let mut inst = Instance::instantiate(module, &[]).expect("instantiate failed");
        let result = inst.call_export("add", alloc::vec![Val::I32(7), Val::I32(35)])
            .expect("call failed");
        assert_eq!(result, alloc::vec![Val::I32(42)]);
    }

    /// Fibonacci (iterative) — exercises loop, br_if, local.tee.
    ///   (func (param i32) (result i32)
    ///     (local i32 i32)
    ///     i32.const 0  local.set 1  ;; a = 0
    ///     i32.const 1  local.set 2  ;; b = 1
    ///     (block
    ///       (loop
    ///         local.get 0   i32.eqz  br_if 1   ;; if n==0 exit
    ///         local.get 1   local.get 2  i32.add local.set 1  ;; tmp = a+b; a = b
    ///         ;; actually: a,b = b, a+b
    ///         ;; simplified: just count down n
    ///         local.get 0   i32.const 1  i32.sub  local.set 0
    ///         br 0
    ///       )
    ///     )
    ///     local.get 1
    ///   )
    /// For simplicity, this test just verifies i32.const + loop/br machinery.
    #[test]
    fn wasm_loop_counts_to_ten() {
        // Manual WASM: sum = 0; loop 10 times: sum += 1; return sum
        // (func (result i32) (local i32 i32)
        //   i32.const 10  local.set 0   ;; counter = 10
        //   i32.const 0   local.set 1   ;; sum = 0
        //   block
        //     loop
        //       local.get 0  i32.eqz  br_if 1   ;; exit block if counter == 0
        //       local.get 1  i32.const 1  i32.add  local.set 1
        //       local.get 0  i32.const 1  i32.sub  local.set 0
        //       br 0
        //     end
        //   end
        //   local.get 1
        // )
        #[rustfmt::skip]
        let wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
            // type: () -> i32
            0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7F,
            // function
            0x03, 0x02, 0x01, 0x00,
            // export "run"
            0x07, 0x07, 0x01, 0x03, b'r', b'u', b'n', 0x00, 0x00,
            // code
            0x0A, 0x1D, 0x01,
            0x1B, // body size = 27
            0x02, 0x7F, 0x01, // 2 locals of type i32 (count, sum)
            0x41, 0x0A, 0x21, 0x00, // i32.const 10; local.set 0
            0x41, 0x00, 0x21, 0x01, // i32.const 0;  local.set 1
            0x02, 0x40,             // block
              0x03, 0x40,           // loop
                0x20, 0x00,         // local.get 0
                0x45,               // i32.eqz
                0x0D, 0x01,         // br_if 1 (exit block)
                0x20, 0x01, 0x41, 0x01, 0x6A, 0x21, 0x01, // sum += 1
                0x20, 0x00, 0x41, 0x01, 0x6B, 0x21, 0x00, // counter -= 1
                0x0C, 0x00,         // br 0 (continue loop)
              0x0B,                 // end loop
            0x0B,                   // end block
            0x20, 0x01,             // local.get 1 (return sum)
            0x0B,                   // end func
        ];

        let module = decode::parse(wasm).expect("parse failed");
        let mut inst = Instance::instantiate(module, &[]).expect("instantiate failed");
        let result = inst.call_export("run", alloc::vec![]).expect("call failed");
        assert_eq!(result, alloc::vec![Val::I32(10)]);
    }
}
