#!/usr/bin/env python3
"""Merge Native Rust, WASM V8, Pure JS V8, and Cortex-M4 ELF receipts into results.json and results.csv."""
import csv
import json
import platform
import subprocess
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path("/workspace/solana-pq-wallet-bench")


def read_json(name: str):
    return json.loads((ROOT / name).read_text(encoding="utf-8"))


def main():
    native = read_json("results_native.json")
    wasm = read_json("results_wasm.json")
    js = read_json("results_js.json")
    mcu = read_json("results_mcu.json")

    cpu_model = ""
    try:
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                cpu_model = line.split(":", 1)[1].strip()
                break
    except Exception:
        cpu_model = platform.processor()

    rustc_ver = subprocess.check_output(["rustc", "--version"], text=True).strip()
    node_ver = subprocess.check_output(["node", "--version"], text=True).strip()
    wasm_opt_ver = subprocess.check_output(["wasm-opt", "--version"], text=True).strip()
    arm_size_ver = subprocess.check_output(["arm-none-eabi-size", "--version"], text=True).splitlines()[0].strip()

    merged = {
        "metadata": {
            "generated_at_utc": datetime.now(timezone.utc).isoformat(),
            "host_os": platform.platform(),
            "cpu_model": cpu_model,
            "rustc": rustc_ver,
            "node": node_ver,
            "wasm_opt": wasm_opt_ver,
            "arm_none_eabi_size": arm_size_ver,
            "solana_slot_ms": native["solana_slot_ms"],
            "solana_blockhash_window_s": native["solana_blockhash_window_s"],
        },
        "native_rust_x86_64": native["native_rust_x86_64"],
        "wasm32_v8": wasm["wasm32_v8"],
        "wasm32_combined_bundle": wasm["combined_all_bundle"],
        "pure_js_v8": js["pure_js_v8"],
        "pure_js_bundles": js["bundles"],
        "cortex_m4_rust_no_std_elf": mcu["cortex_m4_elf"],
        "hardware_refs": {
            "ledger_devices": native["ledger_devices"],
            "pqm4_cortex_m4": native["pqm4_cortex_m4"],
            "trezor_model_t": native["trezor_model_t"],
        },
        "apdu_transport_200b": native["apdu_transport_200b"],
        "apdu_transport_1200b": native["apdu_transport_1200b"],
    }

    (ROOT / "results.json").write_text(json.dumps(merged, indent=2) + "\n", encoding="utf-8")

    # Flat CSV across all 3 runtime execution tiers for easy spreadsheet / script ingestion
    fieldnames = [
        "tier",
        "scheme",
        "payload_name",
        "payload_bytes",
        "pubkey_bytes",
        "seckey_bytes",
        "sig_bytes",
        "keygen_p50_ms",
        "keygen_p95_ms",
        "keygen_p99_ms",
        "sign_p50_ms",
        "sign_p95_ms",
        "sign_p99_ms",
        "sign_max_ms",
        "sign_ops_per_sec",
        "verify_p50_ms",
        "verify_p95_ms",
        "verify_p99_ms",
        "bundle_opt_or_min_bytes",
        "bundle_gzip_bytes",
        "bundle_brotli_bytes",
        "heap_or_mem_bytes",
        "stack_sign_bytes",
    ]

    rows = []
    for r in native["native_rust_x86_64"]:
        rows.append({
            "tier": r["tier"],
            "scheme": r["scheme"],
            "payload_name": r["payload_name"],
            "payload_bytes": r["payload_bytes"],
            "pubkey_bytes": r["pubkey_bytes"],
            "seckey_bytes": r["seckey_bytes"],
            "sig_bytes": r["sig_bytes"],
            "keygen_p50_ms": f"{r['keygen']['p50_ms']:.4f}",
            "keygen_p95_ms": f"{r['keygen']['p95_ms']:.4f}",
            "keygen_p99_ms": f"{r['keygen']['p99_ms']:.4f}",
            "sign_p50_ms": f"{r['sign']['p50_ms']:.4f}",
            "sign_p95_ms": f"{r['sign']['p95_ms']:.4f}",
            "sign_p99_ms": f"{r['sign']['p99_ms']:.4f}",
            "sign_max_ms": f"{r['sign']['max_ms']:.4f}",
            "sign_ops_per_sec": f"{r['sign']['ops_per_sec']:.2f}",
            "verify_p50_ms": f"{r['verify']['p50_ms']:.4f}",
            "verify_p95_ms": f"{r['verify']['p95_ms']:.4f}",
            "verify_p99_ms": f"{r['verify']['p99_ms']:.4f}",
            "bundle_opt_or_min_bytes": "",
            "bundle_gzip_bytes": "",
            "bundle_brotli_bytes": "",
            "heap_or_mem_bytes": r["heap_peak_sign_bytes"],
            "stack_sign_bytes": r["stack_peak_sign_bytes"],
        })

    for r in wasm["wasm32_v8"]:
        rows.append({
            "tier": r["tier"],
            "scheme": r["scheme"],
            "payload_name": r["payload_name"],
            "payload_bytes": r["payload_bytes"],
            "pubkey_bytes": r["pubkey_bytes"],
            "seckey_bytes": r["seckey_bytes"],
            "sig_bytes": r["sig_bytes"],
            "keygen_p50_ms": f"{r['keygen']['p50_ms']:.4f}",
            "keygen_p95_ms": f"{r['keygen']['p95_ms']:.4f}",
            "keygen_p99_ms": f"{r['keygen']['p99_ms']:.4f}",
            "sign_p50_ms": f"{r['sign']['p50_ms']:.4f}",
            "sign_p95_ms": f"{r['sign']['p95_ms']:.4f}",
            "sign_p99_ms": f"{r['sign']['p99_ms']:.4f}",
            "sign_max_ms": f"{r['sign']['max_ms']:.4f}",
            "sign_ops_per_sec": f"{r['sign']['ops_per_sec']:.2f}",
            "verify_p50_ms": f"{r['verify']['p50_ms']:.4f}",
            "verify_p95_ms": f"{r['verify']['p95_ms']:.4f}",
            "verify_p99_ms": f"{r['verify']['p99_ms']:.4f}",
            "bundle_opt_or_min_bytes": r["opt_wasm_bytes"],
            "bundle_gzip_bytes": r["gzip_bytes"],
            "bundle_brotli_bytes": r["brotli_bytes"],
            "heap_or_mem_bytes": int(r["peak_linear_memory_kib"] * 1024),
            "stack_sign_bytes": "",
        })

    for r in js["pure_js_v8"]:
        rows.append({
            "tier": r["tier"],
            "scheme": r["scheme"],
            "payload_name": r["payload_name"],
            "payload_bytes": r["payload_bytes"],
            "pubkey_bytes": r["pubkey_bytes"],
            "seckey_bytes": r["seckey_bytes"],
            "sig_bytes": r["sig_bytes"],
            "keygen_p50_ms": f"{r['keygen']['p50_ms']:.4f}",
            "keygen_p95_ms": f"{r['keygen']['p95_ms']:.4f}",
            "keygen_p99_ms": f"{r['keygen']['p99_ms']:.4f}",
            "sign_p50_ms": f"{r['sign']['p50_ms']:.4f}",
            "sign_p95_ms": f"{r['sign']['p95_ms']:.4f}",
            "sign_p99_ms": f"{r['sign']['p99_ms']:.4f}",
            "sign_max_ms": f"{r['sign']['max_ms']:.4f}",
            "sign_ops_per_sec": f"{r['sign']['ops_per_sec']:.2f}",
            "verify_p50_ms": f"{r['verify']['p50_ms']:.4f}",
            "verify_p95_ms": f"{r['verify']['p95_ms']:.4f}",
            "verify_p99_ms": f"{r['verify']['p99_ms']:.4f}",
            "bundle_opt_or_min_bytes": r["bundle_minified_bytes"],
            "bundle_gzip_bytes": r["bundle_gzip_bytes"],
            "bundle_brotli_bytes": r["bundle_brotli_bytes"],
            "heap_or_mem_bytes": r["heap_delta_bytes"],
            "stack_sign_bytes": "",
        })

    with (ROOT / "results.csv").open("w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)

    print(f"Merged {len(rows)} benchmark rows into results.json and results.csv")


if __name__ == "__main__":
    main()
