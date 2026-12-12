# Maintenance

## Current baseline

rcompress has a Cargo workspace (the crate applications depend on,
`rcompress`, and the unpublished end-to-end peer `rcompress-e2e`) described
in [Architecture](Architecture.md), with no published releases. The
[contributor guide](../CONTRIBUTING.md) owns workflow and commit rules; the
[security policy](../SECURITY.md) owns disclosure and support.

## Rust toolchain and MSRV

The MSRV is Rust 1.100.0. It appears in two places that must stay equal:
`rust-version` in the workspace `Cargo.toml` (inherited by every crate) and
`channel` in `rust-toolchain.toml`, which pins the toolchain of local builds
to the MSRV. Raising the MSRV is a deliberate change: update both in the same
commit and note it in the release notes.

`Cargo.lock` is committed and every check runs with `--locked`.

## CI and automation

The workflows are described in the
[contributor guide](../CONTRIBUTING.md#local-checks). Pin
third-party Actions to full commit SHAs with release comments, and
downloaded tools to explicit versions with SHA-256 checksums from the
official upstream release. Jobs get `contents: read` unless they need more,
and checkouts do not persist credentials.

Dependabot proposes weekly updates of the GitHub Actions and Cargo
dependencies (the workspace and the fuzz project) and of the digest-pinned
images of the
[end-to-end peers](../tests/e2e/README.md). Review the generated changes
before merging; there is no automatic merge.

The repository checks, Rust and Docker E2E workflows run on pushes to
`main` and tags, on pull requests, weekly and by hand. Other branches are
checked through their pull requests (GitHub runs none while a pull request
has a merge conflict), so a push to a pull request's branch starts one run
of each, not two. A newer push to a pull request cancels the runs of the
older one (a `concurrency` group per workflow and pull request); runs on
`main`, tags and schedules are never cancelled.
The fuzz workflow runs on pull requests, weekly and by hand, and cancels
the runs of an older push to a pull request the same way.

## Dependencies

`deny.toml` holds the policy that `cargo deny` applies to the dependencies
(advisories, licences, bans, sources). Review each new direct and transitive
dependency for its features, sources, build scripts, licences, maintenance
and `unsafe` code, and record the reason for it here.

The workspace crates have no external dependencies.

| Manifest | Lockfile | Checked by |
|---|---|---|
| `Cargo.toml` (workspace) | `Cargo.lock` | Every Rust CI job with `--locked`; `cargo deny` |
| `fuzz/Cargo.toml` (cargo-fuzz project, outside the workspace) | `fuzz/Cargo.lock` | The fuzz harness job of the Rust workflow and the Fuzz workflow with `--locked`; `cargo deny` with the same `deny.toml` |

| Dependency | Used by | Why | Review notes |
|---|---|---|---|
| `libfuzzer-sys` (`0.4`) | `fuzz/` only | The libFuzzer runtime and `fuzz_target!` of the cargo-fuzz targets | Development tooling, never part of a rcompress build. "(MIT OR Apache-2.0) AND NCSA": it bundles LLVM's libFuzzer (C++, NCSA licence), which `deny.toml` admits for the exact locked version only; the exception is due for review by 2027-06-11 and has to be revisited whenever the version changes. It builds the C++ sources with `cc` (with `jobserver`, `shlex`, `find-msvc-tools`) and depends on `arbitrary`; all MIT or Apache-2.0, from crates.io. |

### Fuzzing

[`fuzz/`](../fuzz/README.md) holds cargo-fuzz targets for the format
detection and, as they land, the decoders and encoders of `rcompress`.
CI builds the harnesses with the pinned stable toolchain and runs them over
generated seeds; the [Fuzz workflow](../.github/workflows/fuzz.yml) fuzzes
the targets as a matrix with a pinned nightly toolchain: for two minutes on
pull requests for the targets whose sources changed, and weekly for twenty
minutes per target on one x86-64 runner, keeping corpora in the Actions
cache. The nightly toolchain and `cargo-fuzz` versions are pinned in the
workflow and upgraded explicitly. A crash is handled as a
potential vulnerability under [SECURITY.md](../SECURITY.md): a failing CI
job prints only the target, the kind of finding and the input's hash,
uploads its findings only encrypted to the maintainers' recipient
certificate (`FUZZ_FINDINGS_RECIPIENT`, see
[fuzz/README.md](../fuzz/README.md#continuous-fuzzing)), and saves no corpus
to the Actions cache, which pull requests can read (the failing input may be
a corpus entry).

## Releases

Nothing is published yet. The workspace version on `main` is always
`0.0.0-dev` and `[workspace.package]` sets `publish = false`. The release
automation (tag-staged releases published with crates.io Trusted
Publishing) is added separately.
