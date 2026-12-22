# Sources and licenses

This project's implementation, proofs, tests and documentation use [GPL-3.0-only](LICENSE).

- [RFC 1035 sections 4.1.1–4.1.3](https://www.rfc-editor.org/rfc/rfc1035#section-4.1.1),
  [RFC 4035](https://www.rfc-editor.org/rfc/rfc4035#section-3.2) and the
  [IANA registry](https://www.iana.org/assignments/dns-parameters/dns-parameters.xhtml) inform the wire format.
- [hickory-proto 0.26.4](https://github.com/hickory-dns/hickory-dns/tree/12fd043e6b3a7d56c5a53170ed0e7c6517cb96aa/crates/proto)
  provides the reference interface and the Rust implementation used in the comparison and benchmark.
  Cargo fetches it under [MIT](licenses/hickory-proto/LICENSE-MIT) or
  [Apache-2.0](licenses/hickory-proto/LICENSE-APACHE). The crate archive has SHA-256
  `927c672dc4fd1e4b7cfcb7b751fe1d5766638080b8d243b78165ef660c2061e7`.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies governed by their own licenses.
