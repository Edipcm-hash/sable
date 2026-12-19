#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.2 — bağımsız Python referansı (Sable Lab, ARAŞTIRMA, ÜRETİM DIŞI).

Bu dosya herhangi bir üçüncü taraf paketi kullanmaz. Amaç, Rust referans
uygulamasının KAT vektörlerini tasarım belgesindeki tanımdan bağımsız olarak
yeniden üretip karşılaştırmaktır. Kriptografik güvenlik iddiası taşımaz.

Kullanım:
    python sl128_ref.py [vektor_dosyasi]
"""

from __future__ import annotations

import sys
from pathlib import Path

MASK = 0xFFFF_FFFF
ROUNDS = 32
KEY_ROT = (3, 7, 11, 13, 17, 19, 23, 29)
GOLDEN = 0x9E37_79B9
KS_XOR = 0xA5A5_5A5A
KS_PASSES = 2


def rol(x: int, n: int) -> int:
    n %= 32
    x &= MASK
    return x if n == 0 else ((x << n) | (x >> (32 - n))) & MASK


def mix_f(x: int, k0: int, k1: int) -> int:
    """İki şeritli ARX karıştırıcı F."""
    u = (x + k0) & MASK
    v = k1 & MASK
    for rot in (16, 12, 8, 7):
        u = (u + v) & MASK
        v = (v ^ u) & MASK
        v = rol(v, rot)
    return (u ^ v) & MASK


def key_schedule_rc(n: int) -> int:
    """v0.2: SplitMix64 son-karıştırıcı; v0.1'deki RC(4)=RC(39) tekrarı düzeltildi."""
    mask64 = (1 << 64) - 1
    seed = ((KS_XOR & MASK) << 32) | (GOLDEN & MASK)
    z = (seed ^ (n & MASK)) & mask64
    z = ((z ^ (z >> 30)) * 0xBF58_476D_1CE4_E5B9) & mask64
    z = ((z ^ (z >> 27)) * 0x94D0_49BB_1331_11EB) & mask64
    z ^= z >> 31
    return ((z & MASK) ^ (z >> 32)) & MASK


def key_mix_pass(s: list[int], rc: int) -> list[int]:
    """Anahtar durumunun bir karıştırma geçişi; güncellemeler sıralı ve yerinde."""
    for j in range(8):
        r = (j * 5) % 31 + 1
        x = s[(j + 1) % 8]
        k0 = (s[(j + 3) % 8] + rol(rc, r)) & MASK
        k1 = s[(j + 5) % 8] ^ rc
        t = mix_f(x, k0, k1)
        s[j] = rol((s[j] + t) & MASK, KEY_ROT[j])
    return s[1:] + s[:1]


def expand_key(key: list[int]) -> list[list[int]]:
    """pre, 32 tur anahtarı ve post içeren 34 blok döndürür."""
    s = [word & MASK for word in key]
    blocks: list[list[int]] = []
    for i in range(ROUNDS + 2):
        base = i * KS_PASSES
        for p in range(KS_PASSES):
            s = key_mix_pass(s, key_schedule_rc(base + p))
        blocks.append(
            [
                s[0] ^ rol(s[5], 7),
                (s[1] + rol(s[6], 11)) & MASK,
                s[2] ^ rol(s[7], 13),
                (s[3] + rol(s[4], 17)) & MASK,
            ]
        )
    return blocks


def encrypt_block(block: list[int], key: list[int]) -> list[int]:
    blocks = expand_key(key)
    x = [block[i] ^ blocks[0][i] for i in range(4)]
    for r in range(ROUNDS):
        rk = blocks[r + 1]
        t0 = mix_f(x[1], rk[0], rk[1])
        t1 = mix_f(x[3], rk[2], rk[3])
        x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
    return [x[i] ^ blocks[ROUNDS + 1][i] for i in range(4)]


def decrypt_block(cipher: list[int], key: list[int]) -> list[int]:
    blocks = expand_key(key)
    y = [cipher[i] ^ blocks[ROUNDS + 1][i] for i in range(4)]
    for r in range(ROUNDS - 1, -1, -1):
        rk = blocks[r + 1]
        t0 = mix_f(y[0], rk[0], rk[1])
        t1 = mix_f(y[2], rk[2], rk[3])
        y = [y[3] ^ t1, y[0], y[1] ^ t0, y[2]]
    return [y[i] ^ blocks[0][i] for i in range(4)]


def bytes_to_words(raw: bytes) -> list[int]:
    if len(raw) % 4 != 0:
        raise ValueError("bayt uzunluğu 4'ün katı olmalı")
    return [int.from_bytes(raw[i : i + 4], "little") for i in range(0, len(raw), 4)]


def words_to_hex(words: list[int]) -> str:
    return b"".join(w.to_bytes(4, "little") for w in words).hex()


def verify_vectors(path: Path) -> int:
    checked = 0
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        fields = dict(part.split("=", 1) for part in line.split())
        name = fields["case"]
        key_bytes = bytes.fromhex(fields["key"])
        pt_bytes = bytes.fromhex(fields["pt"])
        expected = fields["ct"].lower()
        if len(key_bytes) != 32 or len(pt_bytes) != 16:
            raise AssertionError(f"{name}: beklenmeyen anahtar/blok uzunluğu")
        key = bytes_to_words(key_bytes)
        block = bytes_to_words(pt_bytes)
        got_words = encrypt_block(block, key)
        got = words_to_hex(got_words)
        if got != expected:
            raise AssertionError(f"{name}: beklenen {expected}, elde {got}")
        if decrypt_block(got_words, key) != block:
            raise AssertionError(f"{name}: tersinirlik başarısız")
        checked += 1
    return checked


def main() -> int:
    if len(sys.argv) > 1:
        path = Path(sys.argv[1])
    else:
        path = Path(__file__).resolve().parents[1] / "vectors" / "sl128_v0.2.txt"
    count = verify_vectors(path)
    print(f"sl128_ref.py: {count} vectors verified (independent Python reference)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
