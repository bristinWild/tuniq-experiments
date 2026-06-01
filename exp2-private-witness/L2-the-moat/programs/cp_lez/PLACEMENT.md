# Where to place these files and how to test

Target repo: **lez-programs** (`~/rebase-lez/lez-programs`), the same repo as your
LP-0013 PR #125. This program mirrors the `token` program's structure exactly.

## 1. Copy the program tree

Copy the `programs/confidential_predicate/` directory from this package into your
repo's `programs/` directory:

```bash
# from the extracted package dir
cp -r programs/confidential_predicate ~/rebase-lez/lez-programs/programs/
```

Resulting layout (mirrors programs/token/):

```
programs/confidential_predicate/
├── Cargo.toml                         # program crate (confidential_predicate_program)
├── core/
│   ├── Cargo.toml                     # confidential_predicate_core
│   └── src/lib.rs                     # Instruction enum
├── src/
│   ├── lib.rs                         # re-exports + check module
│   └── check.rs                       # the predicate handler
└── methods/
    ├── Cargo.toml                     # confidential-predicate-methods
    ├── build.rs                       # risc0_build::embed_methods()
    ├── src/lib.rs                     # include! generated methods.rs
    └── guest/
        ├── Cargo.toml                 # confidential-predicate-guest (SPEL)
        └── src/bin/
            └── confidential_predicate.rs   # SPEL guest
```

## 2. Copy the integration test

```bash
cp integration_test/confidential_predicate.rs \
   ~/rebase-lez/lez-programs/programs/integration_tests/tests/
```

## 3. Edit the root `Cargo.toml` (workspace members + deps)

Add the new crates to `members` (next to the token entries):

```toml
    "programs/confidential_predicate/core",
    "programs/confidential_predicate",
    "programs/confidential_predicate/methods",
```

And to the guest-only members list (next to "programs/token/methods/guest"):

```toml
    "programs/confidential_predicate/methods/guest",
```

Add to `[workspace.dependencies]` (next to token_core / token_program):

```toml
confidential_predicate_core = { path = "programs/confidential_predicate/core" }
confidential_predicate_program = { path = "programs/confidential_predicate" }
```

## 4. Add the methods dep to integration_tests

In `programs/integration_tests/Cargo.toml`, under `[dependencies]` add:

```toml
confidential_predicate_core = { workspace = true }
confidential-predicate-methods = { path = "../confidential_predicate/methods" }
```

## 5. Build & test

```bash
cd ~/rebase-lez/lez-programs

# build the guest + everything (first build compiles the guest to RISC-V; slow)
cargo build --release

# run ONLY the new test (it generates real proofs; needs r0vm 3.0.5)
RISC0_DEV_MODE=0 cargo test -p integration_tests --test confidential_predicate -- --nocapture
```

Expected:
- `confidential_predicate_passes_over_shielded_balance` ... ok
- `confidential_predicate_fails_when_below_threshold` ... ok (panics as designed)

A faster smoke run (proof generation mocked) while iterating on compile errors:

```bash
RISC0_DEV_MODE=1 cargo test -p integration_tests --test confidential_predicate -- --nocapture
```

## Likely first-build fixits (same loop as Experiment 1)

1. **Generated constant name** — confirm the methods crate emits
   `CONFIDENTIAL_PREDICATE_ELF` / `CONFIDENTIAL_PREDICATE_ID`. The constant is
   derived from the **bin name** in the guest Cargo.toml (`name = "confidential_predicate"`),
   uppercased. If different, update the three references in the test.

2. **SPEL handler wiring** — the `#[lez_program]` macro maps instruction enum
   variants to handler fns by name. `CheckBalanceOverThreshold` ->
   `check_balance_over_threshold`. If SPEL expects a different casing/arg
   convention, mirror exactly what `programs/token/methods/guest/src/bin/token.rs`
   does for `transfer`.

3. **`Nullifier::for_account_initialization` import path** — confirm it's
   exported where the test imports it; adjust `use` if needed.

4. **`new_with_genesis_accounts` private-account tuple** — if the seeded
   commitment doesn't resolve a membership proof, compare against how the LEZ
   core test `prove_privacy_preserving_execution_circuit_fully_private` builds
   its `CommitmentSet` and nullifier, and align the nullifier constructor.

5. **`execute_and_prove` arg shapes** — the 7-arg lez-programs signature is used,
   matching `token_private_transfer`. The single-private-input mapping is
   `vec![1]`; confirm against the token test if the proof fails to build.
