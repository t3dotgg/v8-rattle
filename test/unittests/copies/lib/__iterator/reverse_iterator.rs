// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter_7f91;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;

impl reverse_iterator<__wrap_iter_7f91> {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_e95fd(self) -> *const shared_ptr<ExpectationBase, *mut ExpectationBase> {
        let mut tmp = self.current;
        __wrap_iter_7f91::__Cr_op_dec_48fad(&raw mut tmp);
        tmp.op_arrow()
    }
}

impl reverse_iterator<*mut NonTrivial_i32> {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_5c557(self) -> *mut NonTrivial_i32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}
