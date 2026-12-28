# Six years of building Sable

> [Türkçe](STORY.md) | **English**

This is the story behind the code, written by the maintainer. It is not a security
claim; the current status is in [STATUS](STATUS.en.md). The essay was written at the
v2.0 release; later capabilities and limits are recorded in the README and STATUS.

## Where it started

Six years ago I wanted to understand what “post-quantum file encryption” actually
meant when the primitives are composed, not just called. It started with a simple
question: can a small, readable Rust tool encrypt a file to a recipient whose key is
both classical and post-quantum, and still let the recipient know who sent it?

The first versions were deliberately small — a hybrid KEM, a framed AES-GCM payload, a
key file protected by a passphrase. I gave the releases Cartoon Network character
names because engineering should still be fun. Finn, Samurai Jack, Dexter, Raven,
Starfire, Beast Boy, Aqualad, Kid Flash, Speedy, and **Terra** for v2.0.

## What got harder

- **Composing cryptography is the hard part.** Calling ML-KEM or AES-GCM is a few
  lines; binding recipient keys, signatures, chunk counters, final flags, nonces and
  domain separators into one authenticated transcript took far longer. Every field
  has to be unambiguous in another implementation.
- **“Frozen” was a promise I could not keep yet.** I froze the format at v1.0 with no
  independent audit. That felt disciplined, but it turned every useful piece of
  feedback into a conflict with a label. In v2.0 I retired Format-Frozen and returned
  to **Beta / Experimental**. The code is careful; the claim should match reality.
- **The hard edge is not only the cipher.** Buffer locking, zeroization, temporary
  files, Windows ACLs, passphrase handling and accidental overwrite behaviour caused
  more bugs than the maths. I kept adding tests and small operational commands
  (`doctor`, `quickstart`, `trust`) because those are where users feel the product.
- **Limits are part of the design.** I added explicit notes about what is not protected:
  metadata, forward secrecy, key recovery, hardware keys, side channels. A tool that
  tells you its shape is easier to evaluate. That is also why the separate SL-128
  research left this repository — it was a learning project, never a Sable primitive,
  and its presence could create the wrong impression about what Sable uses.

## What stayed

Only standard primitives: X25519 + ML-KEM-768, HKDF-SHA-256, AES-256-GCM, Argon2id,
Ed25519 + ML-DSA-65. No custom cipher in the product. Deterministic KATs, a local
trust store, reproducible builds, SBOM, cross-platform packages, fuzzing and a
functional Test Me smoke. And a growing list of people who tested, argued, reported
and encouraged me along the way. Their nicknames are on the repository home page; I
am grateful to every one of them.

## Where v2.0 was heading

v2.0 is a deliberate opening:

- **Distribution.** One-line installers and prepared Cargo metadata, instead of asking
  everyone to clone and build.
- **ASCII armor.** A payload that can travel through email and chat.
- **A clearer front door.** A README about what Sable is and how to try it in thirty
  seconds; the engineering evidence lives in docs.

There is still a lot I would like to do: an honest SSH-key path, a container format
that can learn from external review, better operational hardening. I would rather
ship those carefully than claim them early. Thank you for reading this far — and for
holding the project to a high standard.
