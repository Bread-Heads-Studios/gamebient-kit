//! `hosted::HOSTED_ORIGIN` reads `GX_LOOK_ORIGIN` at compile time. Cargo does
//! not watch a git dependency's `option_env!`, so ask it to.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=GX_LOOK_ORIGIN");
}
