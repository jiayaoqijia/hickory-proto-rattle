// Copyright 2026 The hickory-proto-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use hickory_proto::op::{Header, MessageType};
use hickory_proto::serialize::binary::{BinDecodable, BinEncodable};

fn sample(out: &mut Vec<u8>, input: &[u8]) {
    out.push(input.len().try_into().unwrap());
    out.extend(input);
    match Header::from_bytes(input) {
        Err(_) => out.push(0),
        Ok(h) => {
            out.push(1);
            out.extend(h.id.to_le_bytes());
            out.extend([
                (h.message_type == MessageType::Response) as u8, h.op_code.into(),
                h.authoritative as u8, h.truncation as u8, h.recursion_desired as u8,
                h.recursion_available as u8, h.authentic_data as u8, h.checking_disabled as u8,
                h.response_code.low(),
            ]);
            for n in [h.counts.queries, h.counts.answers, h.counts.authorities, h.counts.additionals] {
                out.extend(n.to_le_bytes());
            }
            out.extend(h.to_bytes().unwrap());
        }
    }
}

fn main() {
    let mut out = Vec::new();
    for n in 0..12 {
        sample(&mut out, &[0xff; 12][..n]);
    }
    // Each column is a permutation of all u16 values. Vary the body separately.
    for flags in 0..=u16::MAX {
        let mut bytes = Vec::new();
        for word in [
            flags ^ 0x8932, flags, flags.rotate_left(9), flags.wrapping_add(257),
            !flags, flags.wrapping_mul(7),
        ] {
            bytes.extend(word.to_be_bytes());
        }
        sample(&mut out, &bytes);
        for i in 0..=flags % 17 {
            bytes.push((flags as u8).wrapping_add(i as u8));
        }
        sample(&mut out, &bytes);
    }
    std::fs::write(std::env::args_os().nth(1).unwrap(), out).unwrap();
}
