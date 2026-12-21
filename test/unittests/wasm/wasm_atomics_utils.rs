// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-atomics-utils.h

use rt::{Place as _, Ptr, Text as _};

pub unsafe fn add_u8(a: u8, b: u8) -> u8 { a.wrapping_add(b) }

pub unsafe fn add_u32(a: u32, b: u32) -> u32 { a.wrapping_add(b) }

pub unsafe fn add_usize(a: usize, b: usize) -> usize { a.wrapping_add(b) }

pub unsafe fn add_u16(a: u16, b: u16) -> u16 { a.wrapping_add(b) }

pub unsafe fn sub_u8(a: u8, b: u8) -> u8 { a.wrapping_sub(b) }

pub unsafe fn sub_u32(a: u32, b: u32) -> u32 { a.wrapping_sub(b) }

pub unsafe fn sub_usize(a: usize, b: usize) -> usize { a.wrapping_sub(b) }

pub unsafe fn sub_u16(a: u16, b: u16) -> u16 { a.wrapping_sub(b) }

pub unsafe fn and_u8(a: u8, b: u8) -> u8 { a & b }

pub unsafe fn and_u32(a: u32, b: u32) -> u32 { a & b }

pub unsafe fn and_usize(a: usize, b: usize) -> usize { a & b }

pub unsafe fn and_u16(a: u16, b: u16) -> u16 { a & b }

pub unsafe fn or_u8(a: u8, b: u8) -> u8 { a | b }

pub unsafe fn or_u32(a: u32, b: u32) -> u32 { a | b }

pub unsafe fn or_usize(a: usize, b: usize) -> usize { a | b }

pub unsafe fn or_u16(a: u16, b: u16) -> u16 { a | b }

pub unsafe fn xor_u8(a: u8, b: u8) -> u8 { a ^ b }

pub unsafe fn xor_u32(a: u32, b: u32) -> u32 { a ^ b }

pub unsafe fn xor_usize(a: usize, b: usize) -> usize { a ^ b }

pub unsafe fn xor_u16(a: u16, b: u16) -> u16 { a ^ b }

pub unsafe fn exchange_u8(a: u8, b: u8) -> u8 { b }

pub unsafe fn exchange_u32(a: u32, b: u32) -> u32 { b }

pub unsafe fn exchange_usize(a: usize, b: usize) -> usize { b }

pub unsafe fn exchange_u16(a: u16, b: u16) -> u16 { b }

pub unsafe fn compare_exchange_u8(initial: u8, a: u8, b: u8) -> u8 {
    if initial == a {
        return b;
    }
    a
}

pub unsafe fn compare_exchange_u32(initial: u32, a: u32, b: u32) -> u32 {
    if initial == a {
        return b;
    }
    a
}

pub unsafe fn compare_exchange_usize(initial: usize, a: usize, b: usize) -> usize {
    if initial == a {
        return b;
    }
    a
}

pub unsafe fn compare_exchange_u16(initial: u16, a: u16, b: u16) -> u16 {
    if initial == a {
        return b;
    }
    a
}
