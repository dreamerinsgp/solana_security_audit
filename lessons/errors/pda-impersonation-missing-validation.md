# PDA Impersonation Due to Missing Validation

## Error 1: Missing PDA Address Validation in Launch Initialization

### Background
During an audit of MetaDAO's launchpad in March, we were reviewing the launch initialization process. The program was designed to initialize new token launches where a `launch_signer` account would receive newly minted tokens. This account was intended to be a Program Derived Address (PDA) derived from the seed `"launch_signer" + launch.key()`, and it should also be the mint authority for the launch's token mint.

### Error
The program allowed an arbitrary Solana account to be passed as the `launch_signer` instead of enforcing that it must be the specific PDA. An attacker could:
1. Create a new mint with their own keypair as the mint authority
2. Create a token account for their keypair
3. Call `InitializeLaunch` with their keypair as the `launch_signer` (including their signature)
4. Successfully receive minted tokens to their account
5. Transfer tokens and mint authority to the intended PDA to cover tracks, while keeping a backdoor-minted allocation

### Cause
The instruction lacked an explicit check to verify that the `launch_signer` account address matched the expected PDA. Instead, the program relied solely on passing the `launch_signer` with seeds into the `MintTo` instruction using `invoke_signed`, assuming this would only work with the correct PDA. However, if an account is a signer at the top-level transaction and is also the mint authority, the `invoke_signed` call will succeed even if the seeds don't match the account, because the signature exists at the transaction level and the seeds are ignored when they don't match any account.

### Solution
Always explicitly validate that the account address matches the expected PDA before using it. When signing for a PDA, confirm that the account you intend to sign for is actually that PDA by:
1. Deriving the expected PDA address from the seeds
2. Comparing the provided account's address with the derived PDA address
3. Rejecting the instruction if they don't match

This ensures that only the intended PDA can be used as the `launch_signer`, preventing impersonation attacks.

