// Copyright 2026 The hickory-proto-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use hickory_proto::Header;

fn word(input: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([input[i], input[i + 1]])
}

fn check(h: Header, expected: &[u8]) {
    assert!(h.id == word(expected, 0));
    assert!(h.response == (expected[2] == 1));
    assert!(h.op_code == expected[3]);
    assert!(h.authoritative == (expected[4] == 1));
    assert!(h.truncation == (expected[5] == 1));
    assert!(h.recursion_desired == (expected[6] == 1));
    assert!(h.recursion_available == (expected[7] == 1));
    assert!(h.authentic_data == (expected[8] == 1));
    assert!(h.checking_disabled == (expected[9] == 1));
    assert!(h.response_code == expected[10]);
    assert!(h.queries == word(expected, 11));
    assert!(h.answers == word(expected, 13));
    assert!(h.authorities == word(expected, 15));
    assert!(h.additionals == word(expected, 17));
}

fn main() {
    let file = std::env::args().nth(1).unwrap();
    let data = std::fs::read(&file).unwrap();
    let mut count = 0;
    let mut pos = 0;
    while pos < data.len() {
        let n = data[pos] as usize;
        pos += 1;
        let result = Header::read(&data[pos..pos + n]);
        pos += n;
        let success = data[pos];
        pos += 1;
        if success == 0 {
            assert!(result.is_none());
        } else {
            let mut h = result.unwrap();
            let expected = &data[pos..pos + 19];
            check(h, expected);
            let wire = h.emit();
            assert!(&wire[..] == &data[pos + 19..pos + 31]);
            check(Header::read(&wire).unwrap(), expected);
            // Arbitrary high nibbles of the code fields cannot affect the wire.
            h.op_code += 240;
            h.response_code += 240;
            assert!(h.emit() == wire);
            let size = 12 + 5 * h.queries as usize + 11 * h.answers as usize
                + 11 * h.authorities as usize + 11 * h.additionals as usize;
            assert!(!h.fits_minimum(size - 1));
            assert!(h.fits_minimum(size));
            assert!(h.fits_minimum(usize::MAX));
            pos += 31;
        }
        count += 1;
    }
    let all = Header::read(&[255; 12]).unwrap();
    assert!(all.fits_minimum(2490342));
    assert!(!all.fits_minimum(2490341));
    assert!(count == 131084);
    println!("vector_test: {} passed, 0 failed", count);
}
