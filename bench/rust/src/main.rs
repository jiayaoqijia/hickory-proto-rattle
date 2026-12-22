// Copyright 2026 The hickory-proto-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use hickory_proto::op::Header;
use hickory_proto::serialize::binary::{BinDecodable, BinEncodable};
#[path = "../../src/times.rs"]
mod times;

fn read(xs: &[u8]) -> Header { Header::from_bytes(xs).unwrap() }
fn emit(h: Header) -> Vec<u8> { h.to_bytes().unwrap() }

fn main() { times::all(); }
