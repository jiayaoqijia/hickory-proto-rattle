# Scope of the proof

## From the wire to the model

The public methods in [the library](hickory_proto/src/lib.rt) are total on x86-64 Linux.
They have no caller preconditions. The ghost model records each of the fourteen public fields separately.
A header's equality in [the specification](hickory_proto/specs/Lib.antt) therefore includes every field.

The specification operates on lists of natural numbers representing octets. The checked contracts connect
those lists to actual byte slices and arrays. The following comparison with
[RFC 1035 §4.1.1](https://www.rfc-editor.org/rfc/rfc1035#section-4.1.1) and
[RFC 4035 §3.2](https://www.rfc-editor.org/rfc/rfc4035#section-3.2) is a human review.
Offsets start at zero and bits within each byte are numbered from the least significant bit.

| Offset | Meaning in the model |
|:--|:--|
| 0–1 | ID, high byte first |
| 2 | QR at bit 7, op code at bits 6–3, AA at 2, TC at 1, RD at 0 |
| 3 | RA at bit 7, reserved Z at 6, AD at 5, CD at 4, low response code at bits 3–0 |
| 4, 6, 8, 10 | Question, answer, authority and additional counts, each two bytes in network order |

A read returns `None` exactly below twelve bytes. On success it reads these positions and ignores later bytes.
The ID and counts follow the equation `high × 256 + low`. Each named flag is a Boolean. The model extracts
a bit by division by its weight followed by a remainder modulo two. The numeric codes occupy four bits each.

## Two directions

- [The encoder](hickory_proto/src/lib.rt) promises the exact array in `emit` and promises that reading that array
  recovers the normalized header. The normalization keeps every field except that each code is reduced modulo 16.
  The [example](example/src/main.rt) checks this composition using the public functions on an arbitrary header.
- [The readback law](hickory_proto/specs/Laws.antt) extends this to every suffix after the emitted bytes.
  The law is mathematical. The machine types bound IDs and counts to 16 bits in the actual implementation.
- In the reverse direction, `clear_reserved` in the same file considers twelve arbitrary octets and any suffix.
  Re-encoding the decoded fields returns the header bytes with byte 3 replaced by
  `128 × floor(byte / 128) + byte mod 64`. This preserves RA, AD, CD and the response code and clears only Z.
  The body is outside the emitted array. The specification uses an empty list for a failed rewrite in this lemma.

## Rust reference

The comparison uses Hickory's
[Header](https://github.com/hickory-dns/hickory-dns/blob/12fd043e6b3a7d56c5a53170ed0e7c6517cb96aa/crates/proto/src/op/header.rs)
through `BinDecodable::from_bytes` and `BinEncodable::to_bytes`. Hickory accepts unrecognized wire op codes
as numeric unknowns. It ignores Z on input, despite the protocol rule that senders set Z to zero.
This library mirrors that behavior. It cannot recover a received Z bit after decoding.

Here metadata and counts sit in one flat structure. The query/response enum becomes a Boolean and both codes
become numeric. Comparisons cover values decoded from wire bytes. For invented out-of-range code values the
modulo convention is this library's choice. There is no equivalence theorem about Rust, its errors or its enums.

## Size check

The checked equality for `fits_minimum` is a comparison between the supplied length and

```text
12 + 5 × queries + 11 × (answers + authorities + additionals)
```

By [RFC 1035 §§4.1.2–4.1.3](https://www.rfc-editor.org/rfc/rfc1035#section-4.1.2), an ordinary question needs
at least a one-byte root name plus four bytes for type and class. An ordinary resource record needs a name
and ten fixed bytes even when its data is empty. This explains the formula. The proof establishes the arithmetic,
including absence of machine overflow. It does not formalize the grammar of complete messages.
Special operations with other section formats are outside this interpretation.

## Trust and limits

The result depends on the compiler and AnTT checker, the library contracts, build inputs and the assumptions in the
[Rattle threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
The proof assumes sufficient resources. Timing and allocation bounds are outside its scope.
The test generator, test driver, example I/O and timing loops supply experimental evidence only.
There is no claim about complete messages, record semantics, sender authenticity or security of an application.
This library is unaudited research software.
