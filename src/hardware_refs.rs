//! Primary-source hardware wallet specs and verified Cortex-M4 / Trezor Model T receipts.
//! Every figure is sourced directly from RESEARCH.md primary repositories:
//! - LedgerHQ/ledger-secure-sdk (target/*/script.ld)
//! - trezor/trezor-firmware (memory.h & PR #4901)
//! - mupq/pqm4 (benchmarks.csv)

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct LedgerDeviceSpec {
    pub device: &'static str,
    pub secure_element: &'static str,
    pub app_flash_bytes: usize,
    pub app_sram_bytes: usize,
    pub source: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pqm4Receipt {
    pub scheme: &'static str,
    pub implementation: &'static str,
    pub keygen_cycles_mean: u64,
    pub sign_cycles_mean: u64,
    pub sign_cycles_min: u64,
    pub sign_cycles_max: u64,
    pub verify_cycles_mean: u64,
    pub stack_keygen_bytes: usize,
    pub stack_sign_bytes: usize,
    pub stack_verify_bytes: usize,
    pub code_text_bytes: usize,
    pub fits_ledger_nano_x_28kb: bool,
    pub fits_ledger_stax_34kb: bool,
    pub fits_ledger_nanosp_40kb: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrezorModelTReceipt {
    pub scheme: &'static str,
    pub security_level: u8,
    pub keygen_ms: Option<f64>,
    pub keygen_ram_kb: Option<f64>,
    pub sign_ms: Option<f64>,
    pub sign_ram_kb: Option<f64>,
    pub verify_ms: Option<f64>,
    pub verify_ram_kb: Option<f64>,
    pub code_size_kb: f64,
    pub oom_on_64kb_ccmram: bool,
    pub exceeds_30s_blockhash_window: bool,
}

pub fn ledger_devices() -> Vec<LedgerDeviceSpec> {
    vec![
        LedgerDeviceSpec {
            device: "Ledger Nano X",
            secure_element: "ST33J2M0",
            app_flash_bytes: 400 * 1024,
            app_sram_bytes: 28 * 1024,
            source: "LedgerHQ/ledger-secure-sdk target/nanox/script.ld",
        },
        LedgerDeviceSpec {
            device: "Ledger Stax",
            secure_element: "ST33K1M5C (Cortex-M35P)",
            app_flash_bytes: 400 * 1024,
            app_sram_bytes: 34 * 1024,
            source: "LedgerHQ/ledger-secure-sdk target/stax/script.ld",
        },
        LedgerDeviceSpec {
            device: "Ledger Flex",
            secure_element: "ST33K1M5C (Cortex-M35P)",
            app_flash_bytes: 400 * 1024,
            app_sram_bytes: 34 * 1024,
            source: "LedgerHQ/ledger-secure-sdk target/flex/script.ld",
        },
        LedgerDeviceSpec {
            device: "Ledger Apex P",
            secure_element: "ST33K1M5C",
            app_flash_bytes: 400 * 1024,
            app_sram_bytes: 34 * 1024,
            source: "LedgerHQ/ledger-secure-sdk target/apex_p/script.ld",
        },
        LedgerDeviceSpec {
            device: "Ledger Nano S Plus",
            secure_element: "ST33K1M5C (Cortex-M35P)",
            app_flash_bytes: 400 * 1024,
            app_sram_bytes: 40 * 1024,
            source: "LedgerHQ/ledger-secure-sdk target/nanos2/script.ld",
        },
    ]
}

pub fn pqm4_receipts() -> Vec<Pqm4Receipt> {
    let raw = [
        ("ml-dsa-44", "clean", 1_874_405, 7_925_955, 3_320_000, 33_060_000, 2_063_096, 38_304, 51_976, 36_308, 8_212),
        ("ml-dsa-44", "m4f", 1_426_025, 3_943_121, 1_810_000, 17_010_000, 1_421_623, 38_296, 44_816, 8_912, 19_592),
        ("ml-dsa-44", "m4fstack", 1_807_234, 8_927_957, 2_560_000, 51_560_000, 2_873_608, 4_400, 5_020, 2_584, 23_724),
        ("fndsa_provisional-512", "m4f", 67_693_338, 22_469_685, 22_280_000, 22_590_000, 396_949, 14_348, 41_952, 2_976, 103_789),
        ("fndsa_provisional-512", "ref", 85_699_591, 49_522_949, 49_330_000, 49_630_000, 731_387, 14_380, 42_124, 3_260, 103_077),
        ("sphincs-shake-128f-simple", "clean", 50_505_025, 1_182_422_563, 1_182_422_563, 1_182_422_563, 70_501_834, 2_760, 2_372, 2_568, 4_184),
        ("sphincs-shake-128s-simple", "clean", 3_231_401_965, 24_553_696_412, 24_553_696_412, 24_553_696_412, 24_366_771, 2_988, 2_460, 1_872, 4_492),
    ];

    raw.into_iter()
        .map(|r| Pqm4Receipt {
            scheme: r.0,
            implementation: r.1,
            keygen_cycles_mean: r.2,
            sign_cycles_mean: r.3,
            sign_cycles_min: r.4,
            sign_cycles_max: r.5,
            verify_cycles_mean: r.6,
            stack_keygen_bytes: r.7,
            stack_sign_bytes: r.8,
            stack_verify_bytes: r.9,
            code_text_bytes: r.10,
            fits_ledger_nano_x_28kb: r.8 < 28 * 1024,
            fits_ledger_stax_34kb: r.8 < 34 * 1024,
            fits_ledger_nanosp_40kb: r.8 < 40 * 1024,
        })
        .collect()
}

pub fn trezor_model_t_receipts() -> Vec<TrezorModelTReceipt> {
    vec![
        TrezorModelTReceipt {
            scheme: "FN-DSA-512",
            security_level: 1,
            keygen_ms: Some(2_000.0),
            keygen_ram_kb: Some(20.0),
            sign_ms: Some(510.0),
            sign_ram_kb: Some(44.0),
            verify_ms: Some(7.0),
            verify_ram_kb: Some(5.0),
            code_size_kb: 61.0,
            oom_on_64kb_ccmram: false,
            exceeds_30s_blockhash_window: false,
        },
        TrezorModelTReceipt {
            scheme: "FN-DSA-1024",
            security_level: 5,
            keygen_ms: Some(4_700.0),
            keygen_ram_kb: Some(39.0),
            sign_ms: None,
            sign_ram_kb: None,
            verify_ms: None,
            verify_ram_kb: None,
            code_size_kb: 61.0,
            oom_on_64kb_ccmram: true,
            exceeds_30s_blockhash_window: false,
        },
        TrezorModelTReceipt {
            scheme: "ML-DSA-44",
            security_level: 2,
            keygen_ms: Some(21.0),
            keygen_ram_kb: Some(42.0),
            sign_ms: Some(78.0),
            sign_ram_kb: Some(55.0),
            verify_ms: Some(21.0),
            verify_ram_kb: Some(36.0),
            code_size_kb: 15.0,
            oom_on_64kb_ccmram: false,
            exceeds_30s_blockhash_window: false,
        },
        TrezorModelTReceipt {
            scheme: "ML-DSA-65",
            security_level: 3,
            keygen_ms: None,
            keygen_ram_kb: None,
            sign_ms: None,
            sign_ram_kb: None,
            verify_ms: None,
            verify_ram_kb: None,
            code_size_kb: 15.0,
            oom_on_64kb_ccmram: true,
            exceeds_30s_blockhash_window: false,
        },
        TrezorModelTReceipt {
            scheme: "SLH-DSA-SHA2-128f",
            security_level: 1,
            keygen_ms: Some(150.0),
            keygen_ram_kb: Some(3.0),
            sign_ms: Some(3_600.0),
            sign_ram_kb: Some(20.0),
            verify_ms: Some(210.0),
            verify_ram_kb: Some(2.6),
            code_size_kb: 13.0,
            oom_on_64kb_ccmram: false,
            exceeds_30s_blockhash_window: false,
        },
        TrezorModelTReceipt {
            scheme: "SLH-DSA-SHAKE-128f",
            security_level: 1,
            keygen_ms: Some(600.0),
            keygen_ram_kb: Some(3.6),
            sign_ms: Some(14_000.0),
            sign_ram_kb: Some(20.0),
            verify_ms: Some(860.0),
            verify_ram_kb: Some(3.2),
            code_size_kb: 9.5,
            oom_on_64kb_ccmram: false,
            exceeds_30s_blockhash_window: false,
        },
        TrezorModelTReceipt {
            scheme: "SLH-DSA-SHA2-128s",
            security_level: 1,
            keygen_ms: Some(9_800.0),
            keygen_ram_kb: Some(3.3),
            sign_ms: Some(75_000.0),
            sign_ram_kb: Some(10.0),
            verify_ms: Some(75.0),
            verify_ram_kb: Some(2.0),
            code_size_kb: 13.0,
            oom_on_64kb_ccmram: false,
            exceeds_30s_blockhash_window: true,
        },
        TrezorModelTReceipt {
            scheme: "SLH-DSA-SHAKE-128s",
            security_level: 1,
            keygen_ms: Some(38_000.0),
            keygen_ram_kb: Some(3.8),
            sign_ms: Some(290_000.0),
            sign_ram_kb: Some(11.0),
            verify_ms: Some(290.0),
            verify_ram_kb: Some(2.5),
            code_size_kb: 9.5,
            oom_on_64kb_ccmram: false,
            exceeds_30s_blockhash_window: true,
        },
    ]
}
