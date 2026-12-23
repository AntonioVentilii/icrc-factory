# 🏭 ICRC Factory (`icrc-factory`)

A canister that lets callers **create and manage ICRC ledger suite canisters** (ledger + index) on the Internet Computer.

<div align="center" style="display:flex;flex-direction:column;">

[![Internet Computer portal](https://img.shields.io/badge/Internet-Computer-grey?logo=internet%20computer)](https://internetcomputer.org)
[![GitHub CI Checks Workflow Status](https://img.shields.io/github/actions/workflow/status/AntonioVentilii/icrc-factory/checks.yml?logo=github&label=Checks)](https://github.com/AntonioVentilii/icrc-factory/actions/workflows/checks.yml)
[![GitHub CI Tests Workflow Status](https://img.shields.io/github/actions/workflow/status/AntonioVentilii/icrc-factory/tests.yml?logo=github&label=Tests)](https://github.com/AntonioVentilii/icrc-factory/actions/workflows/tests.yml)

</div>

---

## 📚 Table of Contents

- [🧭 Overview](#overview)
- [🌐 Deployment](#deployment)
- [🏛️ Architecture](#architecture)
- [🧾 Public API](#public-api)
  - [Controller-only Updates](#controller-only-updates)
  - [User Updates](#user-updates)
  - [Queries](#queries)
- [🚀 Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Local Development](#local-development)
  - [Deploy to Staging / Mainnet](#deploy-to-staging--mainnet)
- [🧪 Examples](#examples)
  - [Upload WASM from URL](#upload-wasm-from-url)
  - [Create a Ledger](#create-a-ledger)
  - [Create an Index](#create-an-index)
  - [Set Token Name / Symbol](#set-token-name--symbol)
  - [Attach an Index to a Ledger](#attach-an-index-to-a-ledger)
- [💳 Payment Handling](#payment-handling)
- [🙏 Credits and References](#credits-and-references)

---

<a id="overview"></a>

## 🧭 Overview

**ICRC Factory** is a canister that acts as an “ICRC ledger suite factory”.

At a high level it:

1. **Stores** the WASM binaries used to install:
   - an ICRC ledger canister (e.g. `ic-icrc1-ledger.wasm.gz`)
   - an ICRC index canister (e.g. `ic-icrc1-index-ng.wasm.gz`)
2. **Creates new canisters** via the management canister
3. **Installs** the stored WASM with init args
4. Charges a **fee** for creation actions through a payment guard

<a id="deployment"></a>

## 🌐 Deployment

The **ICRC Factory** canister is already **deployed on the Internet Computer** at the following canister ID:

```
vcucg-liaaa-aaaam-qfb4a-cai
```

You can inspect and interact with the live canister using either of these links:

- **Internet Computer Dashboard**
  [https://dashboard.internetcomputer.org/canister/vcucg-liaaa-aaaam-qfb4a-cai](https://dashboard.internetcomputer.org/canister/vcucg-liaaa-aaaam-qfb4a-cai)

- **Raw Canister Interface (Candid UI)**
  [https://a4gq6-oaaaa-aaaab-qaa4q-cai.raw.icp0.io/?id=vcucg-liaaa-aaaam-qfb4a-cai](https://a4gq6-oaaaa-aaaab-qaa4q-cai.raw.icp0.io/?id=vcucg-liaaa-aaaam-qfb4a-cai)

<a id="architecture"></a>

## 🏛️ Architecture

- **Factory Canister (`icrc-factory`)**
  - Stores WASMs (ledger and index)
  - Exposes methods to create ledgers/indexes and to update ledgers

- **Ledger Canister (ICRC-1)**
  - Created by the factory
  - Can be upgraded by the factory to update config such as name/symbol/index

- **Index Canister (ICRC-1 index-ng)**
  - Created by the factory
  - Points to an existing ledger (`ledger_id`)

<a id="public-api"></a>

## 🧾 Public API

### Controller-only Updates

These are restricted to **canister controllers**.

- **`set_ledger_wasm(wasm: Vec<u8>)`**  
  Stores a new ledger WASM.

- **`set_ledger_wasm_from_url(url: String) -> SetWasmResult`**  
  Fetches the ledger WASM from a URL and stores it.

- **`set_index_wasm(wasm: Vec<u8>)`**  
  Stores a new index WASM.

- **`set_index_wasm_from_url(url: String) -> SetWasmResult`**  
  Fetches the index WASM from a URL and stores it.

> [!NOTE]
> The project includes an HTTP response transform (`transform_wasm_response`) that drops the headers of a fetched WASM, because they can differ between nodes.

### User Updates

These require the caller to be **non-anonymous**.

---

#### `create_icrc_ledger`

```text
(args: CreateIcrcLedgerArgs, payment: Option<PaymentType>) -> CreateCanisterResult
```

Creates and installs a new **ICRC-1 ledger canister** using the stored ledger WASM.

**Parameters**

- **`args`**: `CreateIcrcLedgerArgs` (all fields optional)
  Ledger initialisation configuration. Any omitted field falls back to the factory’s default.

  | Field             | Type              | Description                  |
  | ----------------- | ----------------- | ---------------------------- |
  | `symbol`          | `Option<String>`  | Token symbol                 |
  | `name`            | `Option<String>`  | Token name                   |
  | `transfer_fee`    | `Option<u64>`     | Transfer fee (smallest unit) |
  | `decimals`        | `Option<u8>`      | Token decimals               |
  | `minting_account` | `Option<Account>` | Minting account              |

- **`payment`**: `Option<PaymentType>`
  Payment method used for canister creation. Defaults to `AttachedCycles` when `None`.

---

#### `create_icrc_index`

```text
(args: CreateIcrcIndexArgs, payment: Option<PaymentType>) -> CreateCanisterResult
```

Creates and installs a new **ICRC-1 index canister** linked to an existing ledger.

**Parameters**

- **`args`**: `CreateIcrcIndexArgs`

  | Field       | Type        | Required | Description              |
  | ----------- | ----------- | -------- | ------------------------ |
  | `ledger_id` | `Principal` | yes      | Ledger canister to index |

- **`payment`**: `Option<PaymentType>`
  Payment method used for canister creation. Defaults to `AttachedCycles` when `None`.

---

#### `set_index_canister`

```text
(args: SetIndexCanisterArgs) -> SetCanisterResult
```

Associates an index canister with an existing ledger by upgrading the ledger configuration.

**Parameters**

| Field       | Type        | Required | Description        |
| ----------- | ----------- | -------- | ------------------ |
| `ledger_id` | `Principal` | yes      | Ledger canister ID |
| `index_id`  | `Principal` | yes      | Index canister ID  |

---

#### `set_symbol`

```text
(args: SetSymbolArgs) -> SetCanisterResult
```

Updates a ledger’s token symbol via a configuration upgrade.

**Parameters**

| Field       | Type        | Required | Description        |
| ----------- | ----------- | -------- | ------------------ |
| `ledger_id` | `Principal` | yes      | Ledger canister ID |
| `symbol`    | `String`    | yes      | New token symbol   |

---

#### `set_name`

```text
(args: SetNameArgs) -> SetCanisterResult
```

Updates a ledger’s token name via a configuration upgrade.

**Parameters**

| Field       | Type        | Required | Description        |
| ----------- | ----------- | -------- | ------------------ |
| `ledger_id` | `Principal` | yes      | Ledger canister ID |
| `name`      | `String`    | yes      | New token name     |

### Queries

- **`config() -> Config`**  
  Returns the configuration of the factory: the ledger for `CallerPaysIcrc2Tokens` and `PatronPaysIcrc2Tokens` payments. Not for anonymous callers.

- **`list_user_canisters() -> Vec<UserCanister>`**  
  Lists the canisters the caller created: their ID, their kind (`IcrcLedger` or `IcrcIndex`) and whether their WASM is installed. Not for anonymous callers.

- **`list_all_canisters_paginated(offset: Option<u64>, limit: Option<u64>) -> Vec<UserCanister>`**  
  Lists the canisters created by all users, 50 at a time unless `limit` says otherwise.

<a id="getting-started"></a>

## 🚀 Getting Started

### Prerequisites

- `dfx` installed and configured
- Node.js + npm, at the version in `.node-version`
- Rust, installed by `rustup` at the versions in `rust-toolchain.toml` and `dev-tools.json`
- `jq` and `shellcheck`, from your package manager
- `yq`, `shfmt`, `cargo-sort` and `zizmor`, for formatting and linting, and `candid-extractor`, for `npm run did`. On Linux, `scripts/setup <tool>` installs them at the versions in `dev-tools.json`: run it for `cargo-binstall` first, which installs most of the others, and have Go for `shfmt`

### Local Development

```bash
# install JS tooling (formatting, etc.)
npm ci

# format all sources (prettier, Cargo.toml, Rust and shell scripts)
npm run format

# lint all sources
npm run lint
```

To try the factory on a local [Juno](https://juno.build) emulator, deploy it and load the two WASMs with:

```bash
npm run start:juno
```

### Deploy to Staging / Mainnet

```bash
# Deploy to staging
npm run deploy:staging

# Deploy to mainnet
npm run deploy:prod
```

If you need to reinstall on mainnet (destructive):

```bash
npm run reinstall:prod
```

<a id="examples"></a>

## 🧪 Examples

The commands below are examples of how to use the factory to create ledgers and indexes.
Adjust cycle amounts and arguments as needed.

### Upload WASM from URL

```bash
# Set ledger wasm (prod)
npm run wasm:ledger:prod

# Set index wasm (prod)
npm run wasm:index:prod

# Or both
npm run wasm:prod
```

### Create a Ledger

```bash
npm run ledger:prod
```

To pass arguments explicitly (example template):

```bash
dfx canister call icrc-factory --ic \
  --wallet "$(dfx identity get-wallet --ic)" \
  --with-cycles 1_100_000_000_000 \
  create_icrc_ledger \
  '(record {
      symbol = opt "TKN";
      name = opt "My Token";
      transfer_fee = opt 10_000;
      decimals = opt 8;
      minting_account = null;
    }, null)'
```

### Create an Index

```bash
npm run index:prod
```

Explicit example:

```bash
dfx canister call icrc-factory --ic \
  --wallet "$(dfx identity get-wallet --ic)" \
  --with-cycles 1_100_000_000_000 \
  create_icrc_index \
  '(record { ledger_id = principal "aaaaa-aa"; }, null)'
```

### Set Token Name / Symbol

```bash
dfx canister call icrc-factory --ic set_symbol \
  '(record { ledger_id = principal "aaaaa-aa"; symbol = "TKN"; })'

dfx canister call icrc-factory --ic set_name \
  '(record { ledger_id = principal "aaaaa-aa"; name = "My Token"; })'
```

### Attach an Index to a Ledger

```bash
dfx canister call icrc-factory --ic set_index_canister \
  '(record { ledger_id = principal "aaaaa-aa"; index_id = principal "<INDEX_ID>"; })'
```

<a id="payment-handling"></a>

## 💳 Payment Handling

`create_icrc_ledger` and `create_icrc_index` charge a fee in cycles, set per method in [`methods.rs`](src/icrc-factory/src/methods.rs). The `payment` argument says how the caller pays it:

| `PaymentType`           | Who pays, and from where                                                                              |
| ----------------------- | ----------------------------------------------------------------------------------------------------- |
| `AttachedCycles`        | The caller, with cycles attached to the call. Only canisters, such as a wallet, can do this. Default. |
| `CallerPaysIcrc2Cycles` | The caller, from their account on the cycles ledger.                                                  |
| `PatronPaysIcrc2Cycles` | Someone else, from their account on the cycles ledger.                                                |
| `CallerPaysIcrc2Tokens` | The caller, from their account on the ledger in the factory’s `config`.                               |
| `PatronPaysIcrc2Tokens` | Someone else, from their account on the ledger in the factory’s `config`.                             |

The ICRC-2 types need an `icrc2_approve` for the factory first. A patron sets the spender’s subaccount to the caller’s account identifier (the 32 bytes that `dfx ledger account-id` prints for the caller), so that only that caller can spend the approval.

<a id="credits-and-references"></a>

## 🙏 Credits and References

The code was inspired by a series of sources and projects, including:

- [Juno](https://github.com/junobuild/juno)'s CMC and Orbiter factory implementations.
- [Chain Fusion Signer](https://github.com/dfinity/chain-fusion-signer)'s payment guard patterns through [PAPI](https://github.com/dfinity/papi).
- Ledger and Index Canisters types from the [ICRC Ledger Suite](https://github.com/dfinity/ic/tree/master/rs/ledger_suite) specification.
