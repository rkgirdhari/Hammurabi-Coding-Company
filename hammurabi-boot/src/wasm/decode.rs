// hammurabi-boot — WASM Binary Decoder
//
// Parses a WebAssembly MVP binary (version 1) into a `WasmModule`.
// Function bodies are decoded into a flat `Vec<Instr>` with all branch targets
// pre-computed so the execution loop is O(1) per instruction.
//
// Supported: integer subset (i32/i64), memory, control flow, calls.
// Unsupported: f32/f64 (stubs), SIMD, threads, exceptions.
// The sovereign kernel is an integer machine.

use alloc::vec::Vec;
use alloc::string::String;
use crate::HammurError;

// ── Value types ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValType { I32, I64, F32, F64 }

impl ValType {
    fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x7F => Some(Self::I32),
            0x7E => Some(Self::I64),
            0x7D => Some(Self::F32),
            0x7C => Some(Self::F64),
            _ => None,
        }
    }
}

/// Runtime value — the kernel is an integer machine; floats are zero-stubs.
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    I32(i32),
    I64(i64),
}

impl Val {
    pub fn zero(ty: ValType) -> Self {
        match ty {
            ValType::I32 | ValType::F32 => Val::I32(0),
            ValType::I64 | ValType::F64 => Val::I64(0),
        }
    }
    pub fn as_i32(&self) -> i32 {
        match self { Val::I32(v) => *v, Val::I64(v) => *v as i32 }
    }
    pub fn as_i64(&self) -> i64 {
        match self { Val::I32(v) => *v as i64, Val::I64(v) => *v }
    }
}

// ── Module structures ────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct FuncType {
    pub params:  Vec<ValType>,
    pub results: Vec<ValType>,
}

#[derive(Debug, Clone)]
pub struct Import {
    pub module: String,
    pub name:   String,
    pub kind:   ImportKind,
}

#[derive(Debug, Clone)]
pub enum ImportKind {
    Func(u32),   // type index
    Table,
    Memory,
    Global,
}

#[derive(Debug, Clone, Copy)]
pub struct MemType { pub min: u32, pub max: Option<u32> }

#[derive(Debug, Clone, Copy)]
pub struct TableType { pub min: u32, pub max: Option<u32> }

#[derive(Debug, Clone)]
pub struct GlobalDef {
    pub ty:      ValType,
    pub mutable: bool,
    pub init:    ConstExpr,
}

#[derive(Debug, Clone)]
pub struct Export {
    pub name:  String,
    pub kind:  ExportKind,
    pub index: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportKind { Func, Table, Memory, Global }

#[derive(Debug, Clone)]
pub struct ElemSeg {
    pub table_idx: u32,
    pub offset:    ConstExpr,
    pub indices:   Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct DataSeg<'a> {
    pub mem_idx: u32,
    pub offset:  ConstExpr,
    pub data:    &'a [u8],
}

/// A constant expression used in globals, element offsets, and data offsets.
/// Only i32.const, i64.const, and global.get are valid in MVP const exprs.
#[derive(Debug, Clone)]
pub enum ConstExpr {
    I32(i32),
    I64(i64),
    GlobalGet(u32),
}

impl ConstExpr {
    /// Evaluate without globals (for module init where globals are sequential).
    pub fn eval_i32(&self) -> i32 {
        match self { Self::I32(v) => *v, _ => 0 }
    }
}

// ── Pre-computed instruction set ─────────────────────────────────────────────
//
// Branch targets are resolved at decode time so the execution loop is O(1).
// `end_idx` for Block/If points to the index of the matching `End` instruction.
// `Loop` stores its own `start_idx` so `br` inside a loop re-enters correctly.

#[derive(Debug, Clone)]
#[allow(non_camel_case_types)]
pub enum Instr {
    // Control
    Unreachable,
    Nop,
    Block   { end_idx:  usize },
    Loop    { start_idx: usize },
    If      { else_idx: usize, end_idx: usize },
    Else    { end_idx:  usize },
    End,
    Br      { depth: u32 },
    BrIf    { depth: u32 },
    BrTable { targets: Vec<u32>, default: u32 },
    Return,
    Call            { func_idx: u32 },
    CallIndirect    { type_idx: u32, table_idx: u32 },

