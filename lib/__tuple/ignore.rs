//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tuple/ignore.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ignore_type {
    pub _empty: u8,
}

impl __ignore_type {
    #[inline]
    pub unsafe fn op_assign<_Tp: Copy>(this: *const Self, p1: *const _Tp) -> *const Self { this }
}

pub const ignore: __ignore_type = __ignore_type { _empty: 0 };

pub static ignore_: rt::Const<__ignore_type> = rt::Const::new(ignore);
