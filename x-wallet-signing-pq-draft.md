Post 1:
I benchmarked Solana post-quantum wallet signing across four real targets: Native Rust (x86_64), Browser WASM (wasm-opt -Oz), Pure JS (@noble/post-quantum 0.8.0), and Cortex-M4 / Ledger Secure Element budgets on 200 B transfers and 1,200 B DeFi swaps.

Falcon-512 (FN-DSA-512) wins on Solana wire size, but it blows past every Ledger's SRAM.

From LedgerHQ/ledger-secure-sdk linker scripts, Ledger app SRAM is 28 KiB (Nano X), 34 KiB (Stax/Flex/Apex P), and 40 KiB (Nano S Plus). In mupq/pqm4, Falcon-512 needs 41,952 B (41.0 KiB) of signing stack. My thumbv7em-none-eabi Rust ELF also weighed 90,406 B Flash (22.1% of Ledger's 400 KiB cap).

Streaming ML-DSA-44 (m4fstack) drops signing stack to 5,020 B (4.9 KiB), signs in 78 ms on Trezor Model T, and fits every Ledger SE. In V8 on a 1,200 B swap:
- WASM (-Oz): ML-DSA-44 signs in 0.49 ms (24.2 KiB gz) vs Falcon-512 at 3.53 ms (60.7 KiB gz)
- Pure JS: ML-DSA-44 signs in 0.46 ms (9.6 KiB gz), faster than Pure JS Ed25519 at 0.56 ms (12.6 KiB gz)
- SLH-DSA-128s: 2.4 KiB RAM, but 290 s sign on Trezor T (and 3.2 s in WASM), expiring Solana's 30 s blockhash window (150 slots at 200 ms/slot)

Reply 1:
Full Rust, WASM, JS, and Cortex-M4 benchmark code, raw CSV/JSON receipts, and the Ledger 255 B APDU transport model (10 outbound APDUs for ML-DSA-44 vs 3 for Falcon-512 and 31 for SLH-DSA-128s): https://github.com/0xNyk/solana-pq-wallet-bench

One catch I hit in Pure JS: falcon512padded keygen took 140.8 ms on desktop V8 vs 0.17 ms for ML-DSA-44 (847x slower). On mobile Hermes JS engines, that turns wallet onboarding into a multi-second freeze.

If you build a Solana wallet or hardware signer, are you targeting streaming ML-DSA-44 first or waiting for FIPS 206?
