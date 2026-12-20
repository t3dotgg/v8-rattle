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
use crate::lib::optional::{nullopt_t, optional};
use crate::lib::string::string;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::format_for_comparison_failure_message_f64;
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EqHelper, FactoryImpl, FactoryImplVtable, Test, cmp_helper_eq_failure_4, cmp_helper_eq_failure_5,
    cmp_helper_eq_failure_6, cmp_helper_op_failure, cmp_helper_op_failure_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinterNulloptT, format_for_comparison_failure_message_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::TestFactoryBase;
use crate::third_party::googletest::src::googletest::src::gtest::{
    CheckForInstantiationsClosure, InsertSyntheticTestCaseClosure, eq_failure,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::assertion_success;

/// Separate the error generating code from the code path to reduce the stack
/// frame size of cmp_helper_eq. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn cmp_helper_eq_failure(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const optional<f64>,
) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        format_for_comparison_failure_message_2::<_, _, UniversalPrinterNulloptT>(t.p(), lhs, rhs);
        eq_failure(
            ret,
            lhs_expression,
            rhs_expression,
            t.live(),
            {
                format_for_comparison_failure_message_f64(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn cmp_helper_eq_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const bool,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f64_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const f64,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const i32,
) {
    if *lhs == *rhs as f64 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const usize,
) {
    if *lhs == *rhs as f64 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_5(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f32,
    rhs: *const f32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    gtest::cmp_helper_eq_failure(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    if *lhs == *rhs as i32 {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const isize,
) {
    if *lhs as isize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_i32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const i32,
) {
    if *lhs == *rhs as isize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_isize_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const isize,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const usize,
) {
    if *lhs as usize == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_f64_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_6(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_u32_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u32,
) {
    if *lhs == *rhs as usize {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn cmp_helper_eq_usize_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const usize,
) {
    if *lhs == *rhs {
        assertion_success(ret);
        return;
    }
    cmp_helper_eq_failure_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn compare_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u32,
    ) {
        cmp_helper_eq_u32_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn cmp_helper_ne_some_object(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut SomeObject,
    val2: *const *mut SomeObject,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure_2(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn cmp_helper_ne_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as isize {
        assertion_success(ret);
    } else {
        cmp_helper_op_failure(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

impl FactoryImpl<InsertSyntheticTestCaseClosure> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE);
        InsertSyntheticTestCaseClosure::destroy(&raw mut (*this).factory);
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn new(f: *mut InsertSyntheticTestCaseClosure) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), factory: InsertSyntheticTestCaseClosure::new_move(f) };
        this.base.vptr = rt::table!(FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn create_test(this: *mut Self) -> *mut Test {
        InsertSyntheticTestCaseClosure::call(&raw const (*this).factory) as *mut Test
    }
}

impl FactoryImpl<CheckForInstantiationsClosure> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE);
        CheckForInstantiationsClosure::destroy(&raw mut (*this).factory);
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn new(f: *mut CheckForInstantiationsClosure) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), factory: CheckForInstantiationsClosure::new_move(f) };
        this.base.vptr = rt::table!(FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn create_test(this: *mut Self) -> *mut Test {
        CheckForInstantiationsClosure::call(&raw const (*this).factory) as *mut Test
    }
}

pub static FACTORY_IMPL_INSERT_SYNTHETIC_TEST_CASE_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<InsertSyntheticTestCaseClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FactoryImplVtable::<InsertSyntheticTestCaseClosure> {
        destroy: FactoryImpl::<InsertSyntheticTestCaseClosure>::destroy,
        delete: |p0| unsafe {
            FactoryImpl::<InsertSyntheticTestCaseClosure>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: FactoryImpl::<InsertSyntheticTestCaseClosure>::create_test,
    },
},));

pub static FACTORY_IMPL_CHECK_FOR_INSTANTIATIONS_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<FactoryImplVtable<CheckForInstantiationsClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FactoryImplVtable::<CheckForInstantiationsClosure> {
        destroy: FactoryImpl::<CheckForInstantiationsClosure>::destroy,
        delete: |p0| unsafe {
            FactoryImpl::<CheckForInstantiationsClosure>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: FactoryImpl::<CheckForInstantiationsClosure>::create_test,
    },
},));
