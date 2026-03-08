# Smart Contracts (Soroban)

## Contract
- `contracts/lending_pool`: MVP lending pool state machine contract.

## Local Build
```bash
soroban contract build --package lending_pool --optimize
```

## Run Tests
```bash
cargo test
```

## Deploy (example flow)
```bash
# 1) Build wasm
soroban contract build --package lending_pool --optimize

# 2) Deploy
soroban contract deploy \
  --wasm target/wasm32v1-none/release/lending_pool.wasm \
  --source-account <YOUR_IDENTITY> \
  --network testnet

# 3) Initialize (replace CONTRACT_ID)
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source-account <YOUR_IDENTITY> \
  --network testnet \
  -- initialize \
  --admin <ADMIN_ADDRESS>
```

## Current Testnet Deployment
- Date: March 7, 2026
- Network: `testnet`
- Alias: `lendingpool-contract`
- Contract ID: `CCBBJL5RUXKF7DOPKTPI3AEZATW2ZURBKLSAJKEUQBLARYCRHP772LTR`
