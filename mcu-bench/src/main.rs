#![no_std]
#![no_main]

use core::hint::black_box;
use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};

struct BumpAlloc;
static mut HEAP: [u8; 64 * 1024] = [0; 64 * 1024];
static NEXT: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for BumpAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align().max(4);
        let cur = NEXT.load(Ordering::Relaxed);
        let start = (cur + align - 1) & !(align - 1);
        let end = start + layout.size();
        if end > 64 * 1024 {
            return core::ptr::null_mut();
        }
        NEXT.store(end, Ordering::Relaxed);
        core::ptr::addr_of_mut!(HEAP).cast::<u8>().add(start)
    }
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[global_allocator]
static ALLOC: BumpAlloc = BumpAlloc;

use core::panic::PanicInfo;
use rand_chacha::ChaCha20Rng;
use rand_core::SeedableRng;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn Reset() -> ! {
    let mut rng = ChaCha20Rng::from_seed([0x42; 32]);
    let msg = [0x82u8; 200];

    #[cfg(feature = "ed25519")]
    {
        use ed25519_dalek::{Signer, SigningKey, Verifier};
        let sk = SigningKey::generate(&mut rng);
        let pk = sk.verifying_key();
        let sig = sk.sign(&msg);
        black_box(pk.verify(&msg, &sig).is_ok());
    }

    #[cfg(feature = "ml-dsa-44")]
    {
        use fips204::ml_dsa_44;
        use fips204::traits::{Signer, Verifier};
        if let Ok((pk, sk)) = ml_dsa_44::try_keygen_with_rng(&mut rng) {
            if let Ok(sig) = sk.try_sign_with_rng(&mut rng, &msg, &[]) {
                black_box(pk.verify(&msg, &sig, &[]));
            }
        }
    }

    #[cfg(feature = "fn-dsa-512")]
    {
        use fn_dsa::{
            signature_size, sign_key_size, vrfy_key_size, KeyPairGenerator,
            KeyPairGeneratorStandard, SigningKey, SigningKeyStandard, VerifyingKey,
            VerifyingKeyStandard, DOMAIN_NONE, FN_DSA_LOGN_512, HASH_ID_RAW,
        };
        let mut kg = KeyPairGeneratorStandard::default();
        let mut sk_buf = [0u8; sign_key_size(FN_DSA_LOGN_512)];
        let mut pk_buf = [0u8; vrfy_key_size(FN_DSA_LOGN_512)];
        kg.keygen(FN_DSA_LOGN_512, &mut rng, &mut sk_buf, &mut pk_buf);
        if let Some(mut sk) = SigningKeyStandard::decode(&sk_buf) {
            let mut sig = [0u8; signature_size(FN_DSA_LOGN_512)];
            sk.sign(&mut rng, &DOMAIN_NONE, &HASH_ID_RAW, &msg, &mut sig);
            if let Some(vk) = VerifyingKeyStandard::decode(&pk_buf) {
                black_box(vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_RAW, &msg));
            }
        }
    }

    #[cfg(feature = "slh-dsa-128f")]
    {
        use fips205::slh_dsa_shake_128f;
        use fips205::traits::{Signer, Verifier};
        if let Ok((pk, sk)) = slh_dsa_shake_128f::try_keygen_with_rng(&mut rng) {
            if let Ok(sig) = sk.try_sign_with_rng(&mut rng, &msg, &[], true) {
                black_box(pk.verify(&msg, &sig, &[]));
            }
        }
    }

    #[cfg(feature = "slh-dsa-128s")]
    {
        use fips205::slh_dsa_shake_128s;
        use fips205::traits::{Signer, Verifier};
        if let Ok((pk, sk)) = slh_dsa_shake_128s::try_keygen_with_rng(&mut rng) {
            if let Ok(sig) = sk.try_sign_with_rng(&mut rng, &msg, &[], true) {
                black_box(pk.verify(&msg, &sig, &[]));
            }
        }
    }

    let _ = (&mut rng, &msg);
    loop {}
}
