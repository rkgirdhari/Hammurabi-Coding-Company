// C08 — Gate 5 (Performance Bounds) Benchmark
// Threshold: intent classification < 340ms
// Why criterion: statistical benchmarking, outlier detection, HTML reports.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use autarch_core::BsmCCompiler;

fn bench_compile_simple_intent(c: &mut Criterion) {
    let source = r#"
namespace default {
    version: "1.0.0"
    zero_trace: true
}

intent create_user {
    raw: "Create a sovereign user account with AES-encrypted storage"
    namespace: "default"
    sovereign: "zero-trace"
}
"#;

    c.bench_function("bsm_c_compile_simple", |b| {
        b.iter(|| {
            let mut compiler = BsmCCompiler::new_rust();
            compiler.compile(black_box(source)).unwrap()
        })
    });
}

fn bench_lexer_throughput(c: &mut Criterion) {
    let source = r#"
namespace sovereignty {
    version: "4.0.0"
    zero_trace: true
}
intent build_system {
    raw: "Build the AUTARCH sovereign OS foundation with all Nine Gates active"
    namespace: "sovereignty"
}
"#;

    c.bench_function("bsm_c_lexer", |b| {
        b.iter(|| {
            use autarch_core::BsmCCompiler;
            let mut compiler = BsmCCompiler::new_rust();
            black_box(compiler.compile(black_box(source)))
        })
    });
}

criterion_group!(
    benches,
    bench_compile_simple_intent,
    bench_lexer_throughput
);
criterion_main!(benches);
