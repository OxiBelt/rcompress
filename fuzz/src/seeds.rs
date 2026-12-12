//! Starting inputs for each target, generated rather than committed.
//!
//! `cargo test` runs every harness over its seeds on the stable toolchain;
//! `cargo run --example seed_corpus` writes them to `corpus/<target>/` for
//! `cargo fuzz`. `scripts/fuzz/plan.py check` keeps [`TARGETS`] in step
//! with `targets.toml` and the `[[bin]]` targets of `Cargo.toml`.

/// A target name, its harness and its seeds.
pub type Target = (&'static str, fn(&[u8]), fn() -> Vec<Vec<u8>>);

/// Every fuzz target.
pub const TARGETS: &[Target] = &[("format_detect", crate::format_detect, format_detect)];

fn format_detect() -> Vec<Vec<u8>> {
    [
        &b""[..],
        b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03",
        b"\x78\x9c\x03\x00\x00\x00\x00\x01",
        b"\x28\xb5\x2f\xfd\x24\x00\x01\x00\x00",
        b"\xfd7zXZ\x00\x00\x04\xe6\xd6\xb4\x46",
        b"BZh91AY&SY",
        b"\x04\x22\x4d\x18\x64\x40\xa7",
        b"gzip",
        b"zstd",
    ]
    .iter()
    .map(|s| s.to_vec())
    .collect()
}
