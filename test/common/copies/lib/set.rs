// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::__tree::{__tree_Expectation_Less_709c, __tree_const_iterator_Expectation_9f63};
use crate::lib::__utility::pair::pair;
use crate::lib::set::set_Expectation_Less;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;

impl set_Expectation_Less {
    #[inline]
    pub unsafe fn __Cr_dtor_8eeb6(this: *mut Self) {
        __tree_Expectation_Less_709c::__Cr_dtor_2d064(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn insert_Expectation_ref(
        this: *mut Self,
        __v: *const Expectation,
    ) -> pair<__tree_const_iterator_Expectation_9f63, bool> {
        pair::<__tree_const_iterator_Expectation_9f63, bool>::__Cr_new_T_185_989d9(
            __tree_Expectation_Less_709c::__emplace_unique_Expectation_ref(&raw mut (*this).__tree_, __v),
        )
    }
}
