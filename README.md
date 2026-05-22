# Asterizm

Asterizm protocol affords receive and send cross chain transfer of any messages

## Workspace contracts

The Cargo workspace (`members = ["contracts/*"]`) contains:

- `asterizm-relayer` — translator/relay contract.
- `asterizm-initializer` — initializer contract.
- `asterizm-client` — client / client-receiver contract.
- `asterizm-token-example` — reference cross-chain token (`asterizm_token_example.wasm`).
- `asterizm-rwa-example` — regulated-asset (RWA) cross-chain token: a copy of
  `asterizm-token-example` plus a compliance gate (holder allowlist + per-account
  freeze, `governance`/`operator` roles). Artifact: `asterizm_rwa_example.wasm`.
  Setup, upgrade and the `LiqvidToken` migration runbook are documented in
  `setup.md` (section "RWA Token").

## Settings

Current contracts are written with the usage of `Stellar` version 23.0.1.

### Installation

`Stellar` can be installed by [this lint](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup). 

### Build
```bash
stellar contract build
```
or
```bash
stellar contract optimize --wasm target/wasm32v1-none/release/hello_world.wasm
```
to prepare build for deploy

### Run tests
```bash
cargo test
```

### Deploy
```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/asterizm_relayer.wasm \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  --alias asterizm_relayer \
  -- --admin GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU
stellar contract deploy \
  --wasm target/wasm32v1-none/release/asterizm_initializer.wasm \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  --alias asterizm_initializer \
  -- --admin GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU
stellar contract deploy \
  --wasm target/wasm32v1-none/release/asterizm_client.wasm \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  --alias asterizm_client \
  -- --admin GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU
stellar contract deploy \
  --wasm target/wasm32v1-none/release/asterizm_token_example.wasm \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  --alias asterizm_token_example \
  -- --admin GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU --decimal 9 --name AsterizmTestCoin --symbol ASTC
stellar contract deploy \
  --wasm target/wasm32v1-none/release/asterizm_rwa_example.wasm \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  --alias asterizm_rwa_example \
  -- --governance GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU --operator GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU --decimal 9 --name AsterizmRwaCoin --symbol ARWA

```
for more info check this [link](https://developers.stellar.org/docs/build/smart-contracts/getting-started/deploy-to-testnet)


### Upgrade
```bash
stellar contract upload \
--wasm  target/wasm32v1-none/release/asterizm_token_example.wasm \
--source-account AsterizmTestOwner \
--network testnet

stellar contract invoke \
  --id CDKQXU672NXRZ77L3PNNFZ6OFOTSEKMZALALS2L7Q53VGVX4EVNMOWFO \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  upgrade \
  --new_wasm_hash 1ff4370cb81938c33710b3e45dc152028660a07a90a9b4c0e9ffde3fdb70fcaa
``` 

### Address decoder
```bash
node ./scripts/address-to-bytes32.js {address}
```
