#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.1: sabit girdi farkı için CASCADA ile bir XOR-diferansiyel iz bulma.

Kullanım (lab/tools/.venv Python'u ile):
    python lab/analysis/cascada_targeted.py --rounds 2 --input-diff "80000000,00000000,00000000,00000000"

Girdi farkı dört 32-bit kelime (x0,x1,x2,x3), her biri tam 8 hex hanedir.
Sabit anahtar modeli kullanılır (aynı anahtar, anahtar farkı yok).
Sonuçlar araştırma amaçlıdır; güvenlik iddiası değildir.

ÖNEMLİ: CASCADA'nın ağırlık modeli bu bileşik ARX devresi için yaklaşıktır
(`ch_model.error() > 0`). Bu betik `find_next_ch_increasing_weight` üretecinin
ilk sonucunu alır; model hatası sıfır olmadığında bunun optimal olduğu
GÖSTERİLMEZ. Çıktı "bulunan bir karakteristik ve CASCADA ağırlık tahmini"dir.
"""
from __future__ import annotations

import argparse
import sys
import time

from cascada_sl128 import (  # noqa: F401  (yol kurulumu ve sabitler)
    KEY_WORDS,
    PrintingMode,
    ROUND_KEYS,
    SL128ReducedFixedKey,
    XorDiff,
    check_model_against_reference,
)
from cascada.bitvector.core import Constant
from cascada.differential.chmodel import ChModel
from cascada.smt.chsearch import ChFinder, ChModelAssertType


def parse_input_diff(text: str) -> list[int]:
    parts = [p.strip() for p in text.replace(" ", ",").split(",") if p.strip()]
    if len(parts) != 4:
        raise ValueError("girdi farkı dört 32-bit kelime olmalı: x0,x1,x2,x3")
    words: list[int] = []
    for part in parts:
        if len(part) != 8 or any(ch not in "0123456789abcdefABCDEF" for ch in part):
            raise ValueError(
                f"her kelime tam 8 hex hane olmalı: {part!r} geçersiz"
            )
        words.append(int(part, 16))
    return words


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rounds", type=int, required=True)
    parser.add_argument(
        "--input-diff", required=True, help="x0,x1,x2,x3 (her biri 8 hex hane)"
    )
    parser.add_argument("--max-weight", type=int, default=40)
    parser.add_argument("--solver", default="z3")
    args = parser.parse_args()

    check_model_against_reference()
    words = parse_input_diff(args.input_diff)
    if all(w == 0 for w in words):
        raise SystemExit("girdi farkı sıfır olamaz")

    SL128ReducedFixedKey.set_num_rounds(args.rounds)
    ch_model = ChModel(SL128ReducedFixedKey, XorDiff, ["dp0", "dp1", "dp2", "dp3"])
    print(
        f"model error (CASCADA ağırlık modeli yaklaşıklığı) = {ch_model.error()}",
        flush=True,
    )
    v2c = {}
    for i, value in enumerate(words):
        # Dört kelimenin tamamı sabitlenir; sıfır olanlar da kısıtlanmalıdır,
        # aksi hâlde çözücü "sıfır sandığımız" kelimelere fark ekleyebilir.
        v2c[ch_model.input_diff[i]] = Constant(value, 32)

    ch_finder = ChFinder(
        ch_model,
        ChModelAssertType.ValidityAndWeight,
        args.solver,
        solver_seed=0,
        printing_mode=PrintingMode.Silent,
        var_prop2ct_prop=v2c,
        exclude_zero_input_prop=True,
    )
    started = time.time()
    generator = ch_finder.find_next_ch_increasing_weight(
        0, final_weight=args.max_weight, stop_after_optimal=True
    )
    found = False
    for weight_yield in generator:
        ch = weight_yield[-1] if isinstance(weight_yield, tuple) else weight_yield
        print(
            f"rounds={args.rounds} input={args.input_diff} found characteristic "
            f"cascada_weight={ch.ch_weight} (optimal olduğu gösterilmedi) "
            f"time={time.time()-started:.1f}s\n  {ch.srepr()}"
        )
        found = True
        break
    if not found:
        print(
            f"rounds={args.rounds} input={args.input_diff}: "
            f"weight <= {args.max_weight} için karakteristik bulunamadı "
            f"({time.time()-started:.1f}s)"
        )
    return 0


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    raise SystemExit(main())
