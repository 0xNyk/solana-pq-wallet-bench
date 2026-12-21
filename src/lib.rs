//! Solana Post-Quantum wallet-signing benchmark library.

pub mod alloc_track;
pub mod apdu_model;
pub mod hardware_refs;
pub mod native_bench;
pub mod payloads;
pub mod stack_probe;

#[cfg(test)]
mod tests {
    use crate::apdu_model::compute_apdu_model;
    use crate::hardware_refs::{ledger_devices, pqm4_receipts, trezor_model_t_receipts};
    use crate::native_bench::{
        bench_ed25519, bench_fn_dsa_512, bench_ml_dsa_44_fips204, bench_ml_dsa_44_rustcrypto,
        bench_slh_dsa_128f, bench_slh_dsa_128s,
    };
    use crate::payloads::{
        tx_swap_1200b, tx_transfer_200b, SOLANA_BLOCKHASH_WINDOW_S, SOLANA_SLOT_MS,
    };

    #[test]
    fn payloads_match_canonical_sizes() {
        let p200 = tx_transfer_200b();
        let p1200 = tx_swap_1200b();
        assert_eq!(p200.len(), 200);
        assert_eq!(p1200.len(), 1_200);
        assert_eq!(p200[0], 0x82);
        assert_eq!(p1200[0], 0x82);
        assert!((SOLANA_SLOT_MS - 200.0).abs() < f64::EPSILON);
        assert!((SOLANA_BLOCKHASH_WINDOW_S - 30.0).abs() < f64::EPSILON);
    }

    #[test]
    fn ledger_apdu_chunks_match_primary_spec() {
        let rows = compute_apdu_model(1_200);
        let find = |s: &str| rows.iter().find(|r| r.scheme == s).expect("scheme present");
        assert_eq!(find("ed25519").outbound_sig_apdu_chunks, 1);
        assert_eq!(find("fn-dsa-512").outbound_sig_apdu_chunks, 3);
        assert_eq!(find("ml-dsa-44").outbound_sig_apdu_chunks, 10);
        assert_eq!(find("slh-dsa-shake-128s").outbound_sig_apdu_chunks, 31);
        assert_eq!(find("slh-dsa-shake-128f").outbound_sig_apdu_chunks, 68);
        assert_eq!(find("ed25519").inbound_apdu_chunks, 5);
        assert!(!find("slh-dsa-shake-128f").fits_txv2_12288b);
        assert!(find("slh-dsa-shake-128s").expires_30s_blockhash_on_mcu);
    }

    #[test]
    fn hardware_sram_verdicts_match_pqm4_and_ledger_sdk() {
        let devices = ledger_devices();
        assert_eq!(devices.len(), 5);
        assert_eq!(devices[0].app_sram_bytes, 28 * 1024);
        assert_eq!(devices[1].app_sram_bytes, 34 * 1024);
        assert_eq!(devices[4].app_sram_bytes, 40 * 1024);

        let pqm4 = pqm4_receipts();
        let ml_stack = pqm4
            .iter()
            .find(|r| r.scheme == "ml-dsa-44" && r.implementation == "m4fstack")
            .unwrap();
        assert!(ml_stack.fits_ledger_nano_x_28kb);
        assert_eq!(ml_stack.stack_sign_bytes, 5_020);

        let fn_m4f = pqm4
            .iter()
            .find(|r| r.scheme == "fndsa_provisional-512" && r.implementation == "m4f")
            .unwrap();
        assert!(!fn_m4f.fits_ledger_nano_x_28kb);
        assert!(!fn_m4f.fits_ledger_stax_34kb);
        assert!(!fn_m4f.fits_ledger_nanosp_40kb);

        let trezor = trezor_model_t_receipts();
        assert_eq!(trezor.len(), 8);
    }

    #[test]
    fn all_five_algorithms_round_trip_sign_and_verify() {
        let msg = tx_transfer_200b();
        let r_ed = bench_ed25519("tx_transfer_200b", &msg, 3);
        assert_eq!(r_ed.sig_bytes, 64);

        let r_ml = bench_ml_dsa_44_fips204("tx_transfer_200b", &msg, 3);
        assert_eq!(r_ml.sig_bytes, 2_420);

        let r_ml_rc = bench_ml_dsa_44_rustcrypto("tx_transfer_200b", &msg, 3);
        assert_eq!(r_ml_rc.sig_bytes, 2_420);

        let r_fn = bench_fn_dsa_512("tx_transfer_200b", &msg, 2, 3);
        assert_eq!(r_fn.sig_bytes, 666);

        let r_sf = bench_slh_dsa_128f("tx_transfer_200b", &msg, 2);
        assert_eq!(r_sf.sig_bytes, 17_088);

        let r_ss = bench_slh_dsa_128s("tx_transfer_200b", &msg, 1);
        assert_eq!(r_ss.sig_bytes, 7_856);
    }
}
