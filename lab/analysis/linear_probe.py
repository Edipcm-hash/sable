#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.1 için ampirik doğrusal korelasyon taraması (F ve indirgenmiş turlar).

Tek-bit giriş maskeleri × tek-bit çıkış maskeleri için
    corr(a,b) = E[(-1)^{<a,x> ⊕ <b,f(x)>}]
ölçülür. Rastgele bir fonksiyon için beklenen |corr| ~ 1/sqrt(N) düzeyindedir;
belirgin ve örneklem büyüdükçe kaybolmayan korelasyonlar doğrusal ayırt edici
adayıdır. Bu tarama güvenlik kanıtı değildir ve yalnızca tek-bit maskeleri kapsar.

Gereksinim: numpy. Çalıştırma:
    python lab/analysis/linear_probe.py
"""
from __future__ import annotations

import argparse
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "reference"))
import sl128_ref as ref  # noqa: E402

KEY_HEX = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c"
KEY_WORDS = ref.bytes_to_words(bytes.fromhex(KEY_HEX))
BLOCKS = ref.expand_key(KEY_WORDS)
PRE = BLOCKS[0]
ROUND_KEYS = BLOCKS[1:33]


def mix_f_np(x: np.ndarray, k0: int, k1: int) -> np.ndarray:
    """F'nin numpy uint32 vektörleştirilmiş hâli (32-bit sarma aritmetiği)."""
    with np.errstate(over="ignore"):
        u = x + np.uint32(k0)
        v = np.full_like(u, np.uint32(k1))
        for rot in (16, 12, 8, 7):
            u = u + v
            v = v ^ u
            v = (v << np.uint32(rot)) | (v >> np.uint32(32 - rot))
        return u ^ v


def encrypt_reduced_np(words: list[np.ndarray], rounds: int) -> list[np.ndarray]:
    """Sabit anahtar; pre + `rounds` tur (son beyazlatma yok). Girdi 4×N uint32."""
    with np.errstate(over="ignore"):
        x = [words[i] ^ np.uint32(PRE[i]) for i in range(4)]
        for r in range(rounds):
            rk = ROUND_KEYS[r]
            t0 = mix_f_np(x[1], rk[0], rk[1])
            t1 = mix_f_np(x[3], rk[2], rk[3])
            x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
    return x


def sign_bits(words: list[np.ndarray], width_bits: int = 32) -> np.ndarray:
    """(N, 4*32) float32 işaret matrisi: bit=1 için -1, 0 için +1."""
    n = words[0].shape[0]
    out = np.empty((n, width_bits * len(words)), dtype=np.float32)
    shifts = np.arange(32, dtype=np.uint32)
    for wi, w in enumerate(words):
        bits = ((w[:, None] >> shifts) & np.uint32(1)).astype(np.float32)
        out[:, wi * 32 : (wi + 1) * 32] = 1.0 - 2.0 * bits
    return out


def correlation_matrix(sign_in: np.ndarray, sign_out: np.ndarray) -> np.ndarray:
    return (sign_in.T @ sign_out) / np.float32(sign_in.shape[0])


def describe_top(corr: np.ndarray, label: str, top_n: int = 5) -> None:
    n_in, n_out = corr.shape
    flat = np.abs(corr).ravel()
    idx = np.argpartition(flat, -top_n)[-top_n:]
    idx = idx[np.argsort(flat[idx])[::-1]]
    # Rastgele bir fonksiyon için maks |corr| beklentisi (yaklaşık):
    # sqrt(2 ln(n_in*n_out) / N) — N'yi çağıran bilir; burada yalnız bilgi amaçlı.
    print(f"\n{label}: en yüksek |korelasyon| ({top_n} adet)")
    for flat_idx in idx:
        i, j = divmod(int(flat_idx), n_out)
        c = float(corr[i, j])
        bias = abs(c) / 2.0
        weight = (-math.log2(bias * bias)) if bias > 0 else float("inf")
        print(
            f"  giriş biti {i:3d} (mask {1 << (i % 32):08x} kelime {i // 32})"
            f" -> çıkış biti {j:3d} (mask {1 << (j % 32):08x} kelime {j // 32}): "
            f"corr={c:+.6f} bias≈{bias:.6f} kabaca ağırlık≈{weight:.1f}"
        )
    for threshold in (0.02, 0.03, 0.05):
        count = int(np.sum(flat > threshold))
        print(f"  |corr| > {threshold:.2f}: {count} / {n_in * n_out} hücre")
    print(f"  ortalama |corr| = {float(flat.mean()):.6f}")


def probe_f(samples: int, rng: np.random.Generator) -> None:
    xs = rng.integers(0, 2**32, size=samples, dtype=np.uint32)
    sx = sign_bits([xs])  # (N,32)
    print(f"\n=== F tek-bit doğrusal korelasyonu: N={samples} ===")
    for label, k0, k1 in [
        ("ilk tur anahtarı", ROUND_KEYS[0][0], ROUND_KEYS[0][1]),
        ("sıfır", 0, 0),
        ("rastgele-0", int(rng.integers(0, 2**32, dtype=np.uint32)), int(rng.integers(0, 2**32, dtype=np.uint32))),
    ]:
        ys = mix_f_np(xs, k0, k1)
        sy = sign_bits([ys])
        corr = correlation_matrix(sx, sy)
        describe_top(corr, f"F/{label} k0={k0:08x} k1={k1:08x}", top_n=5)
    # rastgele fonksiyon referansı için beklenen maksimum |corr| ~ sqrt(2 ln(1024)/N)
    print(
        f"  Referans: rastgele fonksiyon için beklenen maks |corr| ≈ "
        f"{math.sqrt(2 * math.log(32 * 32) / samples):.5f}"
    )


def probe_cipher(samples: int, rounds_list: tuple[int, ...], rng: np.random.Generator) -> None:
    print(f"\n=== SL-128 indirgenmiş turlar: 128×128 tek-bit doğrusal korelasyon, N={samples} ===")
    words = [rng.integers(0, 2**32, size=samples, dtype=np.uint32) for _ in range(4)]
    sign_in = sign_bits(words)
    baseline = math.sqrt(2 * math.log(128 * 128) / samples)
    print(f"Tek-bit maskeler için rastgelelik referansı: maks |corr| ≈ {baseline:.5f}")
    for r in rounds_list:
        out = encrypt_reduced_np(words, r)
        sign_out = sign_bits(out)
        corr = correlation_matrix(sign_in, sign_out)
        describe_top(corr, f"{r} tur", top_n=5)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--f-samples", type=int, default=200000)
    parser.add_argument("--cipher-samples", type=int, default=50000)
    parser.add_argument("--rounds", type=int, nargs="+", default=[1, 2, 3, 4])
    parser.add_argument("--seed", type=int, default=0x4C494E)
    args = parser.parse_args()
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    rng = np.random.default_rng(args.seed)
    probe_f(args.f_samples, rng)
    probe_cipher(args.cipher_samples, tuple(args.rounds), rng)
    print(
        "\nNot: Tek-bit maskelerle, sınırlı örnekle yapılan bir taramadır; "
        "çok-bit maskeleri, linear hull ve 5+ tur kapsanmadı. Negatif sonuç güvenlik kanıtı değildir."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
