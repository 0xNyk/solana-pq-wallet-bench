//! Native Rust (x86_64) wallet-signing benchmark suite across 5 algorithms and 2 Solana TxV2 payloads.

use crate::alloc_track::measure_heap;
use crate::payloads::{tx_swap_1200b, tx_transfer_200b};
use crate::stack_probe::measure_peak_stack_bytes;
use ed25519_dalek::{Signature as EdSig, Signer as EdSigner, SigningKey as EdSk, Verifier as EdVerifier};
use fips204::ml_dsa_44;
use fips204::traits::{SerDes as Fips204SerDes, Signer as Fips204Signer, Verifier as Fips204Verifier};
use fips205::{slh_dsa_shake_128f, slh_dsa_shake_128s};
use fips205::traits::{SerDes as Fips205SerDes, Signer as Fips205Signer, Verifier as Fips205Verifier};
use fn_dsa::{
    signature_size, sign_key_size, vrfy_key_size, KeyPairGenerator, KeyPairGeneratorStandard,
    SigningKey as FnSigningKey, SigningKeyStandard, VerifyingKey as FnVerifyingKey,
    VerifyingKeyStandard, DOMAIN_NONE, FN_DSA_LOGN_512, HASH_ID_RAW,
};
use ml_dsa::{Generate as MlGenerate, Keypair as MlKeypair, MlDsa44, SigningKey as MlSigningKey, Signer as MlSigner, Verifier as MlVerifier};
use rand_chacha::ChaCha20Rng;
use rand_core_06::SeedableRng;
use serde::Serialize;
use std::hint::black_box;
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct LatencyStats {
    pub iterations: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub mean_ms: f64,
    pub ops_per_sec: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeAlgoResult {
    pub tier: &'static str,
    pub scheme: &'static str,
    pub crate_name: &'static str,
    pub payload_name: &'static str,
    pub payload_bytes: usize,
    pub pubkey_bytes: usize,
    pub seckey_bytes: usize,
    pub sig_bytes: usize,
    pub keygen: LatencyStats,
    pub sign: LatencyStats,
    pub verify: LatencyStats,
    pub heap_peak_keygen_bytes: usize,
    pub heap_peak_sign_bytes: usize,
    pub heap_peak_verify_bytes: usize,
    pub stack_peak_keygen_bytes: usize,
    pub stack_peak_sign_bytes: usize,
    pub stack_peak_verify_bytes: usize,
}

fn summarize(mut samples_ms: Vec<f64>) -> LatencyStats {
    assert!(!samples_ms.is_empty());
    samples_ms.sort_by(|a, b| a.total_cmp(b));
    let n = samples_ms.len();
    let pct = |p: f64| -> f64 {
        let idx = ((p / 100.0) * (n - 1) as f64).round() as usize;
        samples_ms[idx.min(n - 1)]
    };
    let mean_ms = samples_ms.iter().sum::<f64>() / (n as f64);
    LatencyStats {
        iterations: n,
        p50_ms: pct(50.0),
        p95_ms: pct(95.0),
        p99_ms: pct(99.0),
        max_ms: samples_ms[n - 1],
        mean_ms,
        ops_per_sec: if mean_ms > 0.0 { 1000.0 / mean_ms } else { 0.0 },
    }
}

fn time_loop<F: FnMut()>(iters: usize, mut f: F) -> LatencyStats {
    // 3 warmup iterations
    for _ in 0..iters.min(3) {
        f();
    }
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        f();
        samples.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    summarize(samples)
}

pub fn bench_ed25519(payload_name: &'static str, msg: &[u8], iters: usize) -> NativeAlgoResult {
    let mut rng = ChaCha20Rng::from_seed([0x11; 32]);
    let keygen = time_loop(iters, || {
        let sk = EdSk::generate(&mut rng);
        black_box(sk.verifying_key());
    });
    let sk = EdSk::generate(&mut rng);
    let vk = sk.verifying_key();
    let sign = time_loop(iters, || {
        let sig: EdSig = sk.sign(msg);
        black_box(sig);
    });
    let sig: EdSig = sk.sign(msg);
    assert!(vk.verify(msg, &sig).is_ok());
    let verify = time_loop(iters, || {
        black_box(vk.verify(msg, &sig).is_ok());
    });

    let (_, hk) = measure_heap(|| {
        let mut r = ChaCha20Rng::from_seed([0x12; 32]);
        black_box(EdSk::generate(&mut r))
    });
    let (_, hs) = measure_heap(|| black_box(sk.sign(msg)));
    let (_, hv) = measure_heap(|| black_box(vk.verify(msg, &sig).is_ok()));

    let msg_owned = msg.to_vec();
    let sk_bytes = sk.to_bytes();
    let vk_bytes = vk.to_bytes();
    let sig_bytes_arr = sig.to_bytes();

    let stack_k = measure_peak_stack_bytes(|| {
        let mut r = ChaCha20Rng::from_seed([0x13; 32]);
        black_box(EdSk::generate(&mut r));
    });
    let m1 = msg_owned.clone();
    let stack_s = measure_peak_stack_bytes(move || {
        let s = EdSk::from_bytes(&sk_bytes);
        black_box(s.sign(&m1));
    });
    let m2 = msg_owned;
    let stack_v = measure_peak_stack_bytes(move || {
        let v = ed25519_dalek::VerifyingKey::from_bytes(&vk_bytes).unwrap();
        let sg = EdSig::from_bytes(&sig_bytes_arr);
        black_box(v.verify(&m2, &sg).is_ok());
    });

    NativeAlgoResult {
        tier: "native_rust_x86_64",
        scheme: "ed25519",
        crate_name: "ed25519-dalek 2.2.0",
        payload_name,
        payload_bytes: msg.len(),
        pubkey_bytes: 32,
        seckey_bytes: 32,
        sig_bytes: 64,
        keygen,
        sign,
        verify,
        heap_peak_keygen_bytes: hk.peak_delta_bytes,
        heap_peak_sign_bytes: hs.peak_delta_bytes,
        heap_peak_verify_bytes: hv.peak_delta_bytes,
        stack_peak_keygen_bytes: stack_k,
        stack_peak_sign_bytes: stack_s,
        stack_peak_verify_bytes: stack_v,
    }
}

pub fn bench_ml_dsa_44_fips204(payload_name: &'static str, msg: &[u8], iters: usize) -> NativeAlgoResult {
    let keygen = time_loop(iters, || {
        let (pk, sk) = ml_dsa_44::try_keygen().expect("ml-dsa-44 keygen");
        black_box((pk, sk));
    });
    let (pk, sk) = ml_dsa_44::try_keygen().expect("ml-dsa-44 keygen");
    let sign = time_loop(iters, || {
        let sig = sk.try_sign(msg, &[]).expect("ml-dsa-44 sign");
        black_box(sig);
    });
    let sig = sk.try_sign(msg, &[]).expect("ml-dsa-44 sign");
    assert!(pk.verify(msg, &sig, &[]));
    let verify = time_loop(iters, || {
        black_box(pk.verify(msg, &sig, &[]));
    });

    let (_, hk) = measure_heap(|| black_box(ml_dsa_44::try_keygen().expect("keygen")));
    let (_, hs) = measure_heap(|| black_box(sk.try_sign(msg, &[]).expect("sign")));
    let (_, hv) = measure_heap(|| black_box(pk.verify(msg, &sig, &[])));

    let pk_bytes = pk.into_bytes();
    let sk_bytes = sk.into_bytes();
    let msg_owned = msg.to_vec();

    let stack_k = measure_peak_stack_bytes(|| {
        black_box(ml_dsa_44::try_keygen().expect("keygen"));
    });
    let m1 = msg_owned.clone();
    let stack_s = measure_peak_stack_bytes(move || {
        let sk2 = ml_dsa_44::PrivateKey::try_from_bytes(sk_bytes).expect("sk");
        black_box(sk2.try_sign(&m1, &[]).expect("sign"));
    });
    let m2 = msg_owned;
    let stack_v = measure_peak_stack_bytes(move || {
        let pk2 = ml_dsa_44::PublicKey::try_from_bytes(pk_bytes).expect("pk");
        black_box(pk2.verify(&m2, &sig, &[]));
    });

    NativeAlgoResult {
        tier: "native_rust_x86_64",
        scheme: "ml-dsa-44",
        crate_name: "fips204 0.5.2",
        payload_name,
        payload_bytes: msg.len(),
        pubkey_bytes: pk_bytes.len(),
        seckey_bytes: sk_bytes.len(),
        sig_bytes: sig.len(),
        keygen,
        sign,
        verify,
        heap_peak_keygen_bytes: hk.peak_delta_bytes,
        heap_peak_sign_bytes: hs.peak_delta_bytes,
        heap_peak_verify_bytes: hv.peak_delta_bytes,
        stack_peak_keygen_bytes: stack_k,
        stack_peak_sign_bytes: stack_s,
        stack_peak_verify_bytes: stack_v,
    }
}

pub fn bench_ml_dsa_44_rustcrypto(payload_name: &'static str, msg: &[u8], iters: usize) -> NativeAlgoResult {
    let keygen = time_loop(iters, || {
        let sk = MlSigningKey::<MlDsa44>::generate();
        black_box(sk);
    });
    let sk = MlSigningKey::<MlDsa44>::generate();
    let vk = sk.verifying_key();
    let sign = time_loop(iters, || {
        let sig = sk.sign(msg);
        black_box(sig);
    });
    let sig = sk.sign(msg);
    assert!(vk.verify(msg, &sig).is_ok());
    let verify = time_loop(iters, || {
        black_box(vk.verify(msg, &sig).is_ok());
    });

    let (_, hk) = measure_heap(|| black_box(MlSigningKey::<MlDsa44>::generate()));
    let (_, hs) = measure_heap(|| black_box(sk.sign(msg)));
    let (_, hv) = measure_heap(|| black_box(vk.verify(msg, &sig).is_ok()));

    let msg_owned = msg.to_vec();
    let stack_k = measure_peak_stack_bytes(|| {
        black_box(MlSigningKey::<MlDsa44>::generate());
    });
    let sk_clone = sk.clone();
    let m1 = msg_owned.clone();
    let stack_s = measure_peak_stack_bytes(move || {
        black_box(sk_clone.sign(&m1));
    });
    let vk_clone = vk.clone();
    let sig_clone = sig.clone();
    let m2 = msg_owned;
    let stack_v = measure_peak_stack_bytes(move || {
        black_box(vk_clone.verify(&m2, &sig_clone).is_ok());
    });

    NativeAlgoResult {
        tier: "native_rust_x86_64",
        scheme: "ml-dsa-44-rustcrypto",
        crate_name: "ml-dsa 0.1.3",
        payload_name,
        payload_bytes: msg.len(),
        pubkey_bytes: 1_312,
        seckey_bytes: 2_560,
        sig_bytes: 2_420,
        keygen,
        sign,
        verify,
        heap_peak_keygen_bytes: hk.peak_delta_bytes,
        heap_peak_sign_bytes: hs.peak_delta_bytes,
        heap_peak_verify_bytes: hv.peak_delta_bytes,
        stack_peak_keygen_bytes: stack_k,
        stack_peak_sign_bytes: stack_s,
        stack_peak_verify_bytes: stack_v,
    }
}

pub fn bench_fn_dsa_512(payload_name: &'static str, msg: &[u8], keygen_iters: usize, iters: usize) -> NativeAlgoResult {
    let mut rng = ChaCha20Rng::from_seed([0x22; 32]);
    let mut kg = KeyPairGeneratorStandard::default();
    let mut sk_buf = [0u8; sign_key_size(FN_DSA_LOGN_512)];
    let mut pk_buf = [0u8; vrfy_key_size(FN_DSA_LOGN_512)];

    let keygen = time_loop(keygen_iters, || {
        kg.keygen(FN_DSA_LOGN_512, &mut rng, &mut sk_buf, &mut pk_buf);
        black_box(&pk_buf);
    });
    kg.keygen(FN_DSA_LOGN_512, &mut rng, &mut sk_buf, &mut pk_buf);

    let mut sk = SigningKeyStandard::decode(&sk_buf).expect("fn-dsa sk decode");
    let vk = VerifyingKeyStandard::decode(&pk_buf).expect("fn-dsa pk decode");
    let mut sig = [0u8; signature_size(FN_DSA_LOGN_512)];

    let sign = time_loop(iters, || {
        sk.sign(&mut rng, &DOMAIN_NONE, &HASH_ID_RAW, msg, &mut sig);
        black_box(&sig);
    });
    sk.sign(&mut rng, &DOMAIN_NONE, &HASH_ID_RAW, msg, &mut sig);
    assert!(vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_RAW, msg));

    let verify = time_loop(iters, || {
        black_box(vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_RAW, msg));
    });

    let (_, hk) = measure_heap(|| {
        let mut r = ChaCha20Rng::from_seed([0x23; 32]);
        let mut g = KeyPairGeneratorStandard::default();
        let mut s = [0u8; sign_key_size(FN_DSA_LOGN_512)];
        let mut p = [0u8; vrfy_key_size(FN_DSA_LOGN_512)];
        g.keygen(FN_DSA_LOGN_512, &mut r, &mut s, &mut p);
        black_box(p);
    });
    let (_, hs) = measure_heap(|| {
        let mut r = ChaCha20Rng::from_seed([0x24; 32]);
        let mut out = [0u8; signature_size(FN_DSA_LOGN_512)];
        sk.sign(&mut r, &DOMAIN_NONE, &HASH_ID_RAW, msg, &mut out);
        black_box(out);
    });
    let (_, hv) = measure_heap(|| black_box(vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_RAW, msg)));

    let msg_owned = msg.to_vec();
    let stack_k = measure_peak_stack_bytes(|| {
        let mut r = ChaCha20Rng::from_seed([0x25; 32]);
        let mut g = KeyPairGeneratorStandard::default();
        let mut s = [0u8; sign_key_size(FN_DSA_LOGN_512)];
        let mut p = [0u8; vrfy_key_size(FN_DSA_LOGN_512)];
        g.keygen(FN_DSA_LOGN_512, &mut r, &mut s, &mut p);
        black_box(p);
    });
    let m1 = msg_owned.clone();
    let stack_s = measure_peak_stack_bytes(move || {
        let mut r = ChaCha20Rng::from_seed([0x26; 32]);
        let mut s = SigningKeyStandard::decode(&sk_buf).expect("sk");
        let mut out = [0u8; signature_size(FN_DSA_LOGN_512)];
        s.sign(&mut r, &DOMAIN_NONE, &HASH_ID_RAW, &m1, &mut out);
        black_box(out);
    });
    let m2 = msg_owned;
    let stack_v = measure_peak_stack_bytes(move || {
        let v = VerifyingKeyStandard::decode(&pk_buf).expect("vk");
        black_box(v.verify(&sig, &DOMAIN_NONE, &HASH_ID_RAW, &m2));
    });

    NativeAlgoResult {
        tier: "native_rust_x86_64",
        scheme: "fn-dsa-512",
        crate_name: "fn-dsa 0.4.0 (no_avx2)",
        payload_name,
        payload_bytes: msg.len(),
        pubkey_bytes: pk_buf.len(),
        seckey_bytes: sk_buf.len(),
        sig_bytes: sig.len(),
        keygen,
        sign,
        verify,
        heap_peak_keygen_bytes: hk.peak_delta_bytes,
        heap_peak_sign_bytes: hs.peak_delta_bytes,
        heap_peak_verify_bytes: hv.peak_delta_bytes,
        stack_peak_keygen_bytes: stack_k,
        stack_peak_sign_bytes: stack_s,
        stack_peak_verify_bytes: stack_v,
    }
}

