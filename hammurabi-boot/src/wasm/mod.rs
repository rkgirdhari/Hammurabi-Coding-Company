// hammurabi-boot — WASM subsystem public API

pub mod decode;
pub mod host;
pub mod runtime;

pub use decode::parse;
pub use runtime::Instance;
#[allow(unused_imports)]
pub use host::HAMMURABI_HOST;
