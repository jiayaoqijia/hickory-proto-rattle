<p align="center"><img src="docs/logo.svg" width="112" alt="DNS header with a check" /></p>
<h1 align="center">hickory-proto-rattle</h1>
<p align="center"><strong>Read and write the twelve-byte DNS header</strong><br />
The fixed header from <a href="https://docs.rs/hickory-proto/0.26.4/hickory_proto/op/struct.Header.html">hickory-proto 0.26.4</a>
in <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/inputs-131084-255da3" alt="131,084 inputs compared" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

A DNS header contains 96 bits. Read it and write it back through Hickory, and one bit can change.
The reserved bit Z disappears. The other 95 bits survive, including AD, CD and any unknown op code.

```rust
use hickory_proto::Header;

let packet = [0x12u8, 0x34, 0x81, 0xe3, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1];
let h = Header::read(&packet).unwrap();
assert!(h.id == 0x1234 && h.response && h.authentic_data);
assert!(h.queries == 1 && h.response_code == 3);
assert!(h.fits_minimum(packet.len()));
assert!(!h.fits_minimum(16));
assert!(h.emit()[3] == 0xa3);
```

These calls appear in the [example](example/src/main.rt). The header advertises one question. Even a question
for the root name needs five bytes, so the minimum message length is seventeen bytes.

| Evidence | Scope |
|:--|:--|
| Proved | Exact header fields, short-input rejection, emitted bytes and minimum size comparison |
| Proved | Reading and writing clears only Z, writing and reading preserves every field within its wire width |
| Tested | Rust comparison of 131,084 inputs covering every flag word |
| Reviewed by hand | Correspondence of the model to DNS and the Rust header implementation |

## Features

- All four counts and the ID in network order, seven Boolean flags and two four-bit codes.
- A reader that accepts a DNS message prefix and ignores the rest.
- A fixed-size writer and a separate length check for ordinary questions and resource records.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If this compiler is already built, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/hickory-proto-rattle.git
cd hickory-proto-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/dns.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/dns.bin"
```

The build must exit with status 0. The example prints `4660`. Expect `vector_test: 131084 passed, 0 failed`.

## Formal verification

The [wire law](hickory_proto/specs/Laws.antt) describes every twelve-byte prefix, with any suffix.
On a read followed by a write, byte 3 loses its reserved bit. Every other header bit keeps its value.

```mermaid
flowchart LR
    I[96 header bits] --> R[Read]
    R --> F[14 fields]
    F --> W[Write]
    W --> O[95 original bits and Z clear]
```

### What is proved

- [The reader](hickory_proto/src/lib.rt) returns `None` exactly when there are fewer than twelve bytes.
  For longer inputs every field agrees with the [model](hickory_proto/specs/Lib.antt).
- The writer returns the specified twelve bytes. Reading them with any trailing data recovers the same fields
  with both codes reduced modulo 16. The [example](example/src/main.rt) proves the composition for any header.
- The size check returns exactly the comparison with `12 + 5 × queries + 11 × (answers + authorities + additionals)`.

### What the proofs rest on

See [SOUNDNESS.md](SOUNDNESS.md) for the bit numbering, code widths, standard and Rust comparisons,
machine assumptions and proof limits. A proof about the model cannot establish that the standard was
interpreted correctly or that Rust behaves identically on every input.

### What it took

The [library](hickory_proto) has 64 implementation lines, 25 contract lines, 55 model lines and 17 proof lines.
These counts exclude blank lines, comments, examples and test drivers.

## Design

The first two bytes identify the exchange. The next two hold flags and codes. Four pairs of bytes follow.
The caller decides whether to apply the size check after reading these counts.

```mermaid
flowchart TD
    Packet --> Length{At least 12 bytes}
    Length -->|No| None
    Length -->|Yes| Fields[Read ID and counts]
    Fields --> Flags[Decode flags and discard Z]
    Flags --> Header
    Header --> Writer[Emit twelve bytes]
    Header --> Guard[Compare minimum with packet length]