    // Parametric
    Drop,
    Select,

    // Variables
    LocalGet  (u32),
    LocalSet  (u32),
    LocalTee  (u32),
    GlobalGet (u32),
    GlobalSet (u32),

    // Memory — (align is ignored; only offset matters for correctness)
    I32Load   { offset: u32 },
    I64Load   { offset: u32 },
    I32Load8s { offset: u32 },
    I32Load8u { offset: u32 },
    I32Load16s{ offset: u32 },
    I32Load16u{ offset: u32 },
    I64Load8s { offset: u32 },
    I64Load8u { offset: u32 },
    I64Load16s{ offset: u32 },
    I64Load16u{ offset: u32 },
    I64Load32s{ offset: u32 },
    I64Load32u{ offset: u32 },
    I32Store  { offset: u32 },
    I64Store  { offset: u32 },
    I32Store8 { offset: u32 },
    I32Store16{ offset: u32 },
    I64Store8 { offset: u32 },
    I64Store16{ offset: u32 },
    I64Store32{ offset: u32 },
    MemorySize,
    MemoryGrow,

    // Constants
    I32Const (i32),
    I64Const (i64),

    // i32 comparisons
    I32Eqz, I32Eq, I32Ne,
    I32LtS, I32LtU, I32GtS, I32GtU,
    I32LeS, I32LeU, I32GeS, I32GeU,

    // i64 comparisons
    I64Eqz, I64Eq, I64Ne,
    I64LtS, I64LtU, I64GtS, I64GtU,
    I64LeS, I64LeU, I64GeS, I64GeU,

    // i32 arithmetic
    I32Clz, I32Ctz, I32Popcnt,
    I32Add, I32Sub, I32Mul,
    I32DivS, I32DivU, I32RemS, I32RemU,
    I32And, I32Or, I32Xor,
    I32Shl, I32ShrS, I32ShrU, I32Rotl, I32Rotr,

    // i64 arithmetic
    I64Clz, I64Ctz, I64Popcnt,
    I64Add, I64Sub, I64Mul,
    I64DivS, I64DivU, I64RemS, I64RemU,
    I64And, I64Or, I64Xor,
    I64Shl, I64ShrS, I64ShrU, I64Rotl, I64Rotr,

    // Conversions
    I32WrapI64,
    I64ExtendI32S,
    I64ExtendI32U,
    I32Extend8S,
    I32Extend16S,
    I64Extend8S,
    I64Extend16S,
    I64Extend32S,

    // Float stubs — decoded but execution returns zero / trap
    FloatStub,
}

// ── Decoded function body ─────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct FuncBody {
    /// Zero-initialized local declarations: (count, type) pairs.
    pub locals: Vec<(u32, ValType)>,
    /// Pre-decoded instruction stream with resolved branch targets.
    pub code: Vec<Instr>,
}

// ── Module ────────────────────────────────────────────────────────────────────

pub struct WasmModule {
    pub types:      Vec<FuncType>,
    pub imports:    Vec<Import>,
    pub functions:  Vec<u32>,      // type indices for locally-defined functions
    pub tables:     Vec<TableType>,
    pub memory:     Option<MemType>,
    pub globals:    Vec<GlobalDef>,
    pub exports:    Vec<Export>,
    pub start_func: Option<u32>,
    pub elements:   Vec<ElemSeg>,
    pub code:       Vec<FuncBody>,
    /// Data segments store references into the original bytes slice.
    /// Caller must ensure the original bytes outlive this module.
    pub data_raw:   Vec<(u32, ConstExpr, alloc::vec::Vec<u8>)>,
}

// ── Public entry point ────────────────────────────────────────────────────────

