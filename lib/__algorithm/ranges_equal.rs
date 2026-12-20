//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_equal.h

use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::equal_to;
use crate::lib::__ranges::access::{begin, end};
use crate::lib::__ranges::size::size;
use crate::src::copies::lib::__algorithm::unwrap_range::{__unwrap_range_98eb, __unwrap_range_const_u8_ptr_const_u8_ptr};
use crate::src::copies::lib::span::span_const_u8;
use crate::test_::unittests::copies::lib::__algorithm::equal::__equal_impl_1_const_u8_ptr_da96;
use crate::test_::unittests::copies::lib::__utility::pair::{
    get_0_const_u8_ptr_const_u8_ptr, get_1_const_u8_ptr_const_u8_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __equal {
    pub _empty: u8,
}

impl __equal {
    #[inline]
    pub unsafe fn call_u8_array_ref_5aa9(
        self,
        __range1: *const [u8; 4],
        __range2: span_const_u8,
        __pred: equal_to,
        __proj1: identity,
        __proj2: identity,
    ) -> bool {
        if size.call_const_u8_4(__range1) != size.call_span_const_u8_ref(__range2) {
            return false;
        }
        let mut parts =
            __unwrap_range_const_u8_ptr_const_u8_ptr(begin.call_const_u8_4(__range1), end.call_const_u8_4(__range1));
        let ufirst1: *mut *const u8 = get_0_const_u8_ptr_const_u8_ptr(&raw mut parts);
        let ulast1: *mut *const u8 = get_1_const_u8_ptr_const_u8_ptr(&raw mut parts);
        let mut parts_2 =
            __unwrap_range_98eb(begin.call_span_const_u8_ref(__range2), end.call_span_const_u8_ref(__range2));
        let ufirst2: *mut *const u8 = get_0_const_u8_ptr_const_u8_ptr(&raw mut parts_2);
        let ulast2: *mut *const u8 = get_1_const_u8_ptr_const_u8_ptr(&raw mut parts_2);
        __equal_impl_1_const_u8_ptr_da96(*ufirst1, *ulast1, *ufirst2, *ulast2, __pred, __proj1, __proj2)
    }
}

pub const equal: __equal = __equal { _empty: 0 };
