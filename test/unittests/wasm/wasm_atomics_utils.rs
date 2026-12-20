// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-atomics-utils.h

pub unsafe fn Add_u8(a: u8, b: u8) -> u8 { a.wrapping_add(b) }

pub unsafe fn Add_u32(a: u32, b: u32) -> u32 { a.wrapping_add(b) }

pub unsafe fn Add_usize(a: usize, b: usize) -> usize { a.wrapping_add(b) }

pub unsafe fn Add_u16(a: u16, b: u16) -> u16 { a.wrapping_add(b) }

pub unsafe fn Sub_u8(a: u8, b: u8) -> u8 { a.wrapping_sub(b) }

pub unsafe fn Sub_u32(a: u32, b: u32) -> u32 { a.wrapping_sub(b) }

pub unsafe fn Sub_usize(a: usize, b: usize) -> usize { a.wrapping_sub(b) }

pub unsafe fn Sub_u16(a: u16, b: u16) -> u16 { a.wrapping_sub(b) }

pub unsafe fn And_u8(a: u8, b: u8) -> u8 { a & b }

pub unsafe fn And_u32(a: u32, b: u32) -> u32 { a & b }

pub unsafe fn And_usize(a: usize, b: usize) -> usize { a & b }

pub unsafe fn And_u16(a: u16, b: u16) -> u16 { a & b }

pub unsafe fn Or_u8(a: u8, b: u8) -> u8 { a | b }

pub unsafe fn Or_u32(a: u32, b: u32) -> u32 { a | b }

pub unsafe fn Or_usize(a: usize, b: usize) -> usize { a | b }

pub unsafe fn Or_u16(a: u16, b: u16) -> u16 { a | b }

pub unsafe fn Xor_u8(a: u8, b: u8) -> u8 { a ^ b }

pub unsafe fn Xor_u32(a: u32, b: u32) -> u32 { a ^ b }

pub unsafe fn Xor_usize(a: usize, b: usize) -> usize { a ^ b }

pub unsafe fn Xor_u16(a: u16, b: u16) -> u16 { a ^ b }

pub unsafe fn Exchange_u8(a: u8, b: u8) -> u8 { b }

pub unsafe fn Exchange_u32(a: u32, b: u32) -> u32 { b }

pub unsafe fn Exchange_usize(a: usize, b: usize) -> usize { b }

pub unsafe fn Exchange_u16(a: u16, b: u16) -> u16 { b }

pub unsafe fn CompareExchange_u8(initial: u8, a: u8, b: u8) -> u8 {
    if initial == a {
        return b;
    }
    a
}

pub unsafe fn CompareExchange_u32(initial: u32, a: u32, b: u32) -> u32 {
    if initial == a {
        return b;
    }
    a
}

pub unsafe fn CompareExchange_usize(initial: usize, a: usize, b: usize) -> usize {
    if initial == a {
        return b;
    }
    a
}

pub unsafe fn CompareExchange_u16(initial: u16, a: u16, b: u16) -> u16 {
    if initial == a {
        return b;
    }
    a
}
