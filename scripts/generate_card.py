#!/usr/bin/env python3
"""Generate 1600x900 dark-theme Solana PQ Wallet-Signing benchmark card PNG from results.json."""
import json
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path("/workspace/solana-pq-wallet-bench")
DATA = json.loads((ROOT / "results.json").read_text(encoding="utf-8"))

W, H = 1600, 900
BG = (11, 15, 23)
PANEL = (18, 24, 38)
PANEL_BORDER = (38, 49, 71)
BOX_BG = (14, 19, 31)
TEXT = (241, 245, 249)
MUTED = (148, 163, 184)
GRID = (36, 46, 66)

GREEN = (34, 197, 94)
CYAN = (56, 189, 248)
PURPLE = (168, 85, 247)
AMBER = (245, 158, 11)
ORANGE = (249, 115, 22)
RED = (239, 68, 68)

FONT_SANS_BOLD = "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"
FONT_SANS = "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"
FONT_MONO_BOLD = "/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf"
FONT_MONO = "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf"


def fnt(path, size):
    return ImageFont.truetype(path, size)


def draw_dashed_vline(draw, x, y0, y1, color, dash=6, gap=5, width=2):
    y = y0
    while y < y1:
        draw.line([(x, y), (x, min(y + dash, y1))], fill=color, width=width)
        y += dash + gap


def draw_text_with_bg(draw, xy, text, font, fill, bg=PANEL, pad_x=4, pad_y=2):
    bbox = draw.textbbox(xy, text, font=font)
    draw.rectangle([bbox[0] - pad_x, bbox[1] - pad_y, bbox[2] + pad_x, bbox[3] + pad_y], fill=bg)
    draw.text(xy, text, font=font, fill=fill)


