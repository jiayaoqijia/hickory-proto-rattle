// Copyright 2026 The hickory-proto-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use hickory_proto::Header;
mod times;

fn read(xs: &[u8]) -> Header { Header::read(xs).unwrap() }
fn emit(h: Header) -> [u8; 12] { h.emit() }

fn main() { times::all(); }
