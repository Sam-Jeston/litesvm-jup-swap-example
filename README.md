# LiteSVM Jup Swap Example

This repository provides a minimal example of how you can load mainnet accounts into LiteSVM to easily write integration tests for your Anchor programs. This example performs jupiter swaps through CPI calls, where the ATAs being swapped are owned by a program account directly; reflective of many real-world situations.

The magic happens in `programs/vault/tests/integration/helpers/load_fixture.rs`, where the test code will attempt to load an account out of a fixture path. If it doesn't exist, the CLI is used to fetch the account, and the data is written into fixtures for caching between runs.

Program fixtures are managed with `programs/vault/tests/refresh-fixtures.sh`. If you want to inteface with more programs, extend this script.

## Requirements
 - `solana` cli installed and with a mainnet URL configured (eg: `solana config set --url YOURMAINNETRPCURL`). CLI calls are made when accounts in the instructions from Jupiter are not test instantiated accounts (i.e they are mainnet accounts that we need to state sync into LiteSVM).