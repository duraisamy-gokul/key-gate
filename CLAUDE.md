# keygate — contributor & agent guide

keygate is a public, product-agnostic Rust licensing library. Crate name `keygate`,
repository `github.com/duraisamy-gokul/key-gate`.

## Code rules

- **Stay generic.** Never reference any consuming product, company or project — no
  product names, ids, domain modules, salts or keys. Use placeholders like `"MY-APP"`,
  `"DEMO-APP"`, `"DESK-1"`, `"reseller-7"`.
- **No code comments.** No `//`, `///` or `//!` in source or tests.
- **All types live in `src/types/`.** Every `struct`, `enum` and type alias goes in a file
  under `src/types/` and is listed in `src/types/mod.rs` — `pub use` for public types,
  `pub(crate) use` for internal ones. Other files in `src/` contain only `impl` blocks and
  functions.
- **Minimal public API.** `src/lib.rs` keeps every module private and only does
  `pub use types::*;`. Users import everything from the crate root
  (`use keygate::{LicenceService, Config, ...}`). Behaviour is exposed as methods on
  `LicenceService`, not as free functions.
- **The database is internal.** keygate owns its schema (`keygate_*` tables) via sqlx;
  consumers only pass a `database_url` in `Config`.
- **Never commit secrets:** private keys, real certificates, salts, `.env` files.

## Tests

- Tests live in the top-level `tests/` folder, never inline `#[cfg(test)]` modules.
- They use only the public API. Shared helpers go in `tests/common/mod.rs`.
- Run `cargo build --all-targets` (no warnings) and `cargo test` before every commit.

## Git workflow

- `release` is the base branch. Never commit to it directly.
- Create a branch from `release` named `feat-xxx-xxx-xxx` (kebab-case, `feat-` prefix,
  short description), e.g. `feat-licensing-engine-core`.
- Commit messages use a type prefix, a one-line summary, then bullet points:

  ```
  feat: add licensing engine core
  - add LicenceService with register, activate, renew, revoke and heartbeat
  - store registrations and licences in an internal sqlx database
  ```

- Open a pull request from the feature branch into `release`.
- **Always "Rebase and merge".** Rebase the feature branch onto `release` first, then merge
  only with GitHub's **Rebase and merge** — never a merge commit, never a squash, so history
  stays linear.
- **One branch, one PR, one commit.** Squash so each PR merges to `release` as a single
  commit — never more than one commit per branch.
- **One PR, one scope.** A PR addresses a single concern — don't bundle unrelated changes;
  separate concerns go in separate PRs.

## Releasing

Releases are published to crates.io by GitHub Actions on merge to `release`; see
[RELEASE.md](RELEASE.md).
