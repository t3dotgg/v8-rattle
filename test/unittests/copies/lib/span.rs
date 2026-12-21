// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort;
use crate::lib::array::array_0_3;
use crate::lib::iterator::{__wrap_iter, sub_wrap_iter};
use crate::lib::memory::to_address;
use crate::lib::ranges::{DATA, SIZE};
use crate::lib::span::span;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use rt::{Place as _, Ptr, Text as _};

impl span<i32> {
    #[inline]
    pub unsafe fn with_first_i32(__first: __wrap_iter<Ptr<i32>>, __last: __wrap_iter<Ptr<i32>>) -> Self {
        let this = Self { __data: to_address(__first), __size: sub_wrap_iter(__last, __first) as usize };
        rt::check!(sub_wrap_iter(__last, __first) >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"span:448: libc++ Hardening assertion __last - __first >= 0 failed: invalid range in span's constructor (iterator, sentinel)\n".as_ptr() as *mut i8));
        this
    }

    #[inline]
    pub unsafe fn from_array_mut_i32(__arr: Ptr<array_0_3<i32, 4>>) -> Self { Self { __data: __arr.data(), __size: 0 } }
}

impl span<u8> {
    #[inline]
    pub unsafe fn from_value_zone_buffer(__r: Ptr<ZoneBuffer>) -> Self {
        Self { __data: DATA.call_zone_buffer(__r), __size: SIZE.call_value_zone_buffer(__r) }
    }
}
