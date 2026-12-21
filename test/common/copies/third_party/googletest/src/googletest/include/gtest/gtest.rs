// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest.h

use std::ptr;
use crate::lib::optional::{nullopt_t, optional_2};
use crate::lib::string::string;
use crate::src::base::platform::time::TimeDelta;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EqHelper, FactoryImpl, FactoryImplVtable, Test, cmp_helper_eq_failure_2, cmp_helper_eq_failure_4,
    cmp_helper_eq_failure_5, cmp_helper_eq_failure_6, cmp_helper_op_failure, cmp_helper_op_failure_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparison, UniversalPrinterNulloptT, format_for_comparison_failure_message,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::TestFactoryBase;
use crate::third_party::googletest::src::googletest::src::gtest::{
    CheckForInstantiationsClosure, InsertSyntheticTestCaseClosure, eq_failure,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::assertion_success;
use rt::{Place as _, Ptr, Text as _};

/// Separate the error generating code from the code path to reduce the stack
/// frame size of cmp_helper_eq. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn cmp_helper_eq_failure(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<nullopt_t>,
    rhs: Ptr<optional_2<f64>>,
) {
    rt::object!(
        string,
        t = format_for_comparison_failure_message::<
            nullopt_t,
            Ptr<optional_2<f64>>,
            FormatForComparison,
            UniversalPrinterNulloptT,
        >(lhs, rhs)
    );
    rt::object!(string, t_2 = gtest_printers::format_for_comparison_failure_message(rhs, *lhs));
    eq_failure(ret, lhs_expression, rhs_expression, t, t_2, false);
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn cmp_helper_eq_bool(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<bool>,
    rhs: Ptr<bool>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f64_f64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<f64>,
    rhs: Ptr<f64>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_f64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<f64>,
    rhs: Ptr<i32>,
) {
    if *lhs == *rhs as f64 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_f64(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<f64>,
    rhs: Ptr<usize>,
) {
    if *lhs == *rhs as f64 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<f32>,
    rhs: Ptr<f32>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<i8>,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<i32>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize_i32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<i32>,
    rhs: Ptr<isize>,
) {
    if *lhs as isize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_isize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<isize>,
    rhs: Ptr<i32>,
) {
    if *lhs == *rhs as isize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize_isize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<isize>,
    rhs: Ptr<isize>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_u32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<u32>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_u32(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<u32>,
    rhs: Ptr<usize>,
) {
    if *lhs as usize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f64_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<usize>,
    rhs: Ptr<f64>,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<usize>,
    rhs: Ptr<u32>,
) {
    if *lhs == *rhs as usize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_usize(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<usize>,
    rhs: Ptr<usize>,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_time_delta(
    ret: Ptr<AssertionResult>,
    lhs_expression: Ptr<i8>,
    rhs_expression: Ptr<i8>,
    lhs: Ptr<TimeDelta>,
    rhs: Ptr<TimeDelta>,
) {
    if (*lhs).eq(*rhs) {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn compare_u32(
        ret: Ptr<AssertionResult>,
        lhs_expression: Ptr<i8>,
        rhs_expression: Ptr<i8>,
        lhs: Ptr<u32>,
        rhs: Ptr<u32>,
    ) {
        cmp_helper_eq_u32_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn cmp_helper_ne_some_object(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<Ptr<SomeObject>>,
    val2: Ptr<Ptr<SomeObject>>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_ptr_ptr(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

pub unsafe fn cmp_helper_ne_isize(
    ret: Ptr<AssertionResult>,
    expr1: Ptr<i8>,
    expr2: Ptr<i8>,
    val1: Ptr<isize>,
    val2: Ptr<i32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".p());
    }
}

impl FactoryImpl<InsertSyntheticTestCaseClosure> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE));
        self.factory.destroy();
        TestFactoryBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(f: Ptr<InsertSyntheticTestCaseClosure>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), factory: InsertSyntheticTestCaseClosure::new_move(f) };
        this.vptr = Ptr::new(rt::table!(FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> { self.factory.call().cast() }
}

impl FactoryImpl<CheckForInstantiationsClosure> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE));
        self.factory.destroy();
        TestFactoryBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(f: Ptr<CheckForInstantiationsClosure>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), factory: CheckForInstantiationsClosure::new_move(f) };
        this.vptr = Ptr::new(rt::table!(FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> { self.factory.call().cast() }
}

pub static FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<InsertSyntheticTestCaseClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FactoryImplVtable::<InsertSyntheticTestCaseClosure> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
    },
},));

pub static FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<CheckForInstantiationsClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FactoryImplVtable::<CheckForInstantiationsClosure> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
    },
},));
