#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.1 için CASCADA tabanlı otomatik XOR-diferansiyel karakteristik araması.

Bu betik, sabit bir anahtar için (tek-anahtar modeli) indirgenmiş turlu
şifrelemenin en iyi XOR-diferansiyel karakteristiklerini SMT ile arar.
CASCADA harici bir araçtır (https://github.com/ranea/CASCADA); bu betiği
çalıştırmak için lab/tools/CASCADA klonu ve uygun Python ortamı gerekir.
Ayrıntı: lab/analysis/README.md.

UYARI: Bu bir araştırma aracıdır; bulgular güvenlik iddiası değildir.
"""
from __future__ import annotations

import argparse
import sys
import time
from pathlib import Path

try:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
except Exception:
    pass

HERE = Path(__file__).resolve().parent
CASCADA_DIR = HERE.parent / "tools" / "CASCADA"
REF_DIR = HERE.parent / "reference"
if str(CASCADA_DIR) not in sys.path:
    sys.path.insert(0, str(CASCADA_DIR))
if str(REF_DIR) not in sys.path:
    sys.path.insert(0, str(REF_DIR))

import sl128_ref as ref  # noqa: E402
from cascada.bitvector.core import Constant  # noqa: E402
from cascada.bitvector.operation import RotateLeft  # noqa: E402
from cascada.bitvector.ssa import RoundBasedFunction  # noqa: E402
from cascada.differential.difference import XorDiff  # noqa: E402
from cascada.smt.chsearch import (  # noqa: E402
    INCREMENT_NUM_ROUNDS,
    ChModelAssertType,
    PrintingMode,
    round_based_ch_search,
)

# v0.1 CLI `avalanche` örneğindeki sabit anahtar (little-endian kelimelere çevrilir)
KEY_HEX = "5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c"
KEY_WORDS = ref.bytes_to_words(bytes.fromhex(KEY_HEX))
BLOCKS = ref.expand_key(KEY_WORDS)
PRE = BLOCKS[0]
ROUND_KEYS = BLOCKS[1:33]
POST = BLOCKS[33]


def _c(value: int) -> Constant:
    return Constant(value & 0xFFFFFFFF, 32)


def sl_mix_f_cascada(x, k0: int, k1: int):
    """Aynı F, fakat CASCADA bit-vektör ifadeleriyle; k0/k1 sabit anahtar kelimeleri."""
    u = x + _c(k0)
    v = _c(k1)
    for rot in (16, 12, 8, 7):
        u = u + v
        v = v ^ u
        v = RotateLeft(v, rot)
    return u ^ v


class SL128ReducedFixedKey(RoundBasedFunction):
    """Ön-beyazlatma + ilk `num_rounds` tur (son-beyazlatma hariç).

    Anahtar kelimeleri bu modelde sabittir; yani tek-anahtar diferansiyel
    karakteristik aranır. Tam şifrelemedeki son XOR sabiti farkları değiştirmez.
    """

    input_widths = [32, 32, 32, 32]
    output_widths = [32, 32, 32, 32]
    num_rounds = 2

    @classmethod
    def eval(cls, x0, x1, x2, x3):
        x = [x0, x1, x2, x3]
        for i in range(4):
            x[i] = x[i] ^ _c(PRE[i])
        for r in range(cls.num_rounds):
            rk = ROUND_KEYS[r]
            t0 = sl_mix_f_cascada(x[1], rk[0], rk[1])
            t1 = sl_mix_f_cascada(x[3], rk[2], rk[3])
            x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
        return x

    @classmethod
    def set_num_rounds(cls, new_num_rounds):
        cls.num_rounds = new_num_rounds


def ref_encrypt_reduced_words(block: list[int], rounds: int) -> list[int]:
    """Rust `encrypt_block_reduced` ile aynı tanım: pre + rounds tur, post yok."""
    x = [block[i] ^ PRE[i] for i in range(4)]
    for r in range(rounds):
        rk = ROUND_KEYS[r]
        t0 = ref.mix_f(x[1], rk[0], rk[1])
        t1 = ref.mix_f(x[3], rk[2], rk[3])
        x = [x[1], x[2] ^ t0, x[3], x[0] ^ t1]
    return x


def check_model_against_reference() -> None:
    """CASCADA modelinin sabit değerlerde Python referansıyla aynı olduğunu doğrula."""
    block = ref.bytes_to_words(bytes.fromhex("9daa8fa407387a1593d0a1349b5273d5"))
    for rounds in (0, 1, 2, 4, 8):
        SL128ReducedFixedKey.set_num_rounds(rounds)
        got = [int(v) for v in SL128ReducedFixedKey(*[_c(w) for w in block])]
        want = ref_encrypt_reduced_words(block, rounds)
        if got != want:
            raise AssertionError(f"model uyuşmazlığı rounds={rounds}: {got} != {want}")
    print("CASCADA modeli Python referansıyla aynı: OK (0,1,2,4,8 tur)")


ASSERT_TYPES = {
    "weight": ChModelAssertType.ValidityAndWeight,
    "validity": ChModelAssertType.Validity,
    "prob1": ChModelAssertType.ProbabilityOne,
}


def search(
    initial_rounds: int, final_rounds: int, assert_mode: str = "weight"
) -> None:
    """Her tur sayısı için ilk karakteristiği yazdırır.

    assert_mode='weight' en düşük ağırlıklı karakteristiği arar (yavaş olabilir);
    'validity' yalnızca geçerli bir karakteristik bulur (ağırlık kanıtı yok).
    """
    check_model_against_reference()
    started = time.time()
    assert_type = ASSERT_TYPES[assert_mode]
    extra_kwargs = {}
    if assert_type == ChModelAssertType.ValidityAndWeight:
        extra_kwargs["extra_findnextchweight_args"] = {"initial_weight": 0}
    iterator = round_based_ch_search(
        SL128ReducedFixedKey,
        initial_rounds,
        final_rounds,
        XorDiff,
        assert_type,
        "z3",
        extra_chfinder_args={
            "exclude_zero_input_prop": True,
            "printing_mode": PrintingMode.Silent,
        },
        **extra_kwargs,
    )
    try:
        while True:
            try:
                num_rounds, ch = next(iterator)
            except StopIteration:
                break
            weight = getattr(ch, "ch_weight", "?")
            print(
                f"rounds={num_rounds} weight={weight} time={time.time()-started:.1f}s "
                f"ch={ch.srepr()}",
                flush=True,
            )
            if num_rounds >= final_rounds:
                break
            # Bu tur için ilk karakteristiği aldık; sonraki tura geç.
            iterator.send(INCREMENT_NUM_ROUNDS)
    finally:
        try:
            iterator.close()
        except Exception:
            pass
    print(f"done in {time.time()-started:.1f}s")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--initial-rounds", type=int, default=1)
    parser.add_argument("--final-rounds", type=int, default=2)
    parser.add_argument(
        "--assert-type",
        choices=sorted(ASSERT_TYPES),
        default="weight",
        help="weight=en iyi ağırlık araması (yavaş); validity=yalnız geçerli karakteristik",
    )
    args = parser.parse_args()
    search(args.initial_rounds, args.final_rounds, args.assert_type)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
