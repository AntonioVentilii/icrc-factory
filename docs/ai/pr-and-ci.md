# Pull requests and CI

A pull request has one purpose and starts from `main`; split work into parallel pull requests
rather than stacking them (rules 2 and 3 of the [code standard](code-standard.md)).

## Title and body

- Title in Conventional Commits, as the history uses: `feat: ...`, `fix: ...`, `docs: ...`,
  `ci(checks): ...`, `build(deps): ...`, `chore: ...`, with a scope when it helps.
- Body with `# Motivation` (why), `# Changes` (what, as a list) and `# Tests` (how it was
  checked), like [#27](https://github.com/AntonioVentilii/icrc-factory/pull/27).
- No AI attribution, no em dash (rule 14).

## Before opening a pull request

```bash
npm run format   # or let the CI format job commit it on a pull request
npm run lint
npm run build && npm run test
npm run did      # when an endpoint or a Candid type changed; commit the .did
```

## What CI runs

| Workflow                                           | Jobs                                                    | Gate          |
| -------------------------------------------------- | ------------------------------------------------------- | ------------- |
| [`checks.yml`](../../.github/workflows/checks.yml) | `format`, `lint`                                        | `checks-pass` |
| [`tests.yml`](../../.github/workflows/tests.yml)   | `rust` (build the wasm, check the `.did`, `cargo test`) | `tests-pass`  |

- `format` runs `npm run format`. On a pull request, when the release bot token is available, it
  commits the changes ("Apply formatting changes"); without the token (a fork, for example) or
  outside a pull request it fails if anything changed.
- `lint` runs `npm run lint`: prettier check, then every `scripts/lint.*.sh`: workspace dependencies,
  dashes, Candid policy, duplication, zizmor (pedantic) on `.github`, the ledger suite commit, clippy
  on the wasm target, shellcheck, file size, suppressed lints.
- `rust` fails when `icrc-factory.did` is not what `npm run did` generates.
- Both workflows run on pull requests, on pushes to `main` and on version tags.
- Both workflows install their tools through [`.github/actions/prepare`](../../.github/actions/prepare/action.yml).
- `checks-pass` and `tests-pass` are required by the ruleset on `main`, with strict status checks:
  a branch must be up to date with `main` before it merges.

## Limits

The limits of rules 6, 9 and 14 are checked, not only written. Fix the code instead of raising one.

| Limit                                         | Where it is set                                                                |
| --------------------------------------------- | ------------------------------------------------------------------------------ |
| Lines, arguments and complexity of a function | [`clippy.toml`](../../clippy.toml)                                             |
| `unwrap` and `expect` outside tests           | `[workspace.lints.clippy]` in [`Cargo.toml`](../../Cargo.toml)                 |
| Lines of a Rust file                          | `scripts/lint.size.sh`; `lib.rs` has a baseline of its own that only goes down |
| Duplicated code                               | `.jscpd.json`                                                                  |
| Suppressed lints in the canister              | `scripts/lint.suppressions.sh`                                                 |
| Em dashes and spaced en dashes                | `scripts/lint.dashes.sh`                                                       |

## Dependencies

Dependabot opens weekly updates for GitHub Actions, cargo and npm (30 day cooldown for cargo
and npm), see [`dependabot.yml`](../../.github/dependabot.yml).
