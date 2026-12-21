// Browser-extension WASM (wasm32-unknown-unknown + wasm-opt -Oz) benchmark in Node 24 V8.
import { performance } from "node:perf_hooks";
import { readFileSync, writeFileSync } from "node:fs";
import { gzipSync, brotliCompressSync } from "node:zlib";

function buildTxTransfer200b() {
  const buf = new Uint8Array(200);
  let pos = 0;
  buf.set([0x82, 0x01, 0x00, 0x01, 0x03], pos);
  pos += 5;
  for (let k = 0; k < 3; k++) {
    for (let b = 0; b < 32; b++) buf[pos++] = (k * 37 + b + 1) & 0xff;
  }
  for (let b = 0; b < 32; b++) buf[pos++] = (0xb0 + b) & 0xff;
  buf[pos++] = 0x02;
  for (let i = 1; pos < 200; i++) buf[pos++] = (i * 13 + 7) & 0xff;
  return buf;
}

function buildTxSwap1200b() {
  const buf = new Uint8Array(1200);
  let pos = 0;
  buf.set([0x82, 0x01, 0x00, 0x06, 24], pos);
  pos += 5;
  for (let k = 0; k < 24; k++) {
    for (let b = 0; b < 32; b++) buf[pos++] = (k * 53 + b + 3) & 0xff;
  }
  for (let b = 0; b < 32; b++) buf[pos++] = (0xc0 + b) & 0xff;
  buf[pos++] = 0x06;
  for (let i = 1; pos < 1200; i++) buf[pos++] = (i * 29 + 11) & 0xff;
  return buf;
}

function summarize(samples) {
  samples.sort((a, b) => a - b);
  const n = samples.length;
  const pct = (p) => samples[Math.min(n - 1, Math.round((p / 100) * (n - 1)))];
  const mean = samples.reduce((a, b) => a + b, 0) / n;
  return {
    iterations: n,
    p50_ms: pct(50),
    p95_ms: pct(95),
    p99_ms: pct(99),
    max_ms: samples[n - 1],
    mean_ms: mean,
    ops_per_sec: mean > 0 ? 1000 / mean : 0,
  };
}

function timeLoop(iters, fn) {
  for (let i = 0; i < Math.min(3, iters); i++) fn();
  const samples = [];
  for (let i = 0; i < iters; i++) {
    const t0 = performance.now();
    fn();
    samples.push(performance.now() - t0);
  }
  return summarize(samples);
}

const wasmDir = process.argv[2] || "../wasm-bench/artifacts";
const outPath = process.argv[3] || "../results_wasm.json";

const specs = [
  {
    scheme: "ed25519",
    file: "ed25519",
    pkBytes: 32,
    skBytes: 32,
    sigBytes: 64,
    keygenFn: "ed25519_keygen",
    signFn: "ed25519_sign",
    verifyFn: "ed25519_verify",
    signTakesSeed: false,
    keygenIters: 200,
    iters: 200,
  },
  {
    scheme: "ml-dsa-44",
    file: "ml-dsa-44",
    pkBytes: 1312,
    skBytes: 2560,
    sigBytes: 2420,
    keygenFn: "mldsa44_keygen",
    signFn: "mldsa44_sign",
    verifyFn: "mldsa44_verify",
    signTakesSeed: true,
    keygenIters: 200,
    iters: 200,
  },
  {
    scheme: "fn-dsa-512",
    file: "fn-dsa-512",
    pkBytes: 897,
    skBytes: 1345,
    sigBytes: 666,
    keygenFn: "fndsa512_keygen",
    signFn: "fndsa512_sign",
    verifyFn: "fndsa512_verify",
    signTakesSeed: true,
    keygenIters: 40,
    iters: 200,
  },
  {
    scheme: "slh-dsa-shake-128f",
    file: "slh-dsa-128f",
    pkBytes: 32,
    skBytes: 64,
    sigBytes: 17088,
    keygenFn: "slh128f_keygen",
    signFn: "slh128f_sign",
    verifyFn: "slh128f_verify",
    signTakesSeed: true,
    keygenIters: 20,
    iters: 20,
  },
  {
    scheme: "slh-dsa-shake-128s",
    file: "slh-dsa-128s",
    pkBytes: 32,
    skBytes: 64,
    sigBytes: 7856,
    keygenFn: "slh128s_keygen",
    signFn: "slh128s_sign",
    verifyFn: "slh128s_verify",
    signTakesSeed: true,
    keygenIters: 5,
    iters: 5,
  },
];

