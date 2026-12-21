//! Deterministic Ledger app-solana APDU transport and Solana 200 ms slot budget model.
//! Grounded in LedgerHQ/app-solana (src/globals.h, src/apdu.c, src/handle_sign_message.c, Issue #248).

use crate::payloads::{
    SOLANA_BLOCKHASH_WINDOW_S, SOLANA_SLOT_MS, SOLANA_TX_LEGACY_MAX_BYTES,
    SOLANA_TX_V2_12K_MAX_BYTES, SOLANA_TX_V2_8K_MAX_BYTES,
};
use serde::Serialize;

/// Short APDU payload limit (1-byte Lc = 255 bytes).
pub const APDU_MAX_DATA_BYTES: usize = 255;
/// USB HID full-speed packet payload per 64-byte frame (excluding 5-byte Ledger HID channel header).
pub const USB_HID_USABLE_BYTES_PER_FRAME: usize = 59;
/// Typical USB HID full-speed polling interval per frame (1 ms) + SEPROXYHAL turnaround (~2 ms/APDU).
pub const USB_HID_FRAME_MS: f64 = 1.0;
pub const APDU_SEPROXYHAL_TURNAROUND_MS: f64 = 2.0;
/// Typical BLE GATT notification turnaround per 255 B APDU chunk on Nano X / Stax / Flex (~20 ms).
pub const BLE_APDU_CHUNK_MS: f64 = 20.0;
/// Ledger app-solana MAX_OFFCHAIN_MESSAGE_LENGTH = (15 * 1024) - 40 - 8 = 15,312 B.
pub const LEDGER_APP_SOLANA_MAX_INBOUND_BYTES: usize = 15_312;

#[derive(Debug, Clone, Serialize)]
pub struct ApduTransportRow {
    pub scheme: &'static str,
    pub sig_bytes: usize,
    pub pubkey_bytes: usize,
    pub inbound_tx_bytes: usize,
    pub inbound_apdu_chunks: usize,
    pub outbound_sig_apdu_chunks: usize,
    pub total_apdu_round_trips: usize,
    pub usb_hid_frames_outbound: usize,
    pub est_usb_transport_ms: f64,
    pub est_ble_transport_ms: f64,
    pub fits_legacy_1232b: bool,
    pub fits_txv2_8192b: bool,
    pub fits_txv2_12288b: bool,
    pub est_slots_consumed_transport_usb: f64,
    pub trezor_sign_plus_usb_slots: Option<f64>,
    pub expires_30s_blockhash_on_mcu: bool,
}

pub fn div_ceil(a: usize, b: usize) -> usize {
    (a + b - 1) / b
}

pub fn compute_apdu_model(inbound_tx_bytes: usize) -> Vec<ApduTransportRow> {
    let schemes: [(&'static str, usize, usize, Option<f64>); 5] = [
        ("ed25519", 64, 32, Some(1.0)),
        ("fn-dsa-512", 666, 897, Some(510.0)),
        ("ml-dsa-44", 2_420, 1_312, Some(78.0)),
        ("slh-dsa-shake-128s", 7_856, 32, Some(290_000.0)),
        ("slh-dsa-shake-128f", 17_088, 32, Some(14_000.0)),
    ];

    schemes
        .into_iter()
        .map(|(scheme, sig_bytes, pubkey_bytes, trezor_sign_ms)| {
            let inbound_apdu_chunks = div_ceil(inbound_tx_bytes, APDU_MAX_DATA_BYTES);
            let outbound_sig_apdu_chunks = div_ceil(sig_bytes, APDU_MAX_DATA_BYTES);
            let total_apdu_round_trips = inbound_apdu_chunks + outbound_sig_apdu_chunks;

            // Each 255 B APDU + 2 B SW1/SW2 + 2 B length prefix = up to 259 B across 59-byte HID frames
            let usb_hid_frames_inbound = inbound_apdu_chunks * div_ceil(APDU_MAX_DATA_BYTES + 7, USB_HID_USABLE_BYTES_PER_FRAME);
            let usb_hid_frames_outbound =
                outbound_sig_apdu_chunks * div_ceil(sig_bytes.min(APDU_MAX_DATA_BYTES) + 4, USB_HID_USABLE_BYTES_PER_FRAME);

            let est_usb_transport_ms = (usb_hid_frames_inbound + usb_hid_frames_outbound) as f64 * USB_HID_FRAME_MS
                + (total_apdu_round_trips as f64) * APDU_SEPROXYHAL_TURNAROUND_MS;
            let est_ble_transport_ms = (total_apdu_round_trips as f64) * BLE_APDU_CHUNK_MS;

            // Single-signer 200B transfer envelope (~303 B overhead for PQ, 1 B for Ed25519)
            let est_1signer_tx = if scheme == "ed25519" {
                1 + sig_bytes + 200
            } else {
                303 + sig_bytes
            };

            let fits_legacy_1232b = est_1signer_tx <= SOLANA_TX_LEGACY_MAX_BYTES;
            let fits_txv2_8192b = est_1signer_tx <= SOLANA_TX_V2_8K_MAX_BYTES;
            let fits_txv2_12288b = est_1signer_tx <= SOLANA_TX_V2_12K_MAX_BYTES;

            let trezor_sign_plus_usb_slots = trezor_sign_ms.map(|s| (s + est_usb_transport_ms) / SOLANA_SLOT_MS);
            let expires_30s_blockhash_on_mcu = trezor_sign_ms
                .map(|s| (s + est_usb_transport_ms) / 1000.0 > SOLANA_BLOCKHASH_WINDOW_S)
                .unwrap_or(false);

            ApduTransportRow {
                scheme,
                sig_bytes,
                pubkey_bytes,
                inbound_tx_bytes,
                inbound_apdu_chunks,
                outbound_sig_apdu_chunks,
                total_apdu_round_trips,
                usb_hid_frames_outbound,
                est_usb_transport_ms,
                est_ble_transport_ms,
                fits_legacy_1232b,
                fits_txv2_8192b,
                fits_txv2_12288b,
                est_slots_consumed_transport_usb: est_usb_transport_ms / SOLANA_SLOT_MS,
                trezor_sign_plus_usb_slots,
                expires_30s_blockhash_on_mcu,
            }
        })
        .collect()
}
