#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.1 anahtar programı ve ilk ilgili-anahtar/dönme denemeleri.

Araştırma amaçlıdır; güvenlik iddiası yoktur. Çalıştırma:
    python lab/analysis/key_schedule_probe.py
"""
from __future__ import annotations

import collections
import random
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "reference"))
import sl128_ref as ref  # noqa: E402

MASK = 0xFFFFFFFF
KEY_HEX = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c"
KEY = ref.bytes_to_words(bytes.fromhex(KEY_HEX))
KEY_ROT = (3, 7, 11, 13, 17, 19, 23, 29)
KS_PASSES = 2
ROUNDS = 32


def key_mix_pass_ref(s: list[int], rc: int) -> list[int]:
    """sl128_ref ile aynı; durumu döndürür (ref fonksiyonu zaten yeni liste döndürür)."""
    return ref.key_mix_pass(list(s), rc)


def inv_key_mix_pass(s: list[int], rc: int) -> list[int]:
    """key_mix_pass'in tersi (rotasyonu geri al, j=7..0 sırayla ters güncelle)."""
    state = list(s)
    # forward sonunda s = s[1:] + s[:1] (sola 1 döndürme); geri: sağa 1
    state = state[-1:] + state[:-1]
    for j in range(7, -1, -1):
        r = (j * 5) % 31 + 1
        x = state[(j + 1) % 8]
        k0 = (state[(j + 3) % 8] + ref.rol(rc, r)) & MASK
        k1 = state[(j + 5) % 8] ^ rc
        t = ref.mix_f(x, k0, k1)
        rotated = state[j]
        unrotated = ref.rol(rotated, 32 - KEY_ROT[j])
        state[j] = (unrotated - t) & MASK
    return state


def encrypt_reduced(block: list[int], blocks: list[list[int]], rounds: int) -> list[int]:
    x = [block[i] ^ blocks[0][i] for i in range(4)]
    for r in range(rounds):
        rk = blocks[r + 1]
        t0 = ref.mix_f(x[1], rk[0], rk[1])
        t1 = ref.mix_f(x[3], rk[2], rk[3])
        x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
    return x


def main() -> None:
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    rng = random.Random(0x4B4559)

    print("== 1) RC(n), n=0..67 ==")
    rcs = [ref.key_schedule_rc(n) for n in range(68)]
    counts = collections.Counter(rcs)
    dup_indices = {hex(k): [i for i, x in enumerate(rcs) if x == k] for k, v in counts.items() if v > 1}
    print(
        f"68 sabit: benzersiz={len(counts)}, sıfır sayısı={sum(1 for x in rcs if x == 0)}, "
        f"tekrar={dup_indices}"
    )
    for hex_value, indices in dup_indices.items():
        if len(indices) >= 2:
            print(
                f"  ÇAKIŞMA: {hex_value} -> n={indices}; blok/pass: "
                + ", ".join(f"blok {i // 2} pass {i % 2}" for i in indices)
            )

    print("\n== 2) key_mix_pass tersinirlik testi ==")
    ok = 0
    for i in range(2000):
        s = [rng.getrandbits(32) for _ in range(8)]
        rc = rng.getrandbits(32)
        # Referans fonksiyon state'i döndürür.
        forward = key_mix_pass_ref(s, rc)
        backward = inv_key_mix_pass(forward, rc)
        if backward == s:
            ok += 1
        elif i < 3:
            print("  UYUŞMAZLIK", i, [hex(x) for x in s], [hex(x) for x in backward])
    print(f"2000 rastgele durum için tersinirlik: {ok}/2000")
    print("  Her adım F güncellenen s[j]'yi okumadığı için geri alma mümkündür; \
bu çıktı uygulama doğrulamasıdır.")

    print("\n== 3) Özel/simetrik anahtarlarda blok taraması ==")
    special = {
        "sıfır": [0] * 8,
        "tümü-1": [MASK] * 8,
        "tekrar-01234567": [0x01234567] * 8,
        "tekrar-deadbeef": [0xDEADBEEF] * 8,
        "ardışık": [0x03020100 + i * 0x04040404 for i in range(8)],
        "değişken-1": KEY,
    }
    for label, key in special.items():
        blocks = ref.expand_key(key)
        uniq = len({tuple(b) for b in blocks})
        zeros = sum(1 for b in blocks if b == [0, 0, 0, 0])
        print(
            f"  {label:16s}: 34 blokta benzersiz={uniq}, sıfır blok={zeros}, "
            f"pre={blocks[0][0]:08x}..., rk0={blocks[1][0]:08x}..., post={blocks[33][0]:08x}..."
        )

    print("\n== 4) İlgili-anahtar dönme taraması (K'=rol(K,r), P'=rol(P,r)) ==")
    samples = 20000
    rotations = (1, 8, 16, 31)
    for rounds in (1, 2):
        for rot in rotations:
            key2 = [ref.rol(w, rot) for w in KEY]
            blocks1 = ref.expand_key(KEY)
            blocks2 = ref.expand_key(key2)
            counts_rx = collections.Counter()
            started = time.time()
            for _ in range(samples):
                p = [rng.getrandbits(32) for _ in range(4)]
                pp = [ref.rol(w, rot) for w in p]
                c1 = encrypt_reduced(p, blocks1, rounds)
                c2 = encrypt_reduced(pp, blocks2, rounds)
                rx = tuple(ref.rol(c1[i], rot) ^ c2[i] for i in range(4))
                counts_rx[rx] += 1
            top = counts_rx.most_common(2)
            print(
                f"  tur={rounds} r={rot:2d}: farklı={len(counts_rx):5d} en iyi tekrar={top[0][1]}/{samples} "
                f"(p≈{top[0][1]/samples:.5f}) süre={time.time()-started:.1f}s"
            )

    print("\nNot: Dönme taraması yalnızca K'=rol(K,r) ve P'=rol(P,r) ilişkisini dener; \
ilgili-anahtar uzayının küçük bir kısmıdır. Negatif sonuç güvenlik kanıtı değildir.")


if __name__ == "__main__":
    main()
