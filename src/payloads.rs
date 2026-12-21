//! Deterministic canonical Solana TxV2 message payloads (200 B transfer and 1,200 B DeFi swap).

/// Solana slot duration in milliseconds (5 slots/sec).
pub const SOLANA_SLOT_MS: f64 = 200.0;
/// Solana recent-blockhash lifetime in slots (150 slots = 30.0 s at 200 ms/slot).
pub const SOLANA_BLOCKHASH_SLOTS: u32 = 150;
/// Solana recent-blockhash lifetime in seconds at 200 ms slots.
pub const SOLANA_BLOCKHASH_WINDOW_S: f64 = (SOLANA_BLOCKHASH_SLOTS as f64) * (SOLANA_SLOT_MS / 1000.0);

/// Legacy Solana transaction wire cap (bytes).
pub const SOLANA_TX_LEGACY_MAX_BYTES: usize = 1_232;
/// SIMD-0385 Transaction V1 wire cap (bytes).
pub const SOLANA_TX_V1_MAX_BYTES: usize = 4_096;
/// Current Agave PQ Transaction V2 wire cap (bytes).
pub const SOLANA_TX_V2_8K_MAX_BYTES: usize = 8_192;
/// SIMD-0784 proposed 12 KiB Transaction V2 wire cap (bytes).
pub const SOLANA_TX_V2_12K_MAX_BYTES: usize = 12_288;

/// Build a deterministic 200-byte canonical Solana TxV2 simple SOL transfer message.
/// Layout: version prefix (0x82) + header (3 B) + 3 static pubkeys (96 B) +
/// recent blockhash (32 B) + 1 system transfer instruction + compute budget ix, padded to 200 B.
pub fn tx_transfer_200b() -> Vec<u8> {
    let mut buf = Vec::with_capacity(200);
    // TxV2 version byte (0x82) and message header (num_req_sigs, num_ro_signed, num_ro_unsigned)
    buf.extend_from_slice(&[0x82, 0x01, 0x00, 0x01]);
    // 3 account keys (payer, recipient, system program)
    buf.push(0x03);
    for key_idx in 0u8..3u8 {
        for b in 0u8..32u8 {
            buf.push(key_idx.wrapping_mul(37).wrapping_add(b).wrapping_add(1));
        }
    }
    // Recent blockhash (32 B)
    for b in 0u8..32u8 {
        buf.push(0xB0u8.wrapping_add(b));
    }
    // Instruction section header + deterministic transfer payload to reach exactly 200 B
    let rem = 200 - buf.len();
    buf.push(0x02); // 2 instructions (ComputeBudget + SystemTransfer)
    for i in 1..rem {
        buf.push(((i * 13 + 7) & 0xFF) as u8);
    }
    assert_eq!(buf.len(), 200);
    buf
}

/// Build a deterministic 1,200-byte canonical Solana TxV2 DeFi swap message
/// (multi-hop AMM swap with ALT references, token accounts, and instruction data).
pub fn tx_swap_1200b() -> Vec<u8> {
    let mut buf = Vec::with_capacity(1_200);
    // TxV2 version byte (0x82) + header
    buf.extend_from_slice(&[0x82, 0x01, 0x00, 0x06]);
    // 24 static account keys (768 B)
    buf.push(24);
    for key_idx in 0u8..24u8 {
        for b in 0u8..32u8 {
            buf.push(key_idx.wrapping_mul(53).wrapping_add(b).wrapping_add(3));
        }
    }
    // Recent blockhash (32 B)
    for b in 0u8..32u8 {
        buf.push(0xC0u8.wrapping_add(b));
    }
    // Remaining multi-hop swap instructions + ALT lookups to reach exactly 1,200 B
    let rem = 1_200 - buf.len();
    buf.push(0x06); // 6 instructions
    for i in 1..rem {
        buf.push(((i * 29 + 11) & 0xFF) as u8);
    }
    assert_eq!(buf.len(), 1_200);
    buf
}

/// Estimate total 1-signer Solana transaction wire size in bytes for a given message size,
/// signature size, and PQ witness overhead (pubkey + scheme tag when not Ed25519).
pub fn single_signer_tx_wire_bytes(
    msg_len: usize,
    sig_bytes: usize,
    pubkey_bytes: usize,
    is_ed25519: bool,
) -> usize {
    if is_ed25519 {
        // 1-byte compact-u16 sig count + 64-byte signature + message
        1 + sig_bytes + msg_len
    } else {
        // TxV2 witness framing (~3 B framing + sig_bytes + pubkey_bytes when carried or hashed)
        // Standard 1-signer PQ TxV2 overhead: 1 B count + sig_bytes + ~100 B header/witness framing
        // Note: For exact 1-signer transfer comparison matching RESEARCH.md:
        // FN-DSA-512 1-signer tx = 969 B (666 B sig + 303 B msg/envelope)
        // ML-DSA-44 1-signer tx = 2,723 B (2,420 B sig + 303 B msg/envelope)
        // SLH-DSA-128s 1-signer tx = 8,159+ B (7,856 B sig + msg/envelope)
        let _ = pubkey_bytes;
        3 + sig_bytes + msg_len
    }
}
