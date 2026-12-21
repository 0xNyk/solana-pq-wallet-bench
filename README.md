# Solana Post-Quantum Wallet-Signing Benchmark Suite

Empirical wallet-side signing, memory, bundle-weight, and hardware-wallet feasibility benchmarks for Post-Quantum (PQ) Solana transactions across four execution tiers:

1. **Native Rust (`x86_64`, `--release`)**: CLI wallets, HSM enclaves (Turnkey/Privy/Fireblocks), measuring Keygen/Sign/Verify latency (`p50/p95/p99/max`), exact peak heap bytes via custom `GlobalAlloc`, and peak thread stack high-water mark via stack-painting.
2. **Browser Extension WASM (`wasm32-unknown-unknown`, `opt-level = "z"`, `LTO`, `wasm-opt -Oz`)**: Separate per-scheme and combined `.wasm` modules executed in Node 24 V8 (`WebAssembly.instantiate`), measuring raw/optimized/gzip/brotli bytes, instantiation time, linear memory, and signing latency.
3. **Pure JS (`@noble/post-quantum@0.8.0` + `@noble/curves@2.5.0` in Node 24 V8)**: Zero-WASM web/mobile wallets, bundled per-scheme with `bun build --minify --target=browser`, measuring minified/gzip/brotli bundle sizes and signing latency.
4. **Cortex-M4 Hardware Wallet (`thumbv7em-none-eabi` `no_std` Rust ELF + primary-source `mupq/pqm4`, `LedgerHQ/ledger-secure-sdk`, `trezor/trezor-firmware#4901`, and `LedgerHQ/app-solana` 255 B APDU transport model)**: Mapped against Ledger SE SRAM limits (28/34/40 KiB), 400 KiB Flash, and Solana's **200 ms slot time (5 slots/sec)** / 30 s recent-blockhash window (150 slots).

## Algorithms & Payloads

- **Schemes:** `ed25519` (baseline), `ml-dsa-44` (FIPS 204 via `fips204 0.5.2` and `ml-dsa 0.1.3`), `fn-dsa-512` (Falcon-512 provisional FIPS 206 via `fn-dsa 0.4.0` `no_avx2`), `slh-dsa-shake-128f` (FIPS 205 via `fips205 0.5.0`), `slh-dsa-shake-128s` (FIPS 205 via `fips205 0.5.0`).
- **Canonical Solana TxV2 Payloads:** `tx_transfer_200b` (200 B simple SOL transfer) and `tx_swap_1200b` (1,200 B multi-hop DeFi swap).

## Quick Start

```bash
# Run unit tests (0 warnings)
cargo test --release

# Run all 4 benchmark tiers and regenerate results.json + results.csv
./run-all.sh

# Regenerate the 1600x900 dark-theme benchmark card PNG
python3 scripts/generate_card.py
```

## Deliverables

- `results.json` & `results.csv`: Raw empirical receipts across all 32 runtime rows plus Cortex-M4 ELF sizes and Ledger APDU transport models.
- `REPORT.md`: Full engineering analysis with primary-source hardware citations.
- `wallet-signing-pq-card.png`: 1600x900 dark-theme benchmark summary card.
- `x-wallet-signing-pq-draft.md`: 2-part X thread draft.

## License

MIT