pub fn parse(bytes: &[u8]) -> Result<WasmModule, HammurError> {
    let mut r = Reader::new(bytes);

    // Validate magic + version
    if r.read_bytes(4)? != b"\0asm" {
        return Err(HammurError::WasmMagic);
    }
    if r.read_bytes(4)? != b"\x01\x00\x00\x00" {
        return Err(HammurError::WasmVersion);
    }

    let mut module = WasmModule {
        types: Vec::new(), imports: Vec::new(), functions: Vec::new(),
        tables: Vec::new(), memory: None, globals: Vec::new(),
        exports: Vec::new(), start_func: None, elements: Vec::new(),
        code: Vec::new(), data_raw: Vec::new(),
    };

    while !r.is_empty() {
        let section_id = r.read_u8()?;
        let section_len = r.read_leb_u32()? as usize;
        let section_bytes = r.read_bytes(section_len)?;
        let mut sr = Reader::new(section_bytes);

        match section_id {
            0  => {} // custom section — skip
            1  => parse_type_section(&mut sr, &mut module)?,
            2  => parse_import_section(&mut sr, &mut module)?,
            3  => parse_function_section(&mut sr, &mut module)?,
            4  => parse_table_section(&mut sr, &mut module)?,
            5  => parse_memory_section(&mut sr, &mut module)?,
            6  => parse_global_section(&mut sr, &mut module)?,
            7  => parse_export_section(&mut sr, &mut module)?,
            8  => { module.start_func = Some(sr.read_leb_u32()?); }
            9  => parse_element_section(&mut sr, &mut module)?,
            10 => parse_code_section(&mut sr, &mut module)?,
            11 => parse_data_section(&mut sr, &mut module)?,
            _  => {} // unknown section — skip (forward-compatible)
        }
    }

    Ok(module)
}

// ── Section parsers ───────────────────────────────────────────────────────────

fn parse_type_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        r.expect(0x60)?; // func type marker
        let params  = r.read_val_type_vec()?;
        let results = r.read_val_type_vec()?;
        m.types.push(FuncType { params, results });
    }
    Ok(())
}

fn parse_import_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        let module = r.read_name()?;
        let name   = r.read_name()?;
        let kind = match r.read_u8()? {
            0x00 => ImportKind::Func(r.read_leb_u32()?),
            0x01 => { parse_table_type(r)?; ImportKind::Table }
            0x02 => { parse_mem_type(r)?;   ImportKind::Memory }
            0x03 => { r.read_u8()?; r.read_u8()?; ImportKind::Global } // valtype + mut
            k    => return Err(HammurError::WasmDecode(alloc::format!("unknown import kind {k:#x}"))),
        };
        m.imports.push(Import { module, name, kind });
    }
    Ok(())
}

fn parse_function_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count { m.functions.push(r.read_leb_u32()?); }
    Ok(())
}

fn parse_table_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count { m.tables.push(parse_table_type(r)?); }
    Ok(())
}

fn parse_memory_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count { m.memory = Some(parse_mem_type(r)?); }
    Ok(())
}

fn parse_global_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        let ty      = r.read_val_type()?;
        let mutable = r.read_u8()? == 1;
        let init    = r.read_const_expr()?;
        m.globals.push(GlobalDef { ty, mutable, init });
    }
    Ok(())
}

fn parse_export_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        let name  = r.read_name()?;
        let kind  = match r.read_u8()? {
            0 => ExportKind::Func,
            1 => ExportKind::Table,
            2 => ExportKind::Memory,
            3 => ExportKind::Global,
            k => return Err(HammurError::WasmDecode(alloc::format!("unknown export kind {k:#x}"))),
        };
        let index = r.read_leb_u32()?;
        m.exports.push(Export { name, kind, index });
    }
    Ok(())
}

fn parse_element_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        let table_idx = r.read_leb_u32()?;
        let offset    = r.read_const_expr()?;
        let n_funcs   = r.read_leb_u32()? as usize;
        let mut indices = Vec::with_capacity(n_funcs);
        for _ in 0..n_funcs { indices.push(r.read_leb_u32()?); }
        m.elements.push(ElemSeg { table_idx, offset, indices });
    }
    Ok(())
}

fn parse_code_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        let body_size = r.read_leb_u32()? as usize;
        let body_bytes = r.read_bytes(body_size)?;
        let mut br = Reader::new(body_bytes);

        // Read local declarations
        let local_count = br.read_leb_u32()? as usize;
        let mut locals = Vec::with_capacity(local_count);
        for _ in 0..local_count {
            let n  = br.read_leb_u32()?;
            let ty = br.read_val_type()?;
            locals.push((n, ty));
        }

        // Decode the instruction stream with pre-computed branch targets
        let code = decode_instrs(br.remaining())?;
        m.code.push(FuncBody { locals, code });
    }
    Ok(())
}

