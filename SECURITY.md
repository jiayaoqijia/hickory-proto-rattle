# Security

This is unaudited research software. Keep it out of production.

Use [private reporting](https://github.com/jiayaoqijia/hickory-proto-rattle/security/advisories/new)
for sensitive issues. Include a synthetic example, expected behavior, observed results and the compiler and library
revisions. Keep real DNS traffic, credentials, addresses, query names and personal information out of reports.

## Treat the header as untrusted

- Supply a DNS message starting at its ID. Remove any transport framing first.
- A successful read means there are at least twelve bytes. It does not establish that any records are present.
- Check the length, enforce independent limits and validate the remaining message before using the counts.
  Avoid reserving memory based on the advertised counts alone.
- For ordinary DNS messages, a failed minimum size check rules out a complete set of records of the stated counts.
  A passing check still permits malformed names, pointers, lengths and data.
- Check policy for the reserved bit on the original bytes. Reading discards it. Treat AD, CD and all other flags
  as data. This library cannot authenticate DNS answers or verify signatures.
- Enforce four-bit code limits on manually constructed headers if loss of the high bits is unacceptable.

## Rust reference

[RUSTSEC-2026-0491](https://rustsec.org/advisories/RUSTSEC-2026-0491.html) concerns allocating section vectors
from counts in untrusted DNS messages. RustSec lists a fix in 0.26.2. The test reference here is 0.26.4.
The Rattle header functions create no section vectors. The proof gives a size formula and makes no memory
consumption guarantee for downstream decoders.

The [RustSec list](https://rustsec.org/packages/hickory-proto.html) also covers DNSSEC validation, text parsing,
record handling and compression. Those operations are outside this port. No claim is made about preventing
a particular advisory. See [SOUNDNESS.md](SOUNDNESS.md) for the scope of the proofs.
