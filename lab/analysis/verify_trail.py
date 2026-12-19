#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""CASCADA'nın bulduğu 2-tur SL-128 diferansiyel karakteristiğini ampirik doğrula.

Karakteristik (sabit anahtar; x0'da MSB farkı):
    (80000000, 00000000, 00000000, 00000000)
      --2 tur, ağırlık 7 --> (00000000, 00000000, 80000000, 80c488c0)

Bu betik rastgele düz metin çiftleriyle bu çıkış farkının frekansını ölçer.
Araştırma amaçlıdır; güvenlik iddiası yoktur.
"""
from __future__ import annotations

import random
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "reference"))
import sl128_ref as ref  # noqa: E402

KEY_HEX = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c"
SAMPLE_KEY = ref.bytes_to_words(bytes.fromhex(KEY_HEX))
DELTA_IN = (0x80000000, 0, 0, 0)
DELTA_OUT = (0, 0, 0x80000000, 0x80C488C0)


def enc_reduced(block: tuple[int, int, int, int], blocks: list[list[int]], rounds: int):
    x = [block[i] ^ blocks[0][i] for i in range(4)]
    for r in range(rounds):
        rk = blocks[r + 1]
        t0 = ref.mix_f(x[1], rk[0], rk[1])
        t1 = ref.mix_f(x[3], rk[2], rk[3])
        x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
    return tuple(x)


def main() -> None:
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    rng = random.Random(0x7A_11)
    cases = [("örnek anahtar", SAMPLE_KEY)]
    for i in range(4):
        cases.append((f"rastgele-{i}", [rng.getrandbits(32) for _ in range(8)]))

    print("2 tur; beklenen Δin =", [f"{w:08x}" for w in DELTA_IN], "Δout =", [f"{w:08x}" for w in DELTA_OUT])
    print("CASCADA teorik ağırlık 7 -> p = 2^-7 =", 1 / 128)
    for label, key in cases:
        blocks = ref.expand_key(key)
        n = 100_000 if label == "örnek anahtar" else 20_000
        matches = 0
        started = time.time()
        for _ in range(n):
            x = [rng.getrandbits(32) for _ in range(4)]
            y = [x[i] ^ DELTA_IN[i] for i in range(4)]
            c = enc_reduced(tuple(x), blocks, 2)
            d = enc_reduced(tuple(y), blocks, 2)
            diff = tuple(c[i] ^ d[i] for i in range(4))
            if diff == DELTA_OUT:
                matches += 1
        p = matches / n
        print(
            f"{label:12s} n={n:7d} eşleşme={matches:5d} p≈{p:.5f} "
            f"(tahmin 0.00781) süre={time.time()-started:.1f}s"
        )


if __name__ == "__main__":
    main()
