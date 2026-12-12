# rcompress

Compression and decompression formats written in Rust: DEFLATE with its
zlib and gzip containers, Zstandard, Brotli, xz, bzip2 and LZ4.

rcompress is in initial development. The repository has its foundation
(workspace, CI, Docker end-to-end matrix, fuzzing and release automation)
and the `Format` type that names the formats and detects them by their
magic bytes; no encoder or decoder is implemented yet.

- `crates/rcompress`: the crate applications depend on
  ([README](crates/rcompress/README.md)).
- `crates/rcompress-e2e`: the unpublished compression peer of the
  [Docker end-to-end tests](tests/e2e/README.md).

See [Architecture](docs/Architecture.md) for the design and
[Roadmap](docs/Roadmap.md) for the milestones. There are no published
releases or production-readiness claims.

Rust 1.100.0 is required (the MSRV, pinned in `rust-toolchain.toml`).

## Contributing

- [Contributor workflow and checks](CONTRIBUTING.md)
- [Agent guidance](AGENTS.md)
- [Maintenance and releases](docs/Maintenance.md)
- [Security policy and private reporting](SECURITY.md)

The repository layout and contributor workflow follow
[hypertxt](https://github.com/OxiBelt/hypertxt) and
[browntls](https://github.com/OxiBelt/browntls), adapted to a compression
library.

## License

[Apache-2.0](LICENSE).
