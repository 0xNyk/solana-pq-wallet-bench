#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

echo "=== [1/5] Native Rust (x86_64) benchmark + Ledger APDU & hardware models ==="
cargo run --release -- "$ROOT/results_native.json"

echo "=== [2/5] Build WASM (wasm32-unknown-unknown + wasm-opt -Oz) ==="
mkdir -p "$ROOT/wasm-bench/artifacts"
for feat in ed25519 ml-dsa-44 fn-dsa-512 slh-dsa-128f slh-dsa-128s all; do
  echo "  Building wasm feature: $feat"
  cargo build --manifest-path "$ROOT/wasm-bench/Cargo.toml" \
    --target wasm32-unknown-unknown --release --no-default-features --features "$feat"
  RAW="$ROOT/wasm-bench/artifacts/$feat.raw.wasm"
  OPT="$ROOT/wasm-bench/artifacts/$feat.opt.wasm"
  cp "$ROOT/wasm-bench/target/wasm32-unknown-unknown/release/solana_pq_wasm_bench.wasm" "$RAW"
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals "$RAW" -o "$OPT"
done

echo "=== [3/5] Run Browser WASM benchmark in Node 24 V8 ==="
node "$ROOT/js-bench/bench-wasm.mjs" "$ROOT/wasm-bench/artifacts" "$ROOT/results_wasm.json"

echo "=== [4/5] Run Pure JS (@noble/post-quantum@0.8.0) benchmark in Node 24 V8 ==="
node "$ROOT/js-bench/bench-js.mjs" "$ROOT/results_js.json"

echo "=== [5/5] Build Cortex-M4 (thumbv7em-none-eabi) no_std ELFs + arm-none-eabi-size ==="
python3 - <<'PY'
import json, subprocess
from pathlib import Path

root = Path("/workspace/solana-pq-wallet-bench")
feats = ["ed25519", "ml-dsa-44", "fn-dsa-512", "slh-dsa-128f", "slh-dsa-128s"]
rows = []
for feat in feats:
    print(f"  Building Cortex-M4 ELF: {feat}")
    subprocess.run(
        [
            "cargo", "build",
            "--target", "thumbv7em-none-eabi",
            "--release", "--no-default-features", "--features", feat,
        ],
        cwd=str(root / "mcu-bench"),
        check=True,
    )
    elf = root / "mcu-bench/target/thumbv7em-none-eabi/release/solana-pq-mcu-bench"
    out = subprocess.check_output(["arm-none-eabi-size", "-A", str(elf)], text=True)
    sections = {}
    for line in out.splitlines():
        parts = line.split()
        if len(parts) >= 2 and parts[0].startswith("."):
            try:
                sections[parts[0]] = int(parts[1])
            except ValueError:
                pass
    text = sections.get(".text", 0)
    rodata = sections.get(".rodata", 0)
    data = sections.get(".data", 0)
    bss = sections.get(".bss", 0)
    flash = text + rodata + data
    static_ram = data + bss
    rows.append({
        "scheme": feat,
        "target": "thumbv7em-none-eabi",
        "text_bytes": text,
        "rodata_bytes": rodata,
        "data_bytes": data,
        "bss_bytes": bss,
        "flash_bytes": flash,
        "static_ram_bytes": static_ram,
        "fits_ledger_400kb_flash": flash < 400 * 1024,
    })
    print(f"    {feat:14s}: flash={flash:7d} B (text={text}, rodata={rodata}) | static_ram={static_ram} B")

(root / "results_mcu.json").write_text(json.dumps({"cortex_m4_elf": rows}, indent=2) + "\n")
PY

python3 "$ROOT/scripts/merge_results.py"
echo "=== DONE: results.json and results.csv ready ==="
