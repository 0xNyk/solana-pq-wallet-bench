// Pure JS (@noble/post-quantum@0.8.0 + @noble/curves@2.5.0) Solana TxV2 benchmark in Node 24 V8.
import { performance } from "node:perf_hooks";
import { writeFileSync, mkdirSync, readFileSync } from "node:fs";
import { gzipSync, brotliCompressSync } from "node:zlib";
import { execFileSync } from "node:child_process";
import { ed25519 } from "@noble/curves/ed25519.js";
import { ml_dsa44 } from "@noble/post-quantum/ml-dsa.js";
import { falcon512padded } from "@noble/post-quantum/falcon.js";
import { slh_dsa_shake_128s, slh_dsa_shake_128f } from "@noble/post-quantum/slh-dsa.js";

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

function measureBundle(name, entryCode) {
  const dir = new URL("./bundles/", import.meta.url).pathname;
  mkdirSync(dir, { recursive: true });
  const entryPath = dir + name + ".entry.mjs";
  const outPath = dir + name + ".min.mjs";
  writeFileSync(entryPath, entryCode);
  execFileSync("bun", ["build", entryPath, "--outfile", outPath, "--minify", "--target=browser"], {
    stdio: "pipe",
  });
  const raw = readFileSync(outPath);
  const gz = gzipSync(raw, { level: 9 });
  const br = brotliCompressSync(raw);
  return {
    scheme: name,
    minified_bytes: raw.length,
    gzip_bytes: gz.length,
    brotli_bytes: br.length,
  };
}

const bundles = {
  ed25519: measureBundle("ed25519", 'export { ed25519 } from "@noble/curves/ed25519.js";'),
  "ml-dsa-44": measureBundle("ml-dsa-44", 'export { ml_dsa44 } from "@noble/post-quantum/ml-dsa.js";'),
  "fn-dsa-512": measureBundle("fn-dsa-512", 'export { falcon512padded } from "@noble/post-quantum/falcon.js";'),
  "slh-dsa-shake-128s": measureBundle("slh-dsa-shake-128s", 'export { slh_dsa_shake_128s } from "@noble/post-quantum/slh-dsa.js";'),
  "slh-dsa-shake-128f": measureBundle("slh-dsa-shake-128f", 'export { slh_dsa_shake_128f } from "@noble/post-quantum/slh-dsa.js";'),
  all: measureBundle(
    "all",
    [
      'export { ed25519 } from "@noble/curves/ed25519.js";',
      'export { ml_dsa44 } from "@noble/post-quantum/ml-dsa.js";',
      'export { falcon512padded } from "@noble/post-quantum/falcon.js";',
      'export { slh_dsa_shake_128s, slh_dsa_shake_128f } from "@noble/post-quantum/slh-dsa.js";',
    ].join("\n")
  ),
};

const payloads = [
  { name: "tx_transfer_200b", bytes: buildTxTransfer200b() },
  { name: "tx_swap_1200b", bytes: buildTxSwap1200b() },
];

const schemes = [
  {
    name: "ed25519",
    lib: "@noble/curves@2.5.0",
    keygenIters: 200,
    iters: 200,
    keygen: () => {
      const sk = ed25519.utils.randomSecretKey();
      const pk = ed25519.getPublicKey(sk);
      return { pk, sk };
    },
    sign: (msg, keys) => ed25519.sign(msg, keys.sk),
    verify: (sig, msg, keys) => ed25519.verify(sig, msg, keys.pk),
  },
  {
    name: "ml-dsa-44",
    lib: "@noble/post-quantum@0.8.0",
    keygenIters: 200,
    iters: 200,
    keygen: () => {
      const k = ml_dsa44.keygen();
      return { pk: k.publicKey, sk: k.secretKey };
    },
    sign: (msg, keys) => ml_dsa44.sign(msg, keys.sk),
    verify: (sig, msg, keys) => ml_dsa44.verify(sig, msg, keys.pk),
  },
  {
    name: "fn-dsa-512",
    lib: "@noble/post-quantum@0.8.0 (falcon512padded)",
    keygenIters: 30,
    iters: 200,
    keygen: () => {
      const k = falcon512padded.keygen();
      return { pk: k.publicKey, sk: k.secretKey };
    },
    sign: (msg, keys) => falcon512padded.sign(msg, keys.sk),
    verify: (sig, msg, keys) => falcon512padded.verify(sig, msg, keys.pk),
  },
  {
    name: "slh-dsa-shake-128f",
    lib: "@noble/post-quantum@0.8.0",
    keygenIters: 20,
    iters: 20,
    keygen: () => {
      const k = slh_dsa_shake_128f.keygen();
      return { pk: k.publicKey, sk: k.secretKey };
    },
    sign: (msg, keys) => slh_dsa_shake_128f.sign(msg, keys.sk),
    verify: (sig, msg, keys) => slh_dsa_shake_128f.verify(sig, msg, keys.pk),
  },
  {
    name: "slh-dsa-shake-128s",
    lib: "@noble/post-quantum@0.8.0",
    keygenIters: 5,
    iters: 5,
    keygen: () => {
      const k = slh_dsa_shake_128s.keygen();
      return { pk: k.publicKey, sk: k.secretKey };
    },
    sign: (msg, keys) => slh_dsa_shake_128s.sign(msg, keys.sk),
    verify: (sig, msg, keys) => slh_dsa_shake_128s.verify(sig, msg, keys.pk),
  },
];

const results = [];
for (const p of payloads) {
  for (const s of schemes) {
    const keys = s.keygen();
    const sig0 = s.sign(p.bytes, keys);
    if (!s.verify(sig0, p.bytes, keys)) {
      throw new Error("Verification failed for " + s.name);
    }

    const heapBefore = process.memoryUsage().heapUsed;
    const keygen = timeLoop(s.keygenIters, () => s.keygen());
    const sign = timeLoop(s.iters, () => s.sign(p.bytes, keys));
    const verify = timeLoop(s.iters, () => s.verify(sig0, p.bytes, keys));
    const heapAfter = process.memoryUsage().heapUsed;

    const b = bundles[s.name];
    const row = {
      tier: "pure_js_v8",
      scheme: s.name,
      library: s.lib,
      payload_name: p.name,
      payload_bytes: p.bytes.length,
      pubkey_bytes: keys.pk.length,
      seckey_bytes: keys.sk.length,
      sig_bytes: sig0.length,
      bundle_minified_bytes: b.minified_bytes,
      bundle_gzip_bytes: b.gzip_bytes,
      bundle_brotli_bytes: b.brotli_bytes,
      heap_delta_bytes: Math.max(0, heapAfter - heapBefore),
      keygen,
      sign,
      verify,
    };
    results.push(row);
    console.error(
      `  [JS ${s.name.padEnd(18)}] ${p.name.padEnd(16)} | sign p50=${sign.p50_ms.toFixed(3).padStart(9)} ms | gz=${(b.gzip_bytes / 1024).toFixed(1)} KiB`
    );
  }
}

const outPath = process.argv[2] || "../results_js.json";
writeFileSync(outPath, JSON.stringify({ node_version: process.version, bundles, pure_js_v8: results }, null, 2));
console.error("Wrote " + outPath);
