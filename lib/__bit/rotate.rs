//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/rotate.h

#[inline]
pub unsafe fn rotr_u32(__t: u32, __cnt: i32) -> u32 {
    let n: i32 = 32;
    let r: i32 = __cnt % n;
    if r == 0 {
        return __t;
    }
    if r > 0 {
        return __t.wrapping_shr(r as u32) | __t.wrapping_shl(n.wrapping_sub(r) as u32);
    }
    __t.wrapping_shl(r.wrapping_neg() as u32) | __t.wrapping_shr(n.wrapping_add(r) as u32)
}

#[inline]
pub unsafe fn rotr_usize(__t: usize, __cnt: i32) -> usize {
    let n: i32 = 64;
    let r: i32 = __cnt % n;
    if r == 0 {
        return __t;
    }
    if r > 0 {
        return __t.wrapping_shr(r as u32) | __t.wrapping_shl(n.wrapping_sub(r) as u32);
    }
    __t.wrapping_shl(r.wrapping_neg() as u32) | __t.wrapping_shr(n.wrapping_add(r) as u32)
}