const payloads = [
  { name: "tx_transfer_200b", bytes: buildTxTransfer200b() },
  { name: "tx_swap_1200b", bytes: buildTxSwap1200b() },
];

// Measure combined "all" wasm bundle too
const allRaw = readFileSync(`${wasmDir}/all.raw.wasm`);
const allOpt = readFileSync(`${wasmDir}/all.opt.wasm`);
const tAll0 = performance.now();
const allInst = await WebAssembly.instantiate(allOpt, {});
const allInstMs = performance.now() - tAll0;
const combinedBundle = {
  scheme: "all",
  raw_wasm_bytes: allRaw.length,
  opt_wasm_bytes: allOpt.length,
  gzip_bytes: gzipSync(allOpt, { level: 9 }).length,
  brotli_bytes: brotliCompressSync(allOpt).length,
  instantiate_ms: allInstMs,
  initial_linear_memory_kib: allInst.instance.exports.memory.buffer.byteLength / 1024,
};

const results = [];
for (const sp of specs) {
  const rawBytes = readFileSync(`${wasmDir}/${sp.file}.raw.wasm`);
  const optBytes = readFileSync(`${wasmDir}/${sp.file}.opt.wasm`);
  const gzBytes = gzipSync(optBytes, { level: 9 }).length;
  const brBytes = brotliCompressSync(optBytes).length;

  const t0 = performance.now();
  const { instance } = await WebAssembly.instantiate(optBytes, {});
  const instantiateMs = performance.now() - t0;

  const exp = instance.exports;
  const initMemKib = exp.memory.buffer.byteLength / 1024;

  const pkPtr = exp.wasm_alloc(sp.pkBytes);
  const skPtr = exp.wasm_alloc(sp.skBytes);
  const sigPtr = exp.wasm_alloc(sp.sigBytes);
  const msgPtr = exp.wasm_alloc(1200);

  let seed = 1n;
  const rcKg = exp[sp.keygenFn](seed++, pkPtr, skPtr);
  if (rcKg !== 0) throw new Error("WASM keygen failed: " + sp.scheme);

  for (const p of payloads) {
    new Uint8Array(exp.memory.buffer, msgPtr, p.bytes.length).set(p.bytes);

    const doSign = () => {
      const rc = sp.signTakesSeed
        ? exp[sp.signFn](seed++, skPtr, msgPtr, p.bytes.length, sigPtr)
        : exp[sp.signFn](skPtr, msgPtr, p.bytes.length, sigPtr);
      if (rc !== 0) throw new Error("WASM sign failed: " + sp.scheme);
    };
    doSign();
    const ok = exp[sp.verifyFn](pkPtr, msgPtr, p.bytes.length, sigPtr);
    if (ok !== 1) throw new Error("WASM verify failed: " + sp.scheme);

    const keygen = timeLoop(sp.keygenIters, () => {
      exp[sp.keygenFn](seed++, pkPtr, skPtr);
    });
    const sign = timeLoop(sp.iters, doSign);
    const verify = timeLoop(sp.iters, () => {
      const v = exp[sp.verifyFn](pkPtr, msgPtr, p.bytes.length, sigPtr);
      if (v !== 1) throw new Error("verify mismatch");
    });

    const finalMemKib = exp.memory.buffer.byteLength / 1024;
    results.push({
      tier: "wasm32_v8",
      scheme: sp.scheme,
      payload_name: p.name,
      payload_bytes: p.bytes.length,
      pubkey_bytes: sp.pkBytes,
      seckey_bytes: sp.skBytes,
      sig_bytes: sp.sigBytes,
      raw_wasm_bytes: rawBytes.length,
      opt_wasm_bytes: optBytes.length,
      gzip_bytes: gzBytes,
      brotli_bytes: brBytes,
      instantiate_ms: instantiateMs,
      initial_linear_memory_kib: initMemKib,
      peak_linear_memory_kib: finalMemKib,
      keygen,
      sign,
      verify,
    });
    console.error(
      `  [WASM ${sp.scheme.padEnd(18)}] ${p.name.padEnd(16)} | sign p50=${sign.p50_ms.toFixed(3).padStart(9)} ms | opt=${(optBytes.length / 1024).toFixed(1)} KiB gz=${(gzBytes / 1024).toFixed(1)} KiB`
    );
  }
}

writeFileSync(
  outPath,
  JSON.stringify({ node_version: process.version, combined_all_bundle: combinedBundle, wasm32_v8: results }, null, 2)
);
console.error("Wrote " + outPath);
