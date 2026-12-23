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

| Workflow                                           | Jobs                                  | Gate          |
| -------------------------------------------------- | ------------------------------------- | ------------- |
| [`checks.yml`](../../.github/workflows/checks.yml) | `format`, `lint`                      | `checks-pass` |
| [`tests.yml`](../../.github/workflows/tests.yml)   | `rust` (build the wasm, `cargo test`) | `tests-pass`  |

- `format` runs `npm run format`. On a pull request, when the release bot token is available, it
  commits the changes ("Apply formatting changes"); without the token (a fork, for example) or
  outside a pull request it fails if anything changed.
- `lint` runs `npm run lint`: prettier check, workspace dependencies, Candid policy, zizmor
  (pedantic) on `.github`, clippy on the wasm target, shellcheck.
- `tests.yml` runs on every push, including pull request branches.
- Both workflows install their tools through [`.github/actions/prepare`](../../.github/actions/prepare/action.yml).
- `checks-pass` and `tests-pass` are required by the ruleset on `main`, with strict status checks:
  a branch must be up to date with `main` before it merges.

Dependabot opens weekly updates for GitHub Actions, cargo and npm (30 day cooldown for cargo
and npm), see [`dependabot.yml`](../../.github/dependabot.yml).
