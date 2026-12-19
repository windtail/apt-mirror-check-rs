# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```shell
cargo build
cargo test
cargo test --lib <test_name>       # run a single unit test
cargo fmt                          # run before commit
cargo clippy --all-targets         # run before commit
```

Run the binaries locally:

```shell
cargo run --bin apt-mirror-check-repo -- --repo-dir /path/to/repo [-vvv] [--delete]
cargo run --bin apt-mirror-check -- --base-dir /path/to/apt-mirror-base [-vvv] [--delete]
```

CI (`.github/workflows/rust.yml`) runs `cargo build --verbose` and `cargo test --verbose` on master pushes and PRs.

## Architecture

Two binaries share the library in `src/lib.rs`:

- `apt-mirror-check-repo` (`src/bin/apt_mirror_check_repo.rs`) checks a single repository directory.
- `apt-mirror-check` (`src/bin/apt_mirror_check.rs`) checks an apt-mirror tree under `<base_dir>/mirror/<site>/...`. `base_dir` resolution order is CLI argument → `base_path` in `/etc/apt/mirror.list` → current directory.

Checking flow (`src/lib.rs` + `src/distribution.rs`):

1. A repository is normal layout if `dists/` exists (each subdirectory is a distribution); otherwise it is a flat repository and the repository root itself is treated as a distribution.
2. `check_distribution` parses `Release` (falling back to `InRelease`), producing `RelativeFileAttr` entries (`src/file_attr.rs`) for metadata files relative to the distribution directory. Missing metadata files listed in Release are errors.
3. Metadata files are hash/size-checked in parallel with rayon. Valid `Packages` variants are collected per directory, preferring `Packages` > `Packages.gz` > `Packages.xz`; unsupported extensions are errors.
4. `packages::parse_packages_file` parses the preferred Packages file into attrs relative to the repository root; those `.deb` files are checked in parallel. Missing referenced package files are skipped (assumed not downloaded yet).

`src/release.rs` parses `Release` and PGP-armored `InRelease` (requiring a checksum section and, for InRelease, a complete signed message). `src/packages.rs` parses Packages stanzas, including flushing the final stanza at EOF without a trailing blank line.

Error handling and output:

- `src/bad_action.rs` holds `BadAction`: `on_bad_file` prints `[BAD]`/`[DELETED]` and marks failure; with `--delete` it removes the file. `on_error` marks failure for non-file errors.
- `check_repository`, `check_site`, `check_mirror`, and `check_mirror_guessed` return `bool`; both binaries `std::process::exit(1)` on failure.
- Logging uses `env_logger` with key-value fields (`log::kv`). `-v` count maps to: 0/1 Error, 2 Warn, 3 Info, 4 Debug, 5+ Trace (`src/log_config.rs`). Default shows errors.

Tests are inline `#[cfg(test)]` modules using `tempfile` and real files; binaries build the global rayon thread pool, while library tests do not initialize it.