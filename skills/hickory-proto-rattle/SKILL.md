---
name: hickory-proto-rattle
description: Read and emit fixed DNS wire headers in Rattle. Use for DNS flags, counts, minimum lengths, canonicalization and Header proof contracts.
license: GPL-3.0-only
---

# DNS headers

Use `//hickory_proto:hickory_proto` in this repository or
`@hickory_proto_rattle//hickory_proto:hickory_proto` with the dependency installed.
Import `hickory_proto::Header`.

1. Pass bytes beginning at the ID to `Header::read`. Remove any length prefix first.
   Handle `None` for fewer than twelve bytes. Later bytes belong to the message body.
2. Treat all flags and counts as untrusted. Inspect byte 3 of the original message if policy requires a zero Z bit.
   The reader ignores Z and preserves AD and CD. The op code and low response code are numeric.
3. For ordinary DNS messages, `h.fits_minimum(packet.len())` rejects impossible sizes.
   Verify names, records, op codes and application limits separately. Never allocate from counts alone.
4. Use `h.emit()` to write exactly twelve bytes. The upper nibbles of manually supplied codes disappear.
   Preserve any message body separately.
5. For contracts see [the model](../../hickory_proto/specs/Lib.antt),
   [the laws](../../hickory_proto/specs/Laws.antt) and [the example](../../example/src/main.rt).

Run the [quickstart](../../README.md#quickstart) on x86-64 Linux. Require exit 0 from the full Bazel build.
Read [SOUNDNESS.md](../../SOUNDNESS.md) before stating a guarantee. This is unaudited research software.
It does not implement a resolver, message parser or DNSSEC validator.
