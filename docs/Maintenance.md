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
dependencies (the workspace) and of the digest-pinned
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

## Dependencies

`deny.toml` holds the policy that `cargo deny` applies to the dependencies
(advisories, licences, bans, sources). Review each new direct and transitive
dependency for its features, sources, build scripts, licences, maintenance
and `unsafe` code, and record the reason for it here.

The workspace crates have no external dependencies.

| Manifest | Lockfile | Checked by |
|---|---|---|
| `Cargo.toml` (workspace) | `Cargo.lock` | Every Rust CI job with `--locked`; `cargo deny` |

## Releases

Nothing is published yet. The workspace version on `main` is always
`0.0.0-dev` and `[workspace.package]` sets `publish = false`. The release
automation (tag-staged releases published with crates.io Trusted
Publishing) is added separately.