```

## API

| Method | Result |
|:--|:--|
| `Header::read(&[u8])` | `Option<Header>` from bytes at the start of a DNS message |
| `h.emit()` | `[u8; 12]` with Z clear and the low four bits of each code |
| `h.fits_minimum(packet_len)` | `bool` for a necessary length check, including the header |

Use `//hickory_proto:hickory_proto` in this repository. The fields are public.
Rust's nested metadata and counts become a flat structure. `response` is true for a response.
Codes are numeric. The length check is an addition to the Rust header API.

## What is missing

No questions or records are decoded. There is no name compression, EDNS extension, DNSSEC validation,
transport framing, resolver or server. A successful read does not mean the message is valid.
The size formula assumes ordinary question and record layouts.

Other Rattle implementations include
[dns_wire](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/dns_wire),
[PraxisGrove/rattle-dns](https://github.com/PraxisGrove/rattle-dns/tree/b7c594f24687b398bfcbade5db8c99a76e292031)
and [safdafang/rattle-dns](https://github.com/safdafang/rattle-dns/tree/a9a72e0f64651854e1a7357e10a11a995025f038).
Each describes its own API and proof scope.

## AI skill

[The skill](skills/hickory-proto-rattle/SKILL.md) covers integration, byte boundaries and use of the contracts.
A [plugin manifest](.claude-plugin/plugin.json) is included.

## Layout

| Directory | Role |
|:--|:--|
| [hickory_proto/src](hickory_proto/src) | Header, methods and contracts |
| [hickory_proto/specs](hickory_proto/specs) | Wire model, count formula and laws |
| [hickory_proto/proofs](hickory_proto/proofs) | Rules for checking the implementation |
| [tests](tests) | Rust reference and Rattle driver |
| [bench](bench) | Shared timing loop |

## Tests

The [Rust generator](tests/oracle/src/main.rs) uses `hickory-proto 0.26.4` to decode 131,084 inputs.
All 65,536 flag words appear with and without trailing data. The ID and each count also range over all
16-bit values in these cases. The remaining twelve inputs cover every short length.

The [driver](tests/vector_test/src/main.rs) checks rejection, every decoded field and the bytes written by
both implementations. Separate assertions exercise code truncation and the size check at and around the boundary.

### Planted bugs

All twelve changes left open return goals on the affected method during `bazel build //hickory_proto`.
The original and restored builds passed.

| Method | Deliberate changes |
|:--|:--|
| Read | Reject length 12, swap the ID bytes, return the answer count for authorities |
| Read flags | Move the QR threshold to 127, use AA for TC, use Z for AD, lose one response code bit |
| Emit | Lose one op code bit, use TC for RD, reverse the additional count bytes |
| Minimum size | Use ten bytes per record, reject exact fits |

## Benchmarks

Best of nine runs of one million operations on an Intel Xeon 2.20 GHz Linux guest.
Each cell reports nanoseconds per read / write, rounded to two decimals. Both Rust builds used Rust 1.97.1.

| Header | Rattle | Rust LTO | Rust LTO + AVX2 |
|:--|--:|--:|--:|
| Query | 11.51 / 8.39 | 13.37 / 63.31 | 12.86 / 61.37 |
| Response | 11.50 / 8.34 | 13.37 / 63.45 | 13.20 / 62.99 |
| All bits set | 12.29 / 10.32 | 17.93 / 93.30 | 12.79 / 61.87 |

Rattle took less time in these runs. The Rust convenience writer returns an allocated vector through Hickory's
general encoder. The Rattle writer returns a fixed array. The measurements include that difference and can vary
with machine load. The [timing loop](bench/src/times.rs) prints picoseconds per operation.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Should a reader reject Z?** Senders must clear it. Hickory ignores it on input. If your policy rejects
a set Z, check the original fourth byte before discarding it.

**Does a set AD bit authenticate an answer?** No. The header exposes the sender's claim. Trust and validation
require separate checks.

## Security

Treat counts as untrusted and avoid reserving memory from them alone.
The [security policy](SECURITY.md) covers the RustSec advisories and private reporting.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Include a synthetic input and the full build result.

## License and credits

[GPL-3.0-only](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for standards, source references and licenses.
