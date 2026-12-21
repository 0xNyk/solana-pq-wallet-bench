# Solana Post-Quantum Wallet-Signing & Hardware RAM Benchmark Report

Date: 2026-12-21 (CET)
Host: Linux 6.12.115+ `x86_64` (Intel Xeon, 8 cores), `rustc 1.99.1`, `Node v24.24.0`, `wasm-opt 120`, `arm-none-eabi-size 2.44`
Solana Timing Baseline: **200 ms slots (5 slots/sec)**, **150-slot (30.0 s) recent-blockhash window**

---

## Executive Summary

Validator-side PQ verification on Solana is well studied, but wallet-side signing is the hard bottleneck for mainnet migration. Running all five schemes (**Ed25519**, **ML-DSA-44**, **FN-DSA-512 / Falcon-512**, **SLH-DSA-SHAKE-128f**, **SLH-DSA-SHAKE-128s**) against canonical 200 B transfer and 1,200 B DeFi swap Solana TxV2 payloads across Native Rust (`x86_64`), Browser WASM (`wasm-opt -Oz`), Pure JS (`@noble/post-quantum@0.8.0`), and Cortex-M4 (`thumbv7em-none-eabi`) yields five clear engineering conclusions:

1. **Streaming ML-DSA-44 is the only NIST-standardized scheme that clears every wallet tier simultaneously.** On Ledger Secure Elements (`LedgerHQ/ledger-secure-sdk` `script.ld`), app SRAM is capped at **28 KiB** (Nano X), **34 KiB** (Stax/Flex/Apex P), and **40 KiB** (Nano S Plus). In `mupq/pqm4`, streaming `m4fstack` ML-DSA-44 uses **5,020 B (4.9 KiB)** signing stack and **23,724 B** code. Our own `no_std` Cortex-M4 Rust ELF (`fips204 0.5.2`) measures **19,980 B (19.5 KiB) Flash**, which is smaller than Ed25519's **33,254 B (32.5 KiB)**. In V8, ML-DSA-44 signs a 1,200 B swap in **0.490 ms** (WASM, **24.2 KiB** gzipped) and **0.459 ms** (Pure JS, **9.6 KiB** gzipped).
2. **FN-DSA-512 (Falcon-512) wins on Solana wire size, but breaks Ledger SRAM and bloats browser/MCU binaries.** In `mupq/pqm4`, `fndsa_provisional-512` requires **41,952 B (41.0 KiB)** signing stack (`m4f`) or **42,124 B** (`ref`), exceeding the entire app SRAM of Nano X, Stax, Flex, Apex P, and Nano S Plus. Our `thumbv7em-none-eabi` Rust ELF (`fn-dsa 0.4.0`) weighs **90,406 B (88.3 KiB) Flash** (22.1% of Ledger's 400 KiB cap). In WASM, emulated constant-time FP slows signing to **3.532 ms** (**60.7 KiB** gzipped, 2.5x ML-DSA-44). In Pure JS, keygen takes **140.8 ms** (847x slower than ML-DSA-44's 0.166 ms).
3. **SLH-DSA-SHAKE-128s fits tiny MCU RAM (2,460 B stack), but expires Solana's 30 s recent-blockhash window on hardware wallets.** On a real Trezor Model T (`trezor/trezor-firmware#4901`), `SLH-DSA-SHAKE-128s` takes **290,000 ms (4 min 50 s)** to sign (and `SHA2-128s` takes **75,000 ms**), failing before a 150-slot (30 s) Solana blockhash can land. Even on our `x86_64` Xeon server, `slh-dsa-shake-128s` takes **1,696 ms** (Native Rust), **3,228 ms** (WASM), and **2,501 ms** (Pure JS).
4. **SLH-DSA-SHAKE-128f signs faster, but breaks Solana TxV2 wire ceilings.** Its **17,088 B** signature overflows both the 8,192 B and proposed 12,288 B TxV2 limits and requires **68 outbound 255 B APDU chunks** on Ledger.
5. **Pure-Rust `no_std` PQ crates allocate 0 bytes on the heap during signing, shifting the entire RAM risk onto stack frames.** On `x86_64`, measured signing stack hits **126,032 B** for unoptimized `fips204` ML-DSA-44 and **359,200 B** for `fn-dsa-512`, confirming why streaming stack-optimized implementations (`m4fstack`) are mandatory for embedded signers.

