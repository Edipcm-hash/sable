#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.2 için ampirik rotational-XOR (RX) taraması.

Sabit anahtar altında (tek-anahtar modeli) düz metin çiftleri
    x' = rotl_r(x)   (başlangıç RX farkı α=0)
olarak seçilir; r tur sonra çıktı RX farkı `rotl_r(C) xor C'` dağılımı ölçülür.
Rastgele bir şifre için bu dağılım 128-bit uzayda düzgün olmalıdır; belirgin bir
tepe noktası RX ayırt edicisine işaret eder. Bu bir keşif taramasıdır; bulgu
yoksa "bu örneklemde sinyal yok" denir, güvenlik kanıtı değildir.

    python lab/analysis/rx_empirical.py
"""
from __future__ import annotations

import collections
import random
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "reference"))
import sl128_ref as ref  # noqa: E402

KEY_HEX = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c"
KEY_WORDS = ref.bytes_to_words(bytes.fromhex(KEY_HEX))
BLOCKS = ref.expand_key(KEY_WORDS)
PRE = BLOCKS[0]
ROUND_KEYS = BLOCKS[1:33]


def encrypt_reduced(block: list[int], rounds: int) -> list[int]:
    x = [block[i] ^ PRE[i] for i in range(4)]
    for r in range(rounds):
        rk = ROUND_KEYS[r]
        t0 = ref.mix_f(x[1], rk[0], rk[1])
        t1 = ref.mix_f(x[3], rk[2], rk[3])
        x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
    return x


def rx_diff(a: list[int], b: list[int], rot: int) -> tuple[int, int, int, int]:
    return tuple(ref.rol(a[i], rot) ^ b[i] for i in range(4))


def main() -> None:
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    rng = random.Random(0x5258_5f31)
    samples = 20000
    rotations = (1, 2, 3, 7, 8, 12, 16, 24, 31)
    print(
        f"SL-128 v0.2 RX ampirik taraması: sabit anahtar, {samples} örnek/konfig, "
        "başlangıç RX farkı α=0 (x'=rot(x))"
    )
    for rounds in (1, 2, 3):
        print(f"\n--- {rounds} tur (son beyazlatma hariç; sabit son XOR RX farkı değiştirmez) ---")
        for rot in rotations:
            counts: collections.Counter[tuple[int, int, int, int]] = collections.Counter()
            started = time.time()
            for _ in range(samples):
                x = [rng.getrandbits(32) for _ in range(4)]
                xp = [ref.rol(w, rot) for w in x]
                out = encrypt_reduced(x, rounds)
                outp = encrypt_reduced(xp, rounds)
                counts[rx_diff(out, outp, rot)] += 1
            top = counts.most_common(3)
            best = top[0][1] / samples
            # rastgele 128-bit için beklenen en büyük tekrar olasılığı ~1/2^128
            flag = " <-- SINYAL?" if best > max(0.0005, 4.0 / samples) else ""
            print(
                f"r={rot:2d}: farklı={len(counts):5d} en iyi tekrar={top[0][1]:4d}/{samples} "
                f"(p≈{best:.5f}) ikinci={top[1][1]:3d} süre={time.time()-started:.1f}s{flag}"
            )
    print("\nNot: Tarama yalnızca α=0 ve bu örneklemi kapsar; negatif sonuç güvenlik kanıtı değildir.")


if __name__ == "__main__":
    main()
