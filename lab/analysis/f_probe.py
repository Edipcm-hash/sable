#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 F fonksiyonu: diferansiyel tarama, çakışma (non-bijectivity) ve RX gözlemi.

Araştırma amaçlıdır; güvenlik iddiası yoktur. Çalıştırma:
    python lab/analysis/f_probe.py
"""
from __future__ import annotations

import argparse
import collections
import random
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "reference"))
import sl128_ref as ref  # noqa: E402

MASK = 0xFFFFFFFF
KEY_HEX = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c"
KEY_WORDS = ref.bytes_to_words(bytes.fromhex(KEY_HEX))
BLOCKS = ref.expand_key(KEY_WORDS)
FIRST_RK = BLOCKS[1]


def top_diff(delta: int, k0: int, k1: int, samples: int, rng: random.Random):
    counts: collections.Counter[int] = collections.Counter()
    for _ in range(samples):
        x = rng.getrandbits(32)
        counts[ref.mix_f(x, k0, k1) ^ ref.mix_f(x ^ delta, k0, k1)] += 1
    return counts.most_common(5), len(counts)


def single_bit_table(k0: int, k1: int, samples: int, seed: int):
    rng = random.Random(seed)
    rows = []
    for bit in range(32):
        top, distinct = top_diff(1 << bit, k0, k1, samples, rng)
        rows.append((bit, top[0][1] / samples, distinct, top[0][0], top[1][1] / samples))
    return rows


def collision_search(k0: int, k1: int, max_samples: int = 1_500_000):
    seen: dict[int, int] = {}
    for x in range(max_samples):
        y = ref.mix_f(x, k0, k1)
        if y in seen:
            return seen[y], x, y
        seen[y] = x
    return None


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", type=int, default=6000)
    args = parser.parse_args()
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass

    rng = random.Random(0x51_128)
    print(
        f"F XOR-diferansiyel taraması: {args.samples} örnek/fark; "
        "örnek anahtar ilk tur anahtarları: "
        f"k0={FIRST_RK[0]:08x} k1={FIRST_RK[1]:08x}"
    )
    rows = single_bit_table(FIRST_RK[0], FIRST_RK[1], args.samples, seed=0x51_128)
    rows_by_prob = sorted(rows, key=lambda r: r[1], reverse=True)
    print("En yüksek maksimum olasılıklı 10 tek-bit girdi farkı:")
    for bit, maxp, distinct, out_diff, secondp in rows_by_prob[:10]:
        print(
            f"  Δ=1<<{bit:2d} ({1<<bit:08x}) -> en olası çıktı farkı {out_diff:08x}, "
            f"p≈{maxp:.5f}, ikinci p≈{secondp:.5f}, farklı çıktı={distinct}"
        )

    print("\nAnahtar bağımlılığı: Δ=0x80000000 için farklı rastgele anahtarlarda en iyi çıktı farkı")
    for label, k0, k1 in [
        ("ilk tur anahtarı", FIRST_RK[0], FIRST_RK[1]),
        ("sabit key", 0x89ABCDEF, 0x0FEDCBA9),
        ("sıfır", 0, 0),
    ] + [
        (f"rastgele-{i}", rng.getrandbits(32), rng.getrandbits(32)) for i in range(5)
    ]:
        top, distinct = top_diff(0x80000000, k0, k1, args.samples, rng)
        print(
            f"  {label:16s} k0={k0:08x} k1={k1:08x}: top {top[0][0]:08x} "
            f"p≈{top[0][1]/args.samples:.5f} (adet {top[0][1]}), ikinci {top[1][0]:08x} p≈{top[1][1]/args.samples:.5f}"
        )

    print("\nNon-bijectivity (çakışma) taraması — F: {0,1}^32 -> {0,1}^32:")
    for label, k0, k1 in [
        ("ilk tur anahtarı", FIRST_RK[0], FIRST_RK[1]),
        ("sabit key", 0x89ABCDEF, 0x0FEDCBA9),
        ("sıfır", 0, 0),
    ]:
        started = time.time()
        found = collision_search(k0, k1)
        if found:
            x, y, out = found
            print(
                f"  {label:16s}: F({x:08x}) = F({y:08x}) = {out:08x}; "
                f"x xor y = {x ^ y:08x}; süre {time.time()-started:.2f}s"
            )
        else:
            print(f"  {label:16s}: 1.5M örnekte çakışma bulunamadı")

    print("\nGlobal dönme simetrisi (F'ye aynı anahtar, döndürülmüş girdi):")
    for rot in (1, 7, 8, 12, 16, 31):
        trials = 20000
        hits = 0
        for _ in range(trials):
            x = rng.getrandbits(32)
            hits += ref.mix_f(ref.rol(x, rot), FIRST_RK[0], FIRST_RK[1]) == ref.rol(
                ref.mix_f(x, FIRST_RK[0], FIRST_RK[1]), rot
            )
        print(f"  r={rot:2d}: {hits}/{trials} eşleşme")

    print(
        "\nDönme simetrisi (girdi VE iki alt anahtar birlikte döndürülür; rastgele x,k0,k1):"
    )
    for rot in (1, 2, 7, 8, 12, 16, 31):
        trials = 20000
        hits = 0
        for _ in range(trials):
            x = rng.getrandbits(32)
            a = rng.getrandbits(32)
            b = rng.getrandbits(32)
            hits += ref.mix_f(ref.rol(x, rot), ref.rol(a, rot), ref.rol(b, rot)) == ref.rol(
                ref.mix_f(x, a, b), rot
            )
        print(f"  r={rot:2d}: {hits}/{trials} eşleşme (rastgele 32-bit tabanı ~{trials / 2**32:.2e})")
    print("\nAyrıntılı RX literatürü: lab/docs/research/advanced-attacks.md ve docs/LITERATURE.md.")


if __name__ == "__main__":
    main()