def main():
    img = Image.new("RGB", (W, H), BG)
    draw = ImageDraw.Draw(img)

    # Header
    draw.text((40, 26), "SOLANA POST-QUANTUM WALLET SIGNING & HARDWARE RAM", font=fnt(FONT_SANS_BOLD, 30), fill=TEXT)
    draw.text(
        (40, 66),
        "Empirical x86_64 Native Rust, Browser WASM (wasm-opt -Oz), Pure JS (@noble/post-quantum 0.8.0) & Cortex-M4 / Ledger SE (200 ms slots)",
        font=fnt(FONT_SANS, 15),
        fill=MUTED,
    )
    draw.rounded_rectangle([1355, 28, 1560, 66], radius=8, fill=(22, 34, 54), outline=CYAN, width=1)
    draw.text((1378, 39), "EMPIRICAL RECEIPTS", font=fnt(FONT_MONO_BOLD, 14), fill=CYAN)
    draw.line([(40, 102), (1560, 102)], fill=PANEL_BORDER, width=1)

    # =========================================================
    # LEFT PANEL: Hardware Wallet SRAM Budget vs Signing Stack
    # =========================================================
    lx0, ly0, lx1, ly1 = 40, 118, 785, 792
    draw.rounded_rectangle([lx0, ly0, lx1, ly1], radius=12, fill=PANEL, outline=PANEL_BORDER, width=1)

    draw.text((lx0 + 22, ly0 + 18), "1. HARDWARE WALLET SIGNING STACK vs LEDGER SE SRAM", font=fnt(FONT_SANS_BOLD, 18), fill=TEXT)
    draw.text(
        (lx0 + 22, ly0 + 44),
        "mupq/pqm4 Cortex-M4 stack (KiB) vs LedgerHQ/ledger-secure-sdk script.ld app SRAM caps",
        font=fnt(FONT_SANS, 13),
        fill=MUTED,
    )

    cx0, cy0, cx1, cy1 = lx0 + 22, ly0 + 104, lx1 - 24, ly0 + 520
    max_kib = 60.0

    def kib_to_x(kib):
        return int(cx0 + (kib / max_kib) * (cx1 - cx0))

    # Gridlines 0..60 KiB
    for kib in [0, 10, 20, 30, 40, 50, 60]:
        gx = kib_to_x(kib)
        draw.line([(gx, cy0), (gx, cy1)], fill=GRID, width=1)
        draw.text((gx - 12, cy1 + 6), f"{kib}K", font=fnt(FONT_MONO, 12), fill=MUTED)

    # Ledger SRAM vertical threshold lines (drawn BEFORE bars and labels)
    thresholds = [
        (28.0, "Nano X 28K", RED, -30),
        (34.0, "Stax/Flex 34K", ORANGE, -14),
        (40.0, "Nano S+ 40K", AMBER, -30),
    ]
    for kib, label, col, y_off in thresholds:
        tx = kib_to_x(kib)
        draw_dashed_vline(draw, tx, cy0 - 6, cy1, col, dash=6, gap=4, width=2)
        draw.text((tx - 38, cy0 + y_off), label, font=fnt(FONT_MONO_BOLD, 11), fill=col)

    pqm4 = {(r["scheme"], r["implementation"]): r for r in DATA["hardware_refs"]["pqm4_cortex_m4"]}
    left_rows = [
        (
            "ML-DSA-44 (m4fstack)",
            pqm4[("ml-dsa-44", "m4fstack")]["stack_sign_bytes"] / 1024.0,
            GREEN,
            "4.9 KiB (5,020 B) | FITS ALL LEDGERS | 78 ms Trezor T",
        ),
        (
            "SLH-DSA-128s (clean)",
            pqm4[("sphincs-shake-128s-simple", "clean")]["stack_sign_bytes"] / 1024.0,
            AMBER,
            "2.4 KiB | FAILS UX: 290 s sign (>30 s blockhash)",
        ),
        (
            "SLH-DSA-128f (clean)",
            pqm4[("sphincs-shake-128f-simple", "clean")]["stack_sign_bytes"] / 1024.0,
            AMBER,
            "2.3 KiB | FAILS WIRE: 17,088 B sig > 12 KiB TxV2",
        ),
        (
            "FN-DSA-512 (m4f)",
            pqm4[("fndsa_provisional-512", "m4f")]["stack_sign_bytes"] / 1024.0,
            RED,
            "41.0 KiB | OOM ALL LEDGERS | 510 ms Trezor T",
        ),
        (
            "ML-DSA-44 (m4f naive)",
            pqm4[("ml-dsa-44", "m4f")]["stack_sign_bytes"] / 1024.0,
            RED,
            "43.8 KiB | OOM ALL LEDGERS (needs m4fstack)",
        ),
        (
            "ML-DSA-44 (clean ref)",
            pqm4[("ml-dsa-44", "clean")]["stack_sign_bytes"] / 1024.0,
            RED,
            "50.8 KiB | OOM ALL LEDGERS",
        ),
    ]

    row_h = (cy1 - cy0 - 12) // len(left_rows)
    for idx, (name, kib_val, col, note) in enumerate(left_rows):
        ry = cy0 + 8 + idx * row_h
        draw_text_with_bg(draw, (cx0 + 2, ry), name, fnt(FONT_SANS_BOLD, 14), TEXT)
        bx1 = max(cx0 + 8, kib_to_x(kib_val))
        bar_y0 = ry + 20
        bar_y1 = ry + 42
        draw.rounded_rectangle([cx0, bar_y0, bx1, bar_y1], radius=4, fill=col)

        if kib_val < 20.0:
            draw_text_with_bg(draw, (bx1 + 10, bar_y0 + 3), note, fnt(FONT_MONO_BOLD, 12), TEXT)
        else:
            draw.text((cx0 + 10, bar_y0 + 3), note, font=fnt(FONT_MONO_BOLD, 12), fill=(255, 255, 255))

    mcu = {r["scheme"]: r for r in DATA["cortex_m4_rust_no_std_elf"]}
    apdu = {r["scheme"]: r for r in DATA["apdu_transport_1200b"]}
    bx0, by0, bx1, by1 = lx0 + 22, ly0 + 556, lx1 - 22, ly1 - 18
    draw.rounded_rectangle([bx0, by0, bx1, by1], radius=8, fill=BOX_BG, outline=PANEL_BORDER, width=1)
    draw.text((bx0 + 14, by0 + 10), "MEASURED CORTEX-M4 RUST FLASH (arm-none-eabi-size) & LEDGER 255 B APDUs", font=fnt(FONT_MONO_BOLD, 12), fill=CYAN)
    line1 = (
        f"M4 Flash: ML-DSA-44 {mcu['ml-dsa-44']['flash_bytes']/1024:.1f} KiB | "
        f"Ed25519 {mcu['ed25519']['flash_bytes']/1024:.1f} KiB | "
        f"FN-DSA-512 {mcu['fn-dsa-512']['flash_bytes']/1024:.1f} KiB | "
        f"SLH-128s {mcu['slh-dsa-128s']['flash_bytes']/1024:.1f} KiB"
    )
    line2 = (
        f"Outbound 255 B APDUs: Ed25519 {apdu['ed25519']['outbound_sig_apdu_chunks']} | "
        f"FN-DSA-512 {apdu['fn-dsa-512']['outbound_sig_apdu_chunks']} | "
        f"ML-DSA-44 {apdu['ml-dsa-44']['outbound_sig_apdu_chunks']} | "
        f"SLH-128s {apdu['slh-dsa-shake-128s']['outbound_sig_apdu_chunks']} | "
        f"SLH-128f {apdu['slh-dsa-shake-128f']['outbound_sig_apdu_chunks']}"
    )
    line3 = (
        f"1,200 B Swap USB APDU Transport: ML-DSA-44 {apdu['ml-dsa-44']['est_usb_transport_ms']:.0f} ms "
        f"({apdu['ml-dsa-44']['est_ble_transport_ms']:.0f} ms BLE) | Ledger Flash cap: 400 KiB"
    )
    draw.text((bx0 + 14, by0 + 34), line1, font=fnt(FONT_MONO, 12), fill=TEXT)
    draw.text((bx0 + 14, by0 + 56), line2, font=fnt(FONT_MONO, 12), fill=TEXT)
    draw.text((bx0 + 14, by0 + 78), line3, font=fnt(FONT_MONO, 12), fill=MUTED)

    # =========================================================
    # RIGHT PANEL: Browser WASM vs Pure JS Latency & Bundle Size
    # =========================================================
    rx0, ry0, rx1, ry1 = 815, 118, 1560, 792
    draw.rounded_rectangle([rx0, ry0, rx1, ry1], radius=12, fill=PANEL, outline=PANEL_BORDER, width=1)

    draw.text((rx0 + 22, ry0 + 18), "2. BROWSER WASM vs PURE JS (1,200 B SWAP)", font=fnt(FONT_SANS_BOLD, 18), fill=TEXT)
    draw.text(
        (rx0 + 22, ry0 + 44),
        "Node 24 V8 p50 sign latency (ms, log scale) + gzipped bundle weight",
        font=fnt(FONT_SANS, 13),
        fill=MUTED,
    )

    # Legend cleanly on top-right with plenty of clearance
    draw.rounded_rectangle([rx1 - 266, ry0 + 19, rx1 - 252, ry0 + 33], radius=3, fill=CYAN)
    draw.text((rx1 - 246, ry0 + 18), "WASM (-Oz)", font=fnt(FONT_MONO_BOLD, 12), fill=TEXT)
    draw.rounded_rectangle([rx1 - 150, ry0 + 19, rx1 - 136, ry0 + 33], radius=3, fill=PURPLE)
    draw.text((rx1 - 130, ry0 + 18), "Pure JS", font=fnt(FONT_MONO_BOLD, 12), fill=TEXT)

    rcx0, rcy0, rcx1, rcy1 = rx0 + 22, ry0 + 104, rx1 - 24, ry0 + 520
    log_min = math.log10(0.05)
    log_max = math.log10(10000.0)

    def ms_to_x(ms):
        v = max(0.05, min(10000.0, ms))
        frac = (math.log10(v) - log_min) / (log_max - log_min)
        return int(rcx0 + frac * (rcx1 - rcx0))

    for tick, lbl in [(0.1, "0.1ms"), (1.0, "1ms"), (10.0, "10ms"), (100.0, "100ms"), (1000.0, "1s"), (10000.0, "10s")]:
        gx = ms_to_x(tick)
        draw.line([(gx, rcy0), (gx, rcy1)], fill=GRID, width=1)
        draw.text((gx - 16, rcy1 + 6), lbl, font=fnt(FONT_MONO, 12), fill=MUTED)

    # 200 ms Solana slot vertical line (drawn BEFORE bars)
    slot_x = ms_to_x(200.0)
    draw_dashed_vline(draw, slot_x, rcy0 - 6, rcy1, AMBER, dash=6, gap=4, width=2)
    draw.text((slot_x - 66, rcy0 - 24), "1 Solana Slot (200 ms)", font=fnt(FONT_MONO_BOLD, 11), fill=AMBER)

    wasm_1200 = {r["scheme"]: r for r in DATA["wasm32_v8"] if r["payload_name"] == "tx_swap_1200b"}
    js_1200 = {r["scheme"]: r for r in DATA["pure_js_v8"] if r["payload_name"] == "tx_swap_1200b"}
    nat_1200 = {r["scheme"]: r for r in DATA["native_rust_x86_64"] if r["payload_name"] == "tx_swap_1200b"}

    schemes_order = [
        ("ed25519", "Ed25519 (baseline)"),
        ("ml-dsa-44", "ML-DSA-44 (FIPS 204)"),
        ("fn-dsa-512", "FN-DSA-512 (Falcon)"),
        ("slh-dsa-shake-128f", "SLH-DSA-SHAKE-128f"),
        ("slh-dsa-shake-128s", "SLH-DSA-SHAKE-128s"),
    ]

    grp_h = (rcy1 - rcy0 - 10) // len(schemes_order)
    for idx, (key, title) in enumerate(schemes_order):
        gy = rcy0 + 6 + idx * grp_h
        w_row = wasm_1200[key]
        j_row = js_1200[key]
        w_ms = w_row["sign"]["p50_ms"]
        j_ms = j_row["sign"]["p50_ms"]
        w_gz = w_row["gzip_bytes"] / 1024.0
        j_gz = j_row["bundle_gzip_bytes"] / 1024.0

        draw_text_with_bg(draw, (rcx0 + 2, gy), title, fnt(FONT_SANS_BOLD, 14), TEXT)

        # WASM bar
        wy0, wy1 = gy + 21, gy + 41
        wx1 = max(rcx0 + 10, ms_to_x(w_ms))
        draw.rounded_rectangle([rcx0, wy0, wx1, wy1], radius=4, fill=CYAN)
        w_txt = f"WASM {w_ms:.2f} ms | {w_gz:.1f} KiB gz" if w_ms < 100 else f"WASM {w_ms:,.0f} ms | {w_gz:.1f} KiB gz"
        if wx1 - rcx0 < 270:
            draw_text_with_bg(draw, (wx1 + 8, wy0 + 3), w_txt, fnt(FONT_MONO_BOLD, 12), TEXT)
        else:
            draw.text((rcx0 + 10, wy0 + 3), w_txt, font=fnt(FONT_MONO_BOLD, 12), fill=(11, 15, 23))

        # Pure JS bar
        jy0, jy1 = gy + 45, gy + 65
        jx1 = max(rcx0 + 10, ms_to_x(j_ms))
        draw.rounded_rectangle([rcx0, jy0, jx1, jy1], radius=4, fill=PURPLE)
        j_txt = f"JS   {j_ms:.2f} ms | {j_gz:.1f} KiB gz" if j_ms < 100 else f"JS   {j_ms:,.0f} ms | {j_gz:.1f} KiB gz"
        if jx1 - rcx0 < 270:
            draw_text_with_bg(draw, (jx1 + 8, jy0 + 3), j_txt, fnt(FONT_MONO_BOLD, 12), TEXT)
        else:
            draw.text((rcx0 + 10, jy0 + 3), j_txt, font=fnt(FONT_MONO_BOLD, 12), fill=(255, 255, 255))

    rbx0, rby0, rbx1, rby1 = rx0 + 22, ry0 + 556, rx1 - 22, ry1 - 18
    draw.rounded_rectangle([rbx0, rby0, rbx1, rby1], radius=8, fill=BOX_BG, outline=PANEL_BORDER, width=1)
    draw.text((rbx0 + 14, rby0 + 10), "NATIVE RUST (x86_64, 0 B HEAP) & PURE JS KEYGEN RECEIPTS", font=fnt(FONT_MONO_BOLD, 12), fill=PURPLE)
    rline1 = (
        f"Native sign p50: Ed25519 {nat_1200['ed25519']['sign']['p50_ms']:.3f} ms | "
        f"FN-DSA-512 {nat_1200['fn-dsa-512']['sign']['p50_ms']:.3f} ms | "
        f"ML-DSA-44 {nat_1200['ml-dsa-44']['sign']['p50_ms']:.3f} ms"
    )
    rline2 = (
        f"Native sign p50: SLH-128f {nat_1200['slh-dsa-shake-128f']['sign']['p50_ms']:.1f} ms | "
        f"SLH-128s {nat_1200['slh-dsa-shake-128s']['sign']['p50_ms']:,.0f} ms (stack 59-351 KiB)"
    )
    rline3 = (
        f"JS keygen p50: ML-DSA-44 {js_1200['ml-dsa-44']['keygen']['p50_ms']:.2f} ms vs "
        f"FN-DSA-512 {js_1200['fn-dsa-512']['keygen']['p50_ms']:.1f} ms "
        f"({js_1200['fn-dsa-512']['keygen']['p50_ms']/js_1200['ml-dsa-44']['keygen']['p50_ms']:.0f}x slower)"
    )
    draw.text((rbx0 + 14, rby0 + 34), rline1, font=fnt(FONT_MONO, 12), fill=TEXT)
    draw.text((rbx0 + 14, rby0 + 56), rline2, font=fnt(FONT_MONO, 12), fill=TEXT)
    draw.text((rbx0 + 14, rby0 + 78), rline3, font=fnt(FONT_MONO, 12), fill=MUTED)

    # =========================================================
    # FOOTER TAKEAWAY BAR
    # =========================================================
    draw.rounded_rectangle([40, 808, 1560, 876], radius=10, fill=(16, 26, 42), outline=(45, 70, 105), width=1)
    draw.text(
        (60, 820),
        "BOTTOM LINE: Stack-optimized ML-DSA-44 (4.9 KiB M4 stack, 0.49 ms WASM, 9.6 KiB JS gz, 10 APDUs) is the only NIST-standardized",
        font=fnt(FONT_SANS_BOLD, 15),
        fill=GREEN,
    )
    draw.text(
        (60, 844),
        "scheme that fits Ledger SE SRAM, browser extension budgets, and 8 KiB Solana TxV2. Sources: live bench + Ledger SDK, pqm4, Trezor #4901 | @nykdotdev",
        font=fnt(FONT_SANS, 13),
        fill=MUTED,
    )

    out_path = ROOT / "wallet-signing-pq-card.png"
    img.save(out_path, format="PNG", optimize=True)
    print(f"Saved {out_path} ({img.size[0]}x{img.size[1]})")


if __name__ == "__main__":
    main()
