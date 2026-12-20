//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/in_place.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_t {
    pub _empty: u8,
}

pub const in_place: in_place_t = in_place_t { _empty: 0 };