fn parse_data_section(r: &mut Reader, m: &mut WasmModule) -> Result<(), HammurError> {
    let count = r.read_leb_u32()? as usize;
    for _ in 0..count {
        let mem_idx = r.read_leb_u32()?;
        let offset  = r.read_const_expr()?;
        let len     = r.read_leb_u32()? as usize;
        let data    = r.read_bytes(len)?.to_vec();
        m.data_raw.push((mem_idx, offset, data));
    }
    Ok(())
}

// ── Instruction decoder with pre-computed branch targets ─────────────────────

fn decode_instrs(bytes: &[u8]) -> Result<Vec<Instr>, HammurError> {
    let mut instrs: Vec<Instr> = Vec::new();
    let mut r = Reader::new(bytes);
    // Stack of open label indices (into `instrs`) for target patching.
    let mut label_stack: Vec<usize> = Vec::new();

    while !r.is_empty() {
        let op = r.read_u8()?;
        match op {
            0x00 => instrs.push(Instr::Unreachable),
            0x01 => instrs.push(Instr::Nop),

            0x02 => { // block
                r.skip_block_type()?;
                let idx = instrs.len();
                instrs.push(Instr::Block { end_idx: 0 });
                label_stack.push(idx);
            }
            0x03 => { // loop
                r.skip_block_type()?;
                let idx = instrs.len();
                instrs.push(Instr::Loop { start_idx: idx });
                label_stack.push(idx);
            }
            0x04 => { // if
                r.skip_block_type()?;
                let idx = instrs.len();
                instrs.push(Instr::If { else_idx: 0, end_idx: 0 });
                label_stack.push(idx);
            }
            0x05 => { // else
                let open = *label_stack.last()
                    .ok_or(HammurError::WasmDecode("else without if".into()))?;
                let cur = instrs.len();
                // Patch the If to point its else_idx here.
                if let Instr::If { else_idx, .. } = &mut instrs[open] {
                    *else_idx = cur;
                } else {
                    return Err(HammurError::WasmDecode("else after non-if label".into()));
                }
                instrs.push(Instr::Else { end_idx: 0 });
                // Replace open label with this Else so End patches it.
                *label_stack.last_mut().unwrap() = cur;
            }
            0x0B => { // end
                if let Some(open) = label_stack.pop() {
                    let cur = instrs.len();
                    match &mut instrs[open] {
                        Instr::Block { end_idx }         => *end_idx = cur,
                        Instr::Loop  { .. }              => {} // loop end: start_idx already set
                        Instr::If    { end_idx, .. }     => *end_idx = cur,
                        Instr::Else  { end_idx }         => *end_idx = cur,
                        _ => return Err(HammurError::WasmDecode("end without matching label".into())),
                    }
                }
                instrs.push(Instr::End);
            }
            0x0C => instrs.push(Instr::Br    { depth: r.read_leb_u32()? }),
            0x0D => instrs.push(Instr::BrIf  { depth: r.read_leb_u32()? }),
            0x0E => {
                let n = r.read_leb_u32()? as usize;
                let mut targets = Vec::with_capacity(n);
                for _ in 0..n { targets.push(r.read_leb_u32()?); }
                let default = r.read_leb_u32()?;
                instrs.push(Instr::BrTable { targets, default });
            }
            0x0F => instrs.push(Instr::Return),
            0x10 => instrs.push(Instr::Call         { func_idx:  r.read_leb_u32()? }),
            0x11 => {
                let type_idx  = r.read_leb_u32()?;
                let table_idx = r.read_leb_u32()?;
                instrs.push(Instr::CallIndirect { type_idx, table_idx });
            }
            0x1A => instrs.push(Instr::Drop),
            0x1B => instrs.push(Instr::Select),
            0x20 => instrs.push(Instr::LocalGet (r.read_leb_u32()?)),
            0x21 => instrs.push(Instr::LocalSet (r.read_leb_u32()?)),
            0x22 => instrs.push(Instr::LocalTee (r.read_leb_u32()?)),
            0x23 => instrs.push(Instr::GlobalGet(r.read_leb_u32()?)),
            0x24 => instrs.push(Instr::GlobalSet(r.read_leb_u32()?)),

            0x28 => instrs.push(Instr::I32Load   { offset: mem_offset(&mut r)? }),
            0x29 => instrs.push(Instr::I64Load   { offset: mem_offset(&mut r)? }),
            0x2A | 0x2B => { r.skip_memarg()?; instrs.push(Instr::FloatStub); }
            0x2C => instrs.push(Instr::I32Load8s { offset: mem_offset(&mut r)? }),
            0x2D => instrs.push(Instr::I32Load8u { offset: mem_offset(&mut r)? }),
            0x2E => instrs.push(Instr::I32Load16s{ offset: mem_offset(&mut r)? }),
            0x2F => instrs.push(Instr::I32Load16u{ offset: mem_offset(&mut r)? }),
            0x30 => instrs.push(Instr::I64Load8s { offset: mem_offset(&mut r)? }),
            0x31 => instrs.push(Instr::I64Load8u { offset: mem_offset(&mut r)? }),
            0x32 => instrs.push(Instr::I64Load16s{ offset: mem_offset(&mut r)? }),
            0x33 => instrs.push(Instr::I64Load16u{ offset: mem_offset(&mut r)? }),
            0x34 => instrs.push(Instr::I64Load32s{ offset: mem_offset(&mut r)? }),
            0x35 => instrs.push(Instr::I64Load32u{ offset: mem_offset(&mut r)? }),
            0x36 => instrs.push(Instr::I32Store  { offset: mem_offset(&mut r)? }),
            0x37 => instrs.push(Instr::I64Store  { offset: mem_offset(&mut r)? }),
            0x38 | 0x39 => { r.skip_memarg()?; instrs.push(Instr::FloatStub); }
            0x3A => instrs.push(Instr::I32Store8 { offset: mem_offset(&mut r)? }),
            0x3B => instrs.push(Instr::I32Store16{ offset: mem_offset(&mut r)? }),
            0x3C => instrs.push(Instr::I64Store8 { offset: mem_offset(&mut r)? }),
            0x3D => instrs.push(Instr::I64Store16{ offset: mem_offset(&mut r)? }),
            0x3E => instrs.push(Instr::I64Store32{ offset: mem_offset(&mut r)? }),
            0x3F => { r.read_leb_u32()?; instrs.push(Instr::MemorySize); }
            0x40 => { r.read_leb_u32()?; instrs.push(Instr::MemoryGrow); }

            0x41 => instrs.push(Instr::I32Const(r.read_leb_i32()?)),
            0x42 => instrs.push(Instr::I64Const(r.read_leb_i64()?)),
            0x43 => { r.skip_bytes(4)?; instrs.push(Instr::FloatStub); }
            0x44 => { r.skip_bytes(8)?; instrs.push(Instr::FloatStub); }

            0x45 => instrs.push(Instr::I32Eqz), 0x46 => instrs.push(Instr::I32Eq),
            0x47 => instrs.push(Instr::I32Ne),  0x48 => instrs.push(Instr::I32LtS),
            0x49 => instrs.push(Instr::I32LtU), 0x4A => instrs.push(Instr::I32GtS),
            0x4B => instrs.push(Instr::I32GtU), 0x4C => instrs.push(Instr::I32LeS),
            0x4D => instrs.push(Instr::I32LeU), 0x4E => instrs.push(Instr::I32GeS),
            0x4F => instrs.push(Instr::I32GeU),

            0x50 => instrs.push(Instr::I64Eqz), 0x51 => instrs.push(Instr::I64Eq),
            0x52 => instrs.push(Instr::I64Ne),  0x53 => instrs.push(Instr::I64LtS),
            0x54 => instrs.push(Instr::I64LtU), 0x55 => instrs.push(Instr::I64GtS),
            0x56 => instrs.push(Instr::I64GtU), 0x57 => instrs.push(Instr::I64LeS),
            0x58 => instrs.push(Instr::I64LeU), 0x59 => instrs.push(Instr::I64GeS),
            0x5A => instrs.push(Instr::I64GeU),

            // f32/f64 comparisons — stubs (pop two, push zero)
            0x5B..=0x66 => instrs.push(Instr::FloatStub),

            0x67 => instrs.push(Instr::I32Clz),   0x68 => instrs.push(Instr::I32Ctz),
            0x69 => instrs.push(Instr::I32Popcnt), 0x6A => instrs.push(Instr::I32Add),
            0x6B => instrs.push(Instr::I32Sub),    0x6C => instrs.push(Instr::I32Mul),
            0x6D => instrs.push(Instr::I32DivS),   0x6E => instrs.push(Instr::I32DivU),
            0x6F => instrs.push(Instr::I32RemS),   0x70 => instrs.push(Instr::I32RemU),
            0x71 => instrs.push(Instr::I32And),    0x72 => instrs.push(Instr::I32Or),
            0x73 => instrs.push(Instr::I32Xor),    0x74 => instrs.push(Instr::I32Shl),
            0x75 => instrs.push(Instr::I32ShrS),   0x76 => instrs.push(Instr::I32ShrU),
            0x77 => instrs.push(Instr::I32Rotl),   0x78 => instrs.push(Instr::I32Rotr),

            0x79 => instrs.push(Instr::I64Clz),   0x7A => instrs.push(Instr::I64Ctz),
            0x7B => instrs.push(Instr::I64Popcnt), 0x7C => instrs.push(Instr::I64Add),
            0x7D => instrs.push(Instr::I64Sub),    0x7E => instrs.push(Instr::I64Mul),
            0x7F => instrs.push(Instr::I64DivS),   0x80 => instrs.push(Instr::I64DivU),
            0x81 => instrs.push(Instr::I64RemS),   0x82 => instrs.push(Instr::I64RemU),
            0x83 => instrs.push(Instr::I64And),    0x84 => instrs.push(Instr::I64Or),
            0x85 => instrs.push(Instr::I64Xor),    0x86 => instrs.push(Instr::I64Shl),
            0x87 => instrs.push(Instr::I64ShrS),   0x88 => instrs.push(Instr::I64ShrU),
            0x89 => instrs.push(Instr::I64Rotl),   0x8A => instrs.push(Instr::I64Rotr),

            // f32/f64 unary/binary — stubs
            0x8B..=0xA6 => instrs.push(Instr::FloatStub),

            0xA7 => instrs.push(Instr::I32WrapI64),
            0xA8..=0xAB => instrs.push(Instr::FloatStub),
            0xAC => instrs.push(Instr::I64ExtendI32S),
            0xAD => instrs.push(Instr::I64ExtendI32U),
            0xAE..=0xBF => instrs.push(Instr::FloatStub),

            // Sign extension proposal (widely supported)
            0xC0 => instrs.push(Instr::I32Extend8S),
            0xC1 => instrs.push(Instr::I32Extend16S),
            0xC2 => instrs.push(Instr::I64Extend8S),
            0xC3 => instrs.push(Instr::I64Extend16S),
            0xC4 => instrs.push(Instr::I64Extend32S),

            // Saturating truncation prefix (0xFC) — skip operand
            0xFC => { r.read_leb_u32()?; instrs.push(Instr::FloatStub); }

            _ => {
                return Err(HammurError::WasmDecode(
                    alloc::format!("unknown opcode {op:#04x} at decode time")
                ))
            }
        }
    }

    Ok(instrs)
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn parse_mem_type(r: &mut Reader) -> Result<MemType, HammurError> {
    let flag = r.read_u8()?;
    let min  = r.read_leb_u32()?;
    let max  = if flag == 1 { Some(r.read_leb_u32()?) } else { None };
    Ok(MemType { min, max })
}

fn parse_table_type(r: &mut Reader) -> Result<TableType, HammurError> {
    r.read_u8()?; // elem type (0x70 = funcref)
    let flag = r.read_u8()?;
    let min  = r.read_leb_u32()?;
    let max  = if flag == 1 { Some(r.read_leb_u32()?) } else { None };
    Ok(TableType { min, max })
}

fn mem_offset(r: &mut Reader) -> Result<u32, HammurError> {
    r.read_leb_u32()?; // alignment hint — ignored
    r.read_leb_u32()   // offset
}

// ── Byte reader ───────────────────────────────────────────────────────────────

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self { Self { buf, pos: 0 } }
    fn is_empty(&self) -> bool { self.pos >= self.buf.len() }
    fn remaining(&self) -> &'a [u8] { &self.buf[self.pos..] }

    fn read_u8(&mut self) -> Result<u8, HammurError> {
        if self.pos >= self.buf.len() { return Err(HammurError::WasmUnexpectedEof); }
        let b = self.buf[self.pos];
        self.pos += 1;
        Ok(b)
    }

    fn expect(&mut self, expected: u8) -> Result<(), HammurError> {
        let b = self.read_u8()?;
        if b != expected {
            Err(HammurError::WasmDecode(alloc::format!("expected {expected:#x} got {b:#x}")))
        } else { Ok(()) }
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], HammurError> {
        if self.pos + n > self.buf.len() { return Err(HammurError::WasmUnexpectedEof); }
        let slice = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    fn skip_bytes(&mut self, n: usize) -> Result<(), HammurError> {
        self.read_bytes(n)?;
        Ok(())
    }

    fn read_leb_u32(&mut self) -> Result<u32, HammurError> {
        let mut result = 0u32;
        let mut shift  = 0u32;
        loop {
            let b = self.read_u8()?;
            result |= ((b & 0x7F) as u32) << shift;
            if b & 0x80 == 0 { return Ok(result); }
            shift += 7;
            if shift >= 35 { return Err(HammurError::WasmDecode("LEB128 overflow".into())); }
        }
    }

    fn read_leb_i32(&mut self) -> Result<i32, HammurError> {
        let mut result = 0i32;
        let mut shift  = 0u32;
        loop {
            let b = self.read_u8()?;
            result |= ((b & 0x7F) as i32) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                if shift < 32 && (b & 0x40) != 0 { result |= !0i32 << shift; }
                return Ok(result);
            }
            if shift >= 35 { return Err(HammurError::WasmDecode("LEB128 i32 overflow".into())); }
        }
    }

    fn read_leb_i64(&mut self) -> Result<i64, HammurError> {
        let mut result = 0i64;
        let mut shift  = 0u32;
        loop {
            let b = self.read_u8()?;
            result |= ((b & 0x7F) as i64) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                if shift < 64 && (b & 0x40) != 0 { result |= !0i64 << shift; }
                return Ok(result);
            }
            if shift >= 70 { return Err(HammurError::WasmDecode("LEB128 i64 overflow".into())); }
        }
    }

    fn read_name(&mut self) -> Result<String, HammurError> {
        let len = self.read_leb_u32()? as usize;
        let bytes = self.read_bytes(len)?;
        core::str::from_utf8(bytes)
            .map(|s| String::from(s))
            .map_err(|_| HammurError::WasmDecode("invalid UTF-8 in name".into()))
    }

    fn read_val_type(&mut self) -> Result<ValType, HammurError> {
        let b = self.read_u8()?;
        ValType::from_byte(b)
            .ok_or_else(|| HammurError::WasmDecode(alloc::format!("unknown valtype {b:#x}")))
    }

    fn read_val_type_vec(&mut self) -> Result<Vec<ValType>, HammurError> {
        let n = self.read_leb_u32()? as usize;
        let mut v = Vec::with_capacity(n);
        for _ in 0..n { v.push(self.read_val_type()?); }
        Ok(v)
    }

    fn skip_block_type(&mut self) -> Result<(), HammurError> {
        // Block type is either 0x40 (empty), a valtype byte, or a signed LEB s33 type index.
        let b = self.read_u8()?;
        if b != 0x40 && ValType::from_byte(b).is_none() {
            // s33 type index with high bit set — consume remaining LEB bytes
            if b & 0x80 != 0 {
                loop {
                    let nb = self.read_u8()?;
                    if nb & 0x80 == 0 { break; }
                }
            }
        }
        Ok(())
    }

    fn skip_memarg(&mut self) -> Result<(), HammurError> {
        self.read_leb_u32()?; // align
        self.read_leb_u32()?; // offset
        Ok(())
    }

    fn read_const_expr(&mut self) -> Result<ConstExpr, HammurError> {
        let op  = self.read_u8()?;
        let val = match op {
            0x41 => ConstExpr::I32(self.read_leb_i32()?),
            0x42 => ConstExpr::I64(self.read_leb_i64()?),
            0x23 => ConstExpr::GlobalGet(self.read_leb_u32()?),
            _    => return Err(HammurError::WasmDecode("non-const in const expr".into())),
        };
        self.expect(0x0B)?; // end
        Ok(val)
    }
}