pub fn bench_slh_dsa_128f(payload_name: &'static str, msg: &[u8], iters: usize) -> NativeAlgoResult {
    let keygen = time_loop(iters, || {
        let (pk, sk) = slh_dsa_shake_128f::try_keygen().expect("slh-128f keygen");
        black_box((pk, sk));
    });
    let (pk, sk) = slh_dsa_shake_128f::try_keygen().expect("slh-128f keygen");
    let sign = time_loop(iters, || {
        let sig = sk.try_sign(msg, &[], true).expect("slh-128f sign");
        black_box(sig);
    });
    let sig = sk.try_sign(msg, &[], true).expect("slh-128f sign");
    assert!(pk.verify(msg, &sig, &[]));
    let verify = time_loop(iters, || {
        black_box(pk.verify(msg, &sig, &[]));
    });

    let (_, hk) = measure_heap(|| black_box(slh_dsa_shake_128f::try_keygen().expect("keygen")));
    let (_, hs) = measure_heap(|| black_box(sk.try_sign(msg, &[], true).expect("sign")));
    let (_, hv) = measure_heap(|| black_box(pk.verify(msg, &sig, &[])));

    let pk_bytes = pk.into_bytes();
    let sk_bytes = sk.into_bytes();
    let msg_owned = msg.to_vec();

    let stack_k = measure_peak_stack_bytes(|| {
        black_box(slh_dsa_shake_128f::try_keygen().expect("keygen"));
    });
    let m1 = msg_owned.clone();
    let stack_s = measure_peak_stack_bytes(move || {
        let sk2 = slh_dsa_shake_128f::PrivateKey::try_from_bytes(sk_bytes).expect("sk");
        black_box(sk2.try_sign(&m1, &[], true).expect("sign"));
    });
    let m2 = msg_owned;
    let stack_v = measure_peak_stack_bytes(move || {
        let pk2 = slh_dsa_shake_128f::PublicKey::try_from_bytes(pk_bytes).expect("pk");
        black_box(pk2.verify(&m2, &sig, &[]));
    });

    NativeAlgoResult {
        tier: "native_rust_x86_64",
        scheme: "slh-dsa-shake-128f",
        crate_name: "fips205 0.5.0",
        payload_name,
        payload_bytes: msg.len(),
        pubkey_bytes: pk_bytes.len(),
        seckey_bytes: sk_bytes.len(),
        sig_bytes: sig.len(),
        keygen,
        sign,
        verify,
        heap_peak_keygen_bytes: hk.peak_delta_bytes,
        heap_peak_sign_bytes: hs.peak_delta_bytes,
        heap_peak_verify_bytes: hv.peak_delta_bytes,
        stack_peak_keygen_bytes: stack_k,
        stack_peak_sign_bytes: stack_s,
        stack_peak_verify_bytes: stack_v,
    }
}

