//! Minimal zero-import WASM signer/verifier benchmark crate for Solana PQ schemes.
//! Compiled with opt-level="z", LTO, and wasm-opt -Oz for realistic browser-extension budgets.

use rand_chacha::ChaCha20Rng;
use rand_core::SeedableRng;
use std::alloc::{alloc, dealloc, Layout};
use std::slice;

#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let layout = Layout::from_size_align(len.max(1), 8).unwrap();
    unsafe { alloc(layout) }
}

#[no_mangle]
pub extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    let layout = Layout::from_size_align(len.max(1), 8).unwrap();
    unsafe { dealloc(ptr, layout) }
}

fn rng_from_seed(seed_u64: u64) -> ChaCha20Rng {
    let mut seed = [0u8; 32];
    seed[0..8].copy_from_slice(&seed_u64.to_le_bytes());
    seed[8..16].copy_from_slice(&seed_u64.wrapping_mul(0x9E37_79B9_7F4A_7C15).to_le_bytes());
    ChaCha20Rng::from_seed(seed)
}

#[cfg(feature = "ed25519")]
mod ed25519_exports {
    use super::*;
    use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

    #[no_mangle]
    pub extern "C" fn ed25519_keygen(seed: u64, pk_out: *mut u8, sk_out: *mut u8) -> i32 {
        let mut rng = rng_from_seed(seed);
        let sk = SigningKey::generate(&mut rng);
        let pk = sk.verifying_key();
        unsafe {
            slice::from_raw_parts_mut(pk_out, 32).copy_from_slice(pk.as_bytes());
            slice::from_raw_parts_mut(sk_out, 32).copy_from_slice(sk.as_bytes());
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn ed25519_sign(
        sk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_out: *mut u8,
    ) -> i32 {
        let sk_bytes: [u8; 32] = unsafe { slice::from_raw_parts(sk_ptr, 32) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let sk = SigningKey::from_bytes(&sk_bytes);
        let sig = sk.sign(msg);
        unsafe {
            slice::from_raw_parts_mut(sig_out, 64).copy_from_slice(&sig.to_bytes());
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn ed25519_verify(
        pk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_ptr: *const u8,
    ) -> i32 {
        let pk_bytes: [u8; 32] = unsafe { slice::from_raw_parts(pk_ptr, 32) }.try_into().unwrap();
        let sig_bytes: [u8; 64] = unsafe { slice::from_raw_parts(sig_ptr, 64) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(pk) = VerifyingKey::from_bytes(&pk_bytes) else {
            return 0;
        };
        let sig = Signature::from_bytes(&sig_bytes);
        i32::from(pk.verify(msg, &sig).is_ok())
    }
}

#[cfg(feature = "ml-dsa-44")]
mod ml_dsa_44_exports {
    use super::*;
    use fips204::ml_dsa_44;
    use fips204::traits::{SerDes, Signer, Verifier};

    #[no_mangle]
    pub extern "C" fn mldsa44_keygen(seed: u64, pk_out: *mut u8, sk_out: *mut u8) -> i32 {
        let mut rng = rng_from_seed(seed);
        let Ok((pk, sk)) = ml_dsa_44::try_keygen_with_rng(&mut rng) else {
            return -1;
        };
        unsafe {
            slice::from_raw_parts_mut(pk_out, 1312).copy_from_slice(&pk.into_bytes());
            slice::from_raw_parts_mut(sk_out, 2560).copy_from_slice(&sk.into_bytes());
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn mldsa44_sign(
        seed: u64,
        sk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_out: *mut u8,
    ) -> i32 {
        let mut rng = rng_from_seed(seed);
        let sk_bytes: [u8; 2560] = unsafe { slice::from_raw_parts(sk_ptr, 2560) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(sk) = ml_dsa_44::PrivateKey::try_from_bytes(sk_bytes) else {
            return -1;
        };
        let Ok(sig) = sk.try_sign_with_rng(&mut rng, msg, &[]) else {
            return -2;
        };
        unsafe {
            slice::from_raw_parts_mut(sig_out, 2420).copy_from_slice(&sig);
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn mldsa44_verify(
        pk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_ptr: *const u8,
    ) -> i32 {
        let pk_bytes: [u8; 1312] = unsafe { slice::from_raw_parts(pk_ptr, 1312) }.try_into().unwrap();
        let sig_bytes: [u8; 2420] = unsafe { slice::from_raw_parts(sig_ptr, 2420) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(pk) = ml_dsa_44::PublicKey::try_from_bytes(pk_bytes) else {
            return 0;
        };
        i32::from(pk.verify(msg, &sig_bytes, &[]))
    }
}

#[cfg(feature = "fn-dsa-512")]
mod fn_dsa_512_exports {
    use super::*;
    use fn_dsa::{
        signature_size, sign_key_size, vrfy_key_size, KeyPairGenerator, KeyPairGeneratorStandard,
        SigningKey, SigningKeyStandard, VerifyingKey, VerifyingKeyStandard, DOMAIN_NONE,
        FN_DSA_LOGN_512, HASH_ID_RAW,
    };

    #[no_mangle]
    pub extern "C" fn fndsa512_keygen(seed: u64, pk_out: *mut u8, sk_out: *mut u8) -> i32 {
        let mut rng = rng_from_seed(seed);
        let mut kg = KeyPairGeneratorStandard::default();
        let sk_slice = unsafe { slice::from_raw_parts_mut(sk_out, sign_key_size(FN_DSA_LOGN_512)) };
        let pk_slice = unsafe { slice::from_raw_parts_mut(pk_out, vrfy_key_size(FN_DSA_LOGN_512)) };
        kg.keygen(FN_DSA_LOGN_512, &mut rng, sk_slice, pk_slice);
        0
    }

    #[no_mangle]
    pub extern "C" fn fndsa512_sign(
        seed: u64,
        sk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_out: *mut u8,
    ) -> i32 {
        let mut rng = rng_from_seed(seed);
        let sk_slice = unsafe { slice::from_raw_parts(sk_ptr, sign_key_size(FN_DSA_LOGN_512)) };
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let sig_slice = unsafe { slice::from_raw_parts_mut(sig_out, signature_size(FN_DSA_LOGN_512)) };
        let Some(mut sk) = SigningKeyStandard::decode(sk_slice) else {
            return -1;
        };
        sk.sign(&mut rng, &DOMAIN_NONE, &HASH_ID_RAW, msg, sig_slice);
        0
    }

    #[no_mangle]
    pub extern "C" fn fndsa512_verify(
        pk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_ptr: *const u8,
    ) -> i32 {
        let pk_slice = unsafe { slice::from_raw_parts(pk_ptr, vrfy_key_size(FN_DSA_LOGN_512)) };
        let sig_slice = unsafe { slice::from_raw_parts(sig_ptr, signature_size(FN_DSA_LOGN_512)) };
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Some(vk) = VerifyingKeyStandard::decode(pk_slice) else {
            return 0;
        };
        i32::from(vk.verify(sig_slice, &DOMAIN_NONE, &HASH_ID_RAW, msg))
    }
}

#[cfg(feature = "slh-dsa-128f")]
mod slh_128f_exports {
    use super::*;
    use fips205::slh_dsa_shake_128f;
    use fips205::traits::{SerDes, Signer, Verifier};

    #[no_mangle]
    pub extern "C" fn slh128f_keygen(seed: u64, pk_out: *mut u8, sk_out: *mut u8) -> i32 {
        let mut rng = rng_from_seed(seed);
        let Ok((pk, sk)) = slh_dsa_shake_128f::try_keygen_with_rng(&mut rng) else {
            return -1;
        };
        unsafe {
            slice::from_raw_parts_mut(pk_out, 32).copy_from_slice(&pk.into_bytes());
            slice::from_raw_parts_mut(sk_out, 64).copy_from_slice(&sk.into_bytes());
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn slh128f_sign(
        seed: u64,
        sk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_out: *mut u8,
    ) -> i32 {
        let mut rng = rng_from_seed(seed);
        let sk_bytes: [u8; 64] = unsafe { slice::from_raw_parts(sk_ptr, 64) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(sk) = slh_dsa_shake_128f::PrivateKey::try_from_bytes(sk_bytes) else {
            return -1;
        };
        let Ok(sig) = sk.try_sign_with_rng(&mut rng, msg, &[], true) else {
            return -2;
        };
        unsafe {
            slice::from_raw_parts_mut(sig_out, 17088).copy_from_slice(&sig);
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn slh128f_verify(
        pk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_ptr: *const u8,
    ) -> i32 {
        let pk_bytes: [u8; 32] = unsafe { slice::from_raw_parts(pk_ptr, 32) }.try_into().unwrap();
        let sig_bytes: [u8; 17088] = unsafe { slice::from_raw_parts(sig_ptr, 17088) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(pk) = slh_dsa_shake_128f::PublicKey::try_from_bytes(pk_bytes) else {
            return 0;
        };
        i32::from(pk.verify(msg, &sig_bytes, &[]))
    }
}

#[cfg(feature = "slh-dsa-128s")]
mod slh_128s_exports {
    use super::*;
    use fips205::slh_dsa_shake_128s;
    use fips205::traits::{SerDes, Signer, Verifier};

    #[no_mangle]
    pub extern "C" fn slh128s_keygen(seed: u64, pk_out: *mut u8, sk_out: *mut u8) -> i32 {
        let mut rng = rng_from_seed(seed);
        let Ok((pk, sk)) = slh_dsa_shake_128s::try_keygen_with_rng(&mut rng) else {
            return -1;
        };
        unsafe {
            slice::from_raw_parts_mut(pk_out, 32).copy_from_slice(&pk.into_bytes());
            slice::from_raw_parts_mut(sk_out, 64).copy_from_slice(&sk.into_bytes());
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn slh128s_sign(
        seed: u64,
        sk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_out: *mut u8,
    ) -> i32 {
        let mut rng = rng_from_seed(seed);
        let sk_bytes: [u8; 64] = unsafe { slice::from_raw_parts(sk_ptr, 64) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(sk) = slh_dsa_shake_128s::PrivateKey::try_from_bytes(sk_bytes) else {
            return -1;
        };
        let Ok(sig) = sk.try_sign_with_rng(&mut rng, msg, &[], true) else {
            return -2;
        };
        unsafe {
            slice::from_raw_parts_mut(sig_out, 7856).copy_from_slice(&sig);
        }
        0
    }

    #[no_mangle]
    pub extern "C" fn slh128s_verify(
        pk_ptr: *const u8,
        msg_ptr: *const u8,
        msg_len: usize,
        sig_ptr: *const u8,
    ) -> i32 {
        let pk_bytes: [u8; 32] = unsafe { slice::from_raw_parts(pk_ptr, 32) }.try_into().unwrap();
        let sig_bytes: [u8; 7856] = unsafe { slice::from_raw_parts(sig_ptr, 7856) }.try_into().unwrap();
        let msg = unsafe { slice::from_raw_parts(msg_ptr, msg_len) };
        let Ok(pk) = slh_dsa_shake_128s::PublicKey::try_from_bytes(pk_bytes) else {
            return 0;
        };
        i32::from(pk.verify(msg, &sig_bytes, &[]))
    }
}
