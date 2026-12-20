//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::less;
use crate::lib::__utility::lazy_synth_three_way_comparator::__eager_compare_result;
use crate::lib::string::string;
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__utility::default_three_way_comparator::__default_three_way_comparator_i8_array_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_1654 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut WrapperTypeInfo,
    pub __rhs_: *const *mut WrapperTypeInfo,
}

impl __lazy_compare_result_less_1654 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut WrapperTypeInfo,
        __rhs: *const *mut WrapperTypeInfo,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }

    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_a4e8(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_a4e8(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_c1cf {
    pub __comp_: *const less,
}

impl __lazy_synth_three_way_comparator_less_c1cf {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut WrapperTypeInfo,
        __rhs: *const *mut WrapperTypeInfo,
    ) -> __lazy_compare_result_less_1654 {
        __lazy_compare_result_less_1654::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i8_array_string {
    pub _empty: u8,
}

impl __lazy_synth_three_way_comparator_less_i8_array_string {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 17], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_i8_array_string::call(__lhs, __rhs))
    }
}