---

## 1. Native Rust (`x86_64`, `--release`) Receipts

Measured via `solana-pq-wallet-bench` with custom `TrackingAlloc` (heap) and 512 KiB stack-painting on a dedicated 2 MiB thread (stack). All five crates perform **0 B heap allocation** during signing.

### 1.1 Canonical 1,200 B DeFi Swap (`tx_swap_1200b`)

| Scheme | Crate | Sig (B) | Keygen p50 (ms) | Sign p50 (ms) | Sign p95 (ms) | Sign p99 (ms) | Sign max (ms) | Verify p50 (ms) | Sign Heap (B) | Sign Stack (B) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ed25519` | `ed25519-dalek 2.2.0` | 64 | 0.015 | 0.020 | 0.028 | 0.033 | 0.035 | 0.037 | 0 | 3,168 |
| `ml-dsa-44` | `fips204 0.5.2` | 2,420 | 0.118 | 0.287 | 0.953 | 1.266 | 1.754 | 0.084 | 0 | 126,032 |
| `ml-dsa-44-rustcrypto` | `ml-dsa 0.1.3` | 2,420 | 0.081 | 0.730 | 0.757 | 0.855 | 0.997 | 0.038 | 0 | 126,432 |
| `fn-dsa-512` | `fn-dsa 0.4.0 (no_avx2)` | 666 | 2.266 | 0.219 | 0.232 | 0.266 | 0.294 | 0.018 | 0 | 359,200 |
| `slh-dsa-shake-128f` | `fips205 0.5.0` | 17,088 | 3.390 | 81.338 | 85.321 | 85.895 | 85.895 | 4.605 | 0 | 110,312 |
| `slh-dsa-shake-128s` | `fips205 0.5.0` | 7,856 | 215.147 | 1,696.198 | 1,831.694 | 1,831.694 | 1,831.694 | 1.683 | 0 | 60,455 |

### 1.2 Canonical 200 B Transfer (`tx_transfer_200b`)

| Scheme | Crate | Sign p50 (ms) | Sign p99 (ms) | Sign max (ms) | Verify p50 (ms) |
| --- | --- | ---: | ---: | ---: | ---: |
| `ed25519` | `ed25519-dalek 2.2.0` | 0.016 | 0.022 | 0.026 | 0.035 |
| `ml-dsa-44` | `fips204 0.5.2` | 0.291 | 1.469 | 2.442 | 0.081 |
| `ml-dsa-44-rustcrypto` | `ml-dsa 0.1.3` | 0.097 | 0.106 | 0.174 | 0.036 |
| `fn-dsa-512` | `fn-dsa 0.4.0 (no_avx2)` | 0.216 | 0.233 | 0.250 | 0.015 |
| `slh-dsa-shake-128f` | `fips205 0.5.0` | 81.288 | 85.313 | 85.313 | 4.648 |
| `slh-dsa-shake-128s` | `fips205 0.5.0` | 1,667.879 | 1,681.406 | 1,681.406 | 1.539 |

Key native observations:
- **ML-DSA-44 rejection-sampling tail:** `fips204` shows a classic rejection-sampling spread (0.291 ms p50 vs 1.469 ms p99 and 2.442 ms max on 200 B, roughly 8.4x p50). `fn-dsa-512` has very tight variance (0.216 ms p50 vs 0.250 ms max).
- **Payload size invariance:** Moving from a 200 B transfer to a 1,200 B swap adds negligible latency for all PQ schemes because hashing 1 KB of message is tiny relative to lattice/hash-tree math.

---

## 2. Browser Extension WASM (`wasm32-unknown-unknown`, `wasm-opt -Oz`) Receipts

Zero-import standalone `.wasm` modules compiled with `opt-level = "z"`, `lto = true`, `strip = true`, and `wasm-opt -Oz`, benchmarked in Node 24 V8 on `tx_swap_1200b`:

| Scheme | Opt `.wasm` (B) | Gzip (B) | Brotli (B) | Instantiate (ms) | Linear Mem (KiB) | Keygen p50 (ms) | Sign p50 (ms) | Sign p99 (ms) | Verify p50 (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ed25519` | 83,682 | 55,419 | 50,601 | 0.45 | 1,152 | 0.046 | 0.104 | 0.159 | 0.128 |
| `ml-dsa-44` | 55,140 | 24,775 | 21,093 | 0.50 | 1,152 | 0.250 | 0.490 | 2.242 | 0.163 |
| `fn-dsa-512` | 124,588 | 62,197 | 51,234 | 0.57 | 1,152 | 5.581 | 3.532 | 4.242 | 0.036 |
| `slh-dsa-shake-128f` | 38,306 | 17,184 | 14,427 | 9.46 | 1,152 | 5.829 | 141.703 | 145.671 | 7.819 |
| `slh-dsa-shake-128s` | 38,321 | 17,177 | 14,330 | 0.69 | 1,152 | 362.744 | 3,227.691 | 3,268.352 | 2.788 |
| **Combined (`all`)** | **248,050** | **133,996** | **115,228** | **4.24** | **1,152** | - | - | - | - |

