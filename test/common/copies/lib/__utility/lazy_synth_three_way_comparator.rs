//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__utility::default_three_way_comparator::__Cr___default_three_way_comparator_958c5;
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_compare_result, __lazy_synth_three_way_comparator_less_vector_u16_vector_u16,
};
use crate::lib::__vector::vector::vector_u16;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{Expectation, Expectation_Less};

impl __lazy_compare_result<Expectation_Less, Expectation> {
    #[inline]
    pub unsafe fn __Cr___less_const_5d680(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_4af5d(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_synth_three_way_comparator_less_vector_u16_vector_u16 {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_vector_u16_ref(__lhs: *const vector_u16, __rhs: *const vector_u16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __Cr___default_three_way_comparator_958c5::<vector_u16, vector_u16>::call_vector_u16_ref(__lhs, __rhs),
        )
    }
}
