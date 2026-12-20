//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h

use crate::lib::__utility::default_three_way_comparator::__Cr___default_three_way_comparator_51a15;

impl __Cr___default_three_way_comparator_51a15<f32> {
    #[inline]
    pub unsafe fn call_f32(__lhs: f32, __rhs: f32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<i64> {
    #[inline]
    pub unsafe fn call_i64(__lhs: i64, __rhs: i64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<i16> {
    #[inline]
    pub unsafe fn call_i16(__lhs: i16, __rhs: i16) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<i8> {
    #[inline]
    pub unsafe fn call(__lhs: i8, __rhs: i8) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<u64> {
    #[inline]
    pub unsafe fn call_u64(__lhs: u64, __rhs: u64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}
