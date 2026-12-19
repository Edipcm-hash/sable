#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""SL-128 v0.2 sabit anahtar modeli için CASCADA RX (rotational-XOR) ilk deneme.

Sadece düşük turlu bir araştırma denemesidir. Tam-şifre iddiası yoktur.
"""
from __future__ import annotations

import argparse
import sys
import time

from cascada_sl128 import (
    PrintingMode,
    SL128ReducedFixedKey,
    check_model_against_reference,
)
from cascada.differential.difference import RXDiff
from cascada.smt.chsearch import (
    INCREMENT_NUM_ROUNDS,
    ChModelAssertType,
    round_based_ch_search,
)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--initial-rounds", type=int, default=1)
    parser.add_argument("--final-rounds", type=int, default=1)
    parser.add_argument("--assert-type", choices=["weight", "validity"], default="weight")
    args = parser.parse_args()
    check_model_against_reference()
    assert_type = (
        ChModelAssertType.ValidityAndWeight
        if args.assert_type == "weight"
        else ChModelAssertType.Validity
    )
    extra = {}
    if assert_type == ChModelAssertType.ValidityAndWeight:
        extra["extra_findnextchweight_args"] = {"initial_weight": 0}
    started = time.time()
    iterator = round_based_ch_search(
        SL128ReducedFixedKey,
        args.initial_rounds,
        args.final_rounds,
        RXDiff,
        assert_type,
        "z3",
        extra_chfinder_args={
            "exclude_zero_input_prop": True,
            "printing_mode": PrintingMode.Silent,
        },
        **extra,
    )
    try:
        while True:
            try:
                num_rounds, ch = next(iterator)
            except StopIteration:
                break
            weight = getattr(ch, "ch_weight", "?")
            print(
                f"RX rounds={num_rounds} weight={weight} time={time.time()-started:.1f}s "
                f"ch={ch.srepr()}",
                flush=True,
            )
            if num_rounds >= args.final_rounds:
                break
            iterator.send(INCREMENT_NUM_ROUNDS)
    finally:
        try:
            iterator.close()
        except Exception:
            pass
    print(f"done in {time.time()-started:.1f}s")
    return 0


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    raise SystemExit(main())
