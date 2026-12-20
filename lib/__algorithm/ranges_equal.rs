//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_equal.h

use crate::lib::__algorithm::equal::__equal_impl;
use crate::lib::__algorithm::unwrap_range::{__Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8c377};
use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::equal_to;
use crate::lib::__ranges::access::{begin, end};
use crate::lib::__ranges::size::size;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::span::__Cr_span_af3c9;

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
        __range2: __Cr_span_af3c9<u8, *const u8>,
        __pred: equal_to,
        __proj1: identity,
        __proj2: identity,
    ) -> bool {
        if size.call_const_u8_4(__range1) != size.call_span_const_u8_ref(__range2) {
            return false;
        }
        let mut parts = __Cr___unwrap_range_T_T_35_8c377::<*const u8>(
            begin.call_const_u8_4(__range1),
            end.call_const_u8_4(__range1),
        );
        let ufirst1 = __Cr_get_T_610_8d36b::<*const u8, *const u8>(&raw mut parts);
        let ulast1 = __Cr_get_T_610_04e97::<*const u8, *const u8>(&raw mut parts);
        let mut parts_2 = __Cr___unwrap_range_T_T_35_4158b::<*const u8>(
            begin.call_span_const_u8_ref(__range2),
            end.call_span_const_u8_ref(__range2),
        );
        let ufirst2 = __Cr_get_T_610_8d36b::<*const u8, *const u8>(&raw mut parts_2);
        let ulast2 = __Cr_get_T_610_04e97::<*const u8, *const u8>(&raw mut parts_2);
        __equal_impl::<u8, equal_to, identity>(*ufirst1, *ulast1, *ufirst2, *ulast2, __pred, __proj1, __proj2)
    }
}

pub const equal: __equal = __equal { _empty: 0 };