Highlights for Phantom/Backpack/Solflare extension teams:
- **ML-DSA-44 WASM is 2.2x smaller gzipped than Ed25519 WASM** (24.2 KiB vs 54.1 KiB) and signs in **0.49 ms p50** (0.25% of one 200 ms Solana slot).
- **FN-DSA-512 WASM is 2.5x larger gzipped than ML-DSA-44** (60.7 KiB vs 24.2 KiB) and **7.2x slower to sign** (3.53 ms vs 0.49 ms) because `fn-dsa` emulates 64-bit IEEE-754 floating point in integer arithmetic on `wasm32` for constant-time safety.

---

## 3. Pure JS (`@noble/post-quantum@0.8.0` in Node 24 V8) Receipts

Bundled per scheme with `bun build --minify --target=browser`, benchmarked on `tx_swap_1200b`:

| Scheme | Minified JS (B) | Gzip (B) | Brotli (B) | Keygen p50 (ms) | Sign p50 (ms) | Sign p99 (ms) | Verify p50 (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ed25519` | 33,132 | 12,858 | 11,616 | 0.267 | 0.564 | 0.981 | 1.223 |
| `ml-dsa-44` | 27,500 | 9,837 | 8,398 | 0.166 | 0.459 | 1.443 | 0.189 |
| `fn-dsa-512` (`falcon512padded`) | 78,546 | 25,624 | 20,615 | 140.779 | 2.290 | 4.820 | 0.410 |
| `slh-dsa-shake-128f` | 25,436 | 8,956 | 7,916 | 5.054 | 118.790 | 123.056 | 7.314 |
| `slh-dsa-shake-128s` | 25,440 | 8,957 | 7,930 | 329.707 | 2,501.220 | 2,544.451 | 2.489 |
| **Combined (`all`)** | **135,985** | **47,444** | **39,065** | - | - | - | - |

Highlights for zero-WASM web and React Native wallets:
- **Pure JS ML-DSA-44 beats Pure JS Ed25519 on both speed and size:** **0.459 ms** vs **0.564 ms** signing p50, and **9.6 KiB** vs **12.6 KiB** gzipped.
- **FN-DSA-512 Pure JS keygen trap:** `falcon512padded` keygen takes **140.8 ms** on desktop V8 (847x slower than ML-DSA-44's 0.166 ms). On Hermes / mid-range mobile ARM, that translates to a noticeable multi-second UI freeze during wallet onboarding.

---

## 4. Cortex-M4 Hardware Wallet Feasibility & Ledger APDU Transport

### 4.1 Real `thumbv7em-none-eabi` `no_std` Rust Flash Footprints (`arm-none-eabi-size`)

| Scheme | `.text` (B) | `.rodata` (B) | Total Flash (B) | % of Ledger 400 KiB Flash |
| --- | ---: | ---: | ---: | ---: |
| `slh-dsa-128s` | 15,950 | 200 | **16,150** | 3.9% |
| `slh-dsa-128f` | 16,000 | 200 | **16,200** | 4.0% |
| `ml-dsa-44` | 18,708 | 1,272 | **19,980** | 4.9% |
| `ed25519` | 32,838 | 416 | **33,254** | 8.1% |
| `fn-dsa-512` | 43,210 | 47,196 | **90,406** | 22.1% |

### 4.2 Ledger SE SRAM Wall vs `mupq/pqm4` & Trezor Model T Primary Receipts

Official Ledger SE app SRAM limits (`LedgerHQ/ledger-secure-sdk` `target/*/script.ld`):
- **Ledger Nano X (`ST33J2M0`):** 28 KiB SRAM (28,672 B), 400 KiB Flash
- **Ledger Stax / Flex / Apex P (`ST33K1M5C`):** 34 KiB SRAM (34,816 B), 400 KiB Flash
- **Ledger Nano S Plus (`ST33K1M5C`):** 40 KiB SRAM (40,960 B), 400 KiB Flash

| Scheme / Impl (`mupq/pqm4`) | Sign Stack (B) | Code `.text` (B) | Fits Ledger 28/34/40 KiB? | Trezor Model T Sign (`#4901`) |
| --- | ---: | ---: | --- | --- |
| `ml-dsa-44` (`m4fstack`) | **5,020** | 23,724 | **YES (all models)** | 78 ms (PQClean ref: 55 kB RAM) |
| `ml-dsa-44` (`m4f` naive) | 44,816 | 19,592 | **NO (OOM)** | 78 ms / 55 kB RAM |
| `fndsa_provisional-512` (`m4f`) | **41,952** | 103,789 | **NO (OOM all models)** | 510 ms / 44 kB RAM (1024 OOM) |
| `sphincs-shake-128f-simple` | 2,372 | 4,184 | RAM only (wire fails) | 14,000 ms (SHA2: 3,600 ms) |
| `sphincs-shake-128s-simple` | 2,460 | 4,492 | RAM only (UX fails) | **290,000 ms** (SHA2: 75,000 ms) |

### 4.3 Ledger `app-solana` 255 B APDU Transport Model (1,200 B Swap Tx)

Grounded in `LedgerHQ/app-solana` (`src/globals.h`, `src/apdu.c`, Issue #248): short APDUs cap payload at **255 B** (`Lc` 1 byte) over 64 B USB HID frames, with Solana running at **200 ms slots (5 slots/sec)** and a 30 s (150-slot) recent-blockhash window.

| Scheme | Sig (B) | Inbound APDUs (1,200 B) | Outbound Sig APDUs | Total APDUs | Est. USB Transport (ms) | Est. BLE Transport (ms) | Fits 8 KiB / 12 KiB TxV2? | Expires 30 s Blockhash on MCU? |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `ed25519` | 64 | 5 | 1 | 6 | 39.0 | 120.0 | Yes (legacy 1,232 B) | No |
| `fn-dsa-512` | 666 | 5 | 3 | 8 | 56.0 | 160.0 | Yes (legacy 1,232 B) | No (but OOM on Ledger) |
| `ml-dsa-44` | 2,420 | 5 | 10 | 15 | 105.0 | 300.0 | Yes (8 KiB TxV2) | No |
| `slh-dsa-shake-128s` | 7,856 | 5 | 31 | 36 | 252.0 | 720.0 | 12 KiB TxV2 only | **YES (290 s > 30 s)** |
| `slh-dsa-shake-128f` | 17,088 | 5 | 68 | 73 | 511.0 | 1,460.0 | **NO (>12 KiB TxV2)** | No (14 s, but wire fails) |

---

## 5. Recommendations for Solana Wallet Teams

1. **Standardize on ML-DSA-44 (FIPS 204) as the primary Solana PQ wallet signer:** It is finalized by NIST, fits inside every Ledger Secure Element's SRAM when compiled with streaming `m4fstack` (5,020 B stack), takes 0.49 ms in WASM (24.2 KiB gz) and 0.46 ms in Pure JS (9.6 KiB gz), and clears 8 KiB TxV2 with 10 outbound APDUs (~105 ms USB).
2. **Do not bet hardware wallet roadmaps on FN-DSA-512 yet:** FIPS 206 has no published NIST draft, provisional key/signature formats are still breaking, and its ~42 KiB signing stack + 90.4 KiB Cortex-M4 Flash footprint disqualifies every current Ledger SE without off-SE assistance.
3. **Treat SLH-DSA-128s strictly as a cold-storage / recovery scheme, never interactive signing:** Even with hardware acceleration, interactive signing over 200 ms Solana slots is fragile, and software MCU signing (75 to 290 s) exceeds Solana's 30 s recent-blockhash window.
4. **Prioritize `LedgerHQ/app-solana` TxV1/TxV2 parser + multi-APDU signature return support:** Issue #248 confirms `app-solana` still cannot parse Transaction V1 (4,096 B), let alone 8 KiB/12 KiB PQ TxV2 or 10-APDU ML-DSA-44 responses.
