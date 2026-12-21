//! CLI entrypoint for the Native Rust + Hardware/APDU Solana PQ wallet benchmark.

use serde::Serialize;
use solana_pq_wallet_bench::alloc_track::TrackingAlloc;
use solana_pq_wallet_bench::apdu_model::{compute_apdu_model, ApduTransportRow};
use solana_pq_wallet_bench::hardware_refs::{
    ledger_devices, pqm4_receipts, trezor_model_t_receipts, LedgerDeviceSpec, Pqm4Receipt,
    TrezorModelTReceipt,
};
use solana_pq_wallet_bench::native_bench::{run_all_native, NativeAlgoResult};
use solana_pq_wallet_bench::payloads::{SOLANA_BLOCKHASH_WINDOW_S, SOLANA_SLOT_MS};
use std::fs;

#[global_allocator]
static ALLOC: TrackingAlloc = TrackingAlloc;

#[derive(Serialize)]
struct NativeBundle {
    solana_slot_ms: f64,
    solana_blockhash_window_s: f64,
    native_rust_x86_64: Vec<NativeAlgoResult>,
    ledger_devices: Vec<LedgerDeviceSpec>,
    pqm4_cortex_m4: Vec<Pqm4Receipt>,
    trezor_model_t: Vec<TrezorModelTReceipt>,
    apdu_transport_200b: Vec<ApduTransportRow>,
    apdu_transport_1200b: Vec<ApduTransportRow>,
}

fn main() {
    let out_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "results_native.json".to_string());

    eprintln!("Running Solana PQ wallet-signing Native Rust (x86_64) benchmark...");
    let native_results = run_all_native();

    for r in &native_results {
        eprintln!(
            "  [{:20}] {:16} | sign p50={:8.3} ms p99={:8.3} ms max={:8.3} ms | heap_sign={:6} B | stack_sign={:6} B",
            r.scheme,
            r.payload_name,
            r.sign.p50_ms,
            r.sign.p99_ms,
            r.sign.max_ms,
            r.heap_peak_sign_bytes,
            r.stack_peak_sign_bytes
        );
    }

    let bundle = NativeBundle {
        solana_slot_ms: SOLANA_SLOT_MS,
        solana_blockhash_window_s: SOLANA_BLOCKHASH_WINDOW_S,
        native_rust_x86_64: native_results,
        ledger_devices: ledger_devices(),
        pqm4_cortex_m4: pqm4_receipts(),
        trezor_model_t: trezor_model_t_receipts(),
        apdu_transport_200b: compute_apdu_model(200),
        apdu_transport_1200b: compute_apdu_model(1_200),
    };

    let json = serde_json::to_string_pretty(&bundle).expect("serialize native results");
    fs::write(&out_path, json).expect("write native results json");
    eprintln!("Wrote {}", out_path);
}
