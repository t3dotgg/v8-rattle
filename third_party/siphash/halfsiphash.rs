//
// SipHash reference C implementation
//
// Copyright (c) 2016 Jean-Philippe Aumasson <jeanphilippe.aumasson@gmail.com>
//
// To the extent possible under law, the author(s) have dedicated all
// copyright and related and neighboring rights to this software to the public
// domain worldwide. This software is distributed without any warranty.
//
// You should have received a copy of the CC0 Public Domain Dedication along
// with this software. If not, see
// <http://creativecommons.org/publicdomain/zero/1.0/>.
//
// From third_party/siphash/halfsiphash.cc

/// Simplified half-siphash-2-4 implementation for 4 byte input.
pub unsafe fn halfsiphash(value: u32, seed: usize) -> u32 {
    let mut v0: u32 = 0;
    let mut v1: u32 = 0;
    let mut v2: u32 = 0x6c796765;
    let mut v3: u32 = 0x74656462;
    let mut k = rt::room!([u32; 2]);
    (&raw mut k as *mut usize).write_unaligned(seed);
    let mut b: u32 = 4 << 24;
    v3 ^= k[1];
    v2 ^= k[0];
    v1 ^= k[1];
    v0 ^= k[0];
    v3 ^= value;
    // 2 c-rounds
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 ^= value;
    v3 ^= b;
    // 2 c-rounds
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 ^= b;
    v2 ^= 0xff;
    // 4 d-rounds
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    v0 = v0.wrapping_add(v1);
    v1 = (v1 << 5) | v1.wrapping_shr((32i32 - 5) as u32);
    v1 ^= v0;
    v0 = (v0 << 16) | v0.wrapping_shr((32i32 - 16) as u32);
    v2 = v2.wrapping_add(v3);
    v3 = (v3 << 8) | v3.wrapping_shr((32i32 - 8) as u32);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = (v3 << 7) | v3.wrapping_shr((32i32 - 7) as u32);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = (v1 << 13) | v1.wrapping_shr((32i32 - 13) as u32);
    v1 ^= v2;
    v2 = (v2 << 16) | v2.wrapping_shr((32i32 - 16) as u32);
    b = v1 ^ v3;
    b
}