pub fn bench_slh_dsa_128s(payload_name: &'static str, msg: &[u8], iters: usize) -> NativeAlgoResult {
    let keygen = time_loop(iters, || {
        let (pk, sk) = slh_dsa_shake_128s::try_keygen().expect("slh-128s keygen");
        black_box((pk, sk));
    });
    let (pk, sk) = slh_dsa_shake_128s::try_keygen().expect("slh-128s keygen");
    let sign = time_loop(iters, || {
        let sig = sk.try_sign(msg, &[], true).expect("slh-128s sign");
        black_box(sig);
    });
    let sig = sk.try_sign(msg, &[], true).expect("slh-128s sign");
    assert!(pk.verify(msg, &sig, &[]));
    let verify = time_loop(iters, || {
        black_box(pk.verify(msg, &sig, &[]));
    });

    let (_, hk) = measure_heap(|| black_box(slh_dsa_shake_128s::try_keygen().expect("keygen")));
    let (_, hs) = measure_heap(|| black_box(sk.try_sign(msg, &[], true).expect("sign")));
    let (_, hv) = measure_heap(|| black_box(pk.verify(msg, &sig, &[])));

    let pk_bytes = pk.into_bytes();
    let sk_bytes = sk.into_bytes();
    let msg_owned = msg.to_vec();

    let stack_k = measure_peak_stack_bytes(|| {
        black_box(slh_dsa_shake_128s::try_keygen().expect("keygen"));
    });
    let m1 = msg_owned.clone();
    let stack_s = measure_peak_stack_bytes(move || {
        let sk2 = slh_dsa_shake_128s::PrivateKey::try_from_bytes(sk_bytes).expect("sk");
        black_box(sk2.try_sign(&m1, &[], true).expect("sign"));
    });
    let m2 = msg_owned;
    let stack_v = measure_peak_stack_bytes(move || {
        let pk2 = slh_dsa_shake_128s::PublicKey::try_from_bytes(pk_bytes).expect("pk");
        black_box(pk2.verify(&m2, &sig, &[]));
    });

    NativeAlgoResult {
        tier: "native_rust_x86_64",
        scheme: "slh-dsa-shake-128s",
        crate_name: "fips205 0.5.0",
        payload_name,
        payload_bytes: msg.len(),
        pubkey_bytes: pk_bytes.len(),
        seckey_bytes: sk_bytes.len(),
        sig_bytes: sig.len(),
        keygen,
        sign,
        verify,
        heap_peak_keygen_bytes: hk.peak_delta_bytes,
        heap_peak_sign_bytes: hs.peak_delta_bytes,
        heap_peak_verify_bytes: hv.peak_delta_bytes,
        stack_peak_keygen_bytes: stack_k,
        stack_peak_sign_bytes: stack_s,
        stack_peak_verify_bytes: stack_v,
    }
}

pub fn run_all_native() -> Vec<NativeAlgoResult> {
    let p200 = tx_transfer_200b();
    let p1200 = tx_swap_1200b();
    let payloads: [(&'static str, &[u8]); 2] = [
        ("tx_transfer_200b", &p200),
        ("tx_swap_1200b", &p1200),
    ];

    let mut out = Vec::with_capacity(12);
    for (name, msg) in payloads {
        out.push(bench_ed25519(name, msg, 500));
        out.push(bench_ml_dsa_44_fips204(name, msg, 500));
        out.push(bench_ml_dsa_44_rustcrypto(name, msg, 500));
        out.push(bench_fn_dsa_512(name, msg, 100, 500));
        out.push(bench_slh_dsa_128f(name, msg, 50));
        out.push(bench_slh_dsa_128s(name, msg, 10));
    }
    out
}
