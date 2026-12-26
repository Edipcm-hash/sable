# valid_structural seed corpus

Seed inputs for the `valid_structural` fuzz target, generated from a throwaway Sable
identity (regeneration commands in [../../README.md](../../README.md)).

- `seed-1.sdr` — unsigned v1 container of a 3 KiB text payload (4328 B).
- `seed-2.sdr` — signed v2 container of the same payload (9693 B).
- `seed-3.sdr` — v1 truncated at 25 % (1082 B).
- `seed-4.sdr` — v2 truncated to its first 8 bytes (8 B).
- `seed-5.sdr` — v2 truncated at 75 % (7269 B).
