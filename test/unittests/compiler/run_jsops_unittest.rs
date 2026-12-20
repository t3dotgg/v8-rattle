// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsops-unittest.cc

use crate::lib::memory::{
    UniquePtrRunJSOpsTestArrayLiteralTest, UniquePtrRunJSOpsTestBinopAddTest, UniquePtrRunJSOpsTestBinopAndTest,
    UniquePtrRunJSOpsTestBinopDivideTest, UniquePtrRunJSOpsTestBinopEqualTest,
    UniquePtrRunJSOpsTestBinopGreaterThanOrEqualTest, UniquePtrRunJSOpsTestBinopGreaterThanTest,
    UniquePtrRunJSOpsTestBinopInTest, UniquePtrRunJSOpsTestBinopInstanceOfTest,
    UniquePtrRunJSOpsTestBinopLessThanOrEqualTest, UniquePtrRunJSOpsTestBinopLessThanTest,
    UniquePtrRunJSOpsTestBinopModulusTest, UniquePtrRunJSOpsTestBinopMultiplyTest,
    UniquePtrRunJSOpsTestBinopNotEqualTest, UniquePtrRunJSOpsTestBinopOrTest, UniquePtrRunJSOpsTestBinopShiftLeftTest,
    UniquePtrRunJSOpsTestBinopShiftRightLogicalTest, UniquePtrRunJSOpsTestBinopShiftRightTest,
    UniquePtrRunJSOpsTestBinopStrictEqualTest, UniquePtrRunJSOpsTestBinopSubtractTest,
    UniquePtrRunJSOpsTestBinopXorTest, UniquePtrRunJSOpsTestBlockLoadStoreNestedTest,
    UniquePtrRunJSOpsTestBlockLoadStoreTest, UniquePtrRunJSOpsTestClassLiteralTest,
    UniquePtrRunJSOpsTestContextLoadTest, UniquePtrRunJSOpsTestContextStoreTest, UniquePtrRunJSOpsTestGlobalLoadTest,
    UniquePtrRunJSOpsTestGlobalStoreStrictTest, UniquePtrRunJSOpsTestLookupLoadTest,
    UniquePtrRunJSOpsTestLookupStoreTest, UniquePtrRunJSOpsTestObjectLiteralComputedTest,
    UniquePtrRunJSOpsTestObjectLiteralGetterTest, UniquePtrRunJSOpsTestObjectLiteralNonStringTest,
    UniquePtrRunJSOpsTestObjectLiteralPrototypeTest, UniquePtrRunJSOpsTestPropertyKeyedDeleteTest,
    UniquePtrRunJSOpsTestPropertyKeyedLoadTest, UniquePtrRunJSOpsTestPropertyKeyedStoreTest,
    UniquePtrRunJSOpsTestPropertyNamedDeleteTest, UniquePtrRunJSOpsTestPropertyNamedLoadTest,
    UniquePtrRunJSOpsTestPropertyNamedStoreTest, UniquePtrRunJSOpsTestRegExpLiteralTest,
    UniquePtrRunJSOpsTestUnopCountPostTest, UniquePtrRunJSOpsTestUnopCountPreTest, UniquePtrRunJSOpsTestUnopNotTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAddTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a + b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 3.0, 1.0, 2.0);
        FunctionTester::check_call_f64(t, -11.0, -2.0, -9.0);
        FunctionTester::check_call_f64(t, -11.0, -1.5, -9.5);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"AB".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"A".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"A11".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"A".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"12B".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 12.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"38".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"31".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3[object Object]".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                15,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrRunJSOpsTestBinopAddTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopAddTest>,
                    UniquePtrRunJSOpsTestBinopAddTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopAddTest>::new_run_js_ops_test_binop_add_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAddTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_ADD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopAddTestVtable {
            destroy: RunJSOpsTestBinopAddTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopSubtractTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopSubtractTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a - b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 3.0, 4.0, 1.0);
        FunctionTester::check_call_f64(t, 3.0, 4.5, 1.5);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -9.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"0".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 9.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -9.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"9".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_subtract_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopSubtract".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                30,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrRunJSOpsTestBinopSubtractTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopSubtractTest>,
                    UniquePtrRunJSOpsTestBinopSubtractTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopSubtractTest>::new_run_js_ops_test_binop_subtract_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopSubtractTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopSubtractTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopSubtractTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopSubtractTestVtable {
            destroy: RunJSOpsTestBinopSubtractTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopSubtractTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopSubtractTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopMultiplyTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopMultiplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a * b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 6.0, 3.0, 2.0);
        FunctionTester::check_call_f64(t, 4.5, 2.0, 2.25);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.5)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2.25".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_multiply_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopMultiply".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                43,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                43,
            ),
            UniquePtrRunJSOpsTestBinopMultiplyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopMultiplyTest>,
                    UniquePtrRunJSOpsTestBinopMultiplyTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopMultiplyTest>::new_run_js_ops_test_binop_multiply_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopMultiplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopMultiplyTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopMultiplyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopMultiplyTestVtable {
            destroy: RunJSOpsTestBinopMultiplyTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopMultiplyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopMultiplyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopDivideTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopDivideTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a / b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 2.0, 8.0, 4.0);
        FunctionTester::check_call_f64(t, 2.1, 8.4, 4.0);
        FunctionTester::check_call_f64(t, f64::INFINITY, 8.0, 0.0);
        FunctionTester::check_call_f64(t, -f64::INFINITY, -8.0, 0.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            FunctionTester::infinity(t),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"0".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            FunctionTester::minus_infinity(t),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-8".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.5)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.5)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([2])".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_divide_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopDivide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                56,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrRunJSOpsTestBinopDivideTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopDivideTest>,
                    UniquePtrRunJSOpsTestBinopDivideTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopDivideTest>::new_run_js_ops_test_binop_divide_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopDivideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopDivideTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopDivideTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopDivideTestVtable {
            destroy: RunJSOpsTestBinopDivideTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopDivideTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopDivideTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopModulusTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopModulusTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a % b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 3.0, 8.0, 5.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"5".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([2])".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_modulus_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopModulus".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                71,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrRunJSOpsTestBinopModulusTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopModulusTest>,
                    UniquePtrRunJSOpsTestBinopModulusTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopModulusTest>::new_run_js_ops_test_binop_modulus_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopModulusTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopModulusTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopModulusTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopModulusTestVtable {
            destroy: RunJSOpsTestBinopModulusTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopModulusTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopModulusTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftLeftTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopShiftLeftTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a << b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 4.0, 2.0, 1.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_shift_left_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopShiftLeft".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                83,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrRunJSOpsTestBinopShiftLeftTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopShiftLeftTest>,
                    UniquePtrRunJSOpsTestBinopShiftLeftTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopShiftLeftTest>::new_run_js_ops_test_binop_shift_left_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopShiftLeftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_VTABLE: rt::Const<
    (rt::VTable<RunJSOpsTestBinopShiftLeftTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopShiftLeftTestVtable {
        destroy: RunJSOpsTestBinopShiftLeftTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopShiftLeftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopShiftLeftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftRightTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopShiftRightTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a >> b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 4.0, 8.0, 1.0);
        FunctionTester::check_call_f64(t, -4.0, -8.0, 1.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_shift_right_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopShiftRight".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                91,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrRunJSOpsTestBinopShiftRightTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopShiftRightTest>,
                    UniquePtrRunJSOpsTestBinopShiftRightTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopShiftRightTest>::new_run_js_ops_test_binop_shift_right_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopShiftRightTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftRightTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopShiftRightTestVtable {
        destroy: RunJSOpsTestBinopShiftRightTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopShiftRightTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopShiftRightTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftRightLogicalTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopShiftRightLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a >>> b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 4.0, 8.0, 1.0);
        FunctionTester::check_call_f64(t, 2147483644.0, -8.0, 1.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_shift_right_logical_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BinopShiftRightLogical".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 100)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 100), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 100), UniquePtrRunJSOpsTestBinopShiftRightLogicalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestBinopShiftRightLogicalTest>, UniquePtrRunJSOpsTestBinopShiftRightLogicalTest>(TestFactoryImpl::<RunJSOpsTestBinopShiftRightLogicalTest>::new_run_js_ops_test_binop_shift_right_logical_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestBinopShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopShiftRightLogicalTestVtable {
        destroy: RunJSOpsTestBinopShiftRightLogicalTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopShiftRightLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopShiftRightLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAndTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a & b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 7.0, 7.0, 15.0);
        FunctionTester::check_call_f64(t, 7.0, 15.0, 7.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"15".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 15.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_and_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                109,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrRunJSOpsTestBinopAndTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopAndTest>,
                    UniquePtrRunJSOpsTestBinopAndTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopAndTest>::new_run_js_ops_test_binop_and_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAndTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_AND_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopAndTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopAndTestVtable {
            destroy: RunJSOpsTestBinopAndTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopAndTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopAndTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopOrTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a | b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 6.0, 4.0, 2.0);
        FunctionTester::check_call_f64(t, 6.0, 2.0, 4.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"2".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"4".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_or_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                118,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrRunJSOpsTestBinopOrTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopOrTest>,
                    UniquePtrRunJSOpsTestBinopOrTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopOrTest>::new_run_js_ops_test_binop_or_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopOrTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_OR_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopOrTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopOrTestVtable {
            destroy: RunJSOpsTestBinopOrTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopOrTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopOrTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopXorTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopXorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a ^ b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 7.0, 15.0, 8.0);
        FunctionTester::check_call_f64(t, 7.0, 8.0, 15.0);
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 15.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"15".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_xor_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                127,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrRunJSOpsTestBinopXorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopXorTest>,
                    UniquePtrRunJSOpsTestBinopXorTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopXorTest>::new_run_js_ops_test_binop_xor_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopXorTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_XOR_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopXorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopXorTestVtable {
            destroy: RunJSOpsTestBinopXorTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopXorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopXorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopStrictEqualTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopStrictEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a === b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true_f64(t, 7.0, 7.0);
        FunctionTester::check_false_f64(t, 7.0, 8.0);
        FunctionTester::check_true_f64(t, 7.1, 7.1);
        FunctionTester::check_false_f64(t, 7.1, 8.1);
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var o = { desc : 'I am a singleton' }".as_ptr());
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_strict_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopStrictEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                136,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                136,
            ),
            UniquePtrRunJSOpsTestBinopStrictEqualTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopStrictEqualTest>,
                    UniquePtrRunJSOpsTestBinopStrictEqualTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopStrictEqualTest>::new_run_js_ops_test_binop_strict_equal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopStrictEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopStrictEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopStrictEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopStrictEqualTestVtable {
        destroy: RunJSOpsTestBinopStrictEqualTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopStrictEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopStrictEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopEqualTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a == b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true_f64(t, 7.0, 7.0);
        FunctionTester::check_false_f64(t, 7.0, 8.0);
        FunctionTester::check_true_f64(t, 7.1, 7.1);
        FunctionTester::check_false_f64(t, 7.1, 8.1);
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var o = { desc : 'I am a singleton' }".as_ptr());
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                155,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrRunJSOpsTestBinopEqualTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopEqualTest>,
                    UniquePtrRunJSOpsTestBinopEqualTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopEqualTest>::new_run_js_ops_test_binop_equal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopEqualTestVtable {
            destroy: RunJSOpsTestBinopEqualTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopNotEqualTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopNotEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a != b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_false_f64(t, 7.0, 7.0);
        FunctionTester::check_true_f64(t, 7.0, 8.0);
        FunctionTester::check_false_f64(t, 7.1, 7.1);
        FunctionTester::check_true_f64(t, 7.1, 8.1);
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var o = { desc : 'I am a singleton' }".as_ptr());
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1])".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_not_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopNotEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                172,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrRunJSOpsTestBinopNotEqualTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopNotEqualTest>,
                    UniquePtrRunJSOpsTestBinopNotEqualTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopNotEqualTest>::new_run_js_ops_test_binop_not_equal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopNotEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopNotEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopNotEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopNotEqualTestVtable {
            destroy: RunJSOpsTestBinopNotEqualTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopNotEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopNotEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopLessThanTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a < b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true_f64(t, 7.0, 8.0);
        FunctionTester::check_false_f64(t, 8.0, 7.0);
        FunctionTester::check_true_f64(t, -8.1, -8.0);
        FunctionTester::check_false_f64(t, -8.0, -8.1);
        FunctionTester::check_false_f64(t, 0.111, 0.111);
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"6.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8.1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_less_than_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                189,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                189,
            ),
            UniquePtrRunJSOpsTestBinopLessThanTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopLessThanTest>,
                    UniquePtrRunJSOpsTestBinopLessThanTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopLessThanTest>::new_run_js_ops_test_binop_less_than_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopLessThanTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopLessThanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopLessThanTestVtable {
            destroy: RunJSOpsTestBinopLessThanTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopLessThanTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopLessThanTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopLessThanOrEqualTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a <= b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true_f64(t, 7.0, 8.0);
        FunctionTester::check_false_f64(t, 8.0, 7.0);
        FunctionTester::check_true_f64(t, -8.1, -8.0);
        FunctionTester::check_false_f64(t, -8.0, -8.1);
        FunctionTester::check_true_f64(t, 0.111, 0.111);
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"6.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8.1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_less_than_or_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BinopLessThanOrEqual".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 204)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 204), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 204), UniquePtrRunJSOpsTestBinopLessThanOrEqualTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestBinopLessThanOrEqualTest>, UniquePtrRunJSOpsTestBinopLessThanOrEqualTest>(TestFactoryImpl::<RunJSOpsTestBinopLessThanOrEqualTest>::new_run_js_ops_test_binop_less_than_or_equal_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestBinopLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopLessThanOrEqualTestVtable {
        destroy: RunJSOpsTestBinopLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopGreaterThanTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopGreaterThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a > b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_false_f64(t, 7.0, 8.0);
        FunctionTester::check_true_f64(t, 8.0, 7.0);
        FunctionTester::check_false_f64(t, -8.1, -8.0);
        FunctionTester::check_true_f64(t, -8.0, -8.1);
        FunctionTester::check_false_f64(t, 0.111, 0.111);
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"6.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8.1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_greater_than_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopGreaterThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                219,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrRunJSOpsTestBinopGreaterThanTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopGreaterThanTest>,
                    UniquePtrRunJSOpsTestBinopGreaterThanTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopGreaterThanTest>::new_run_js_ops_test_binop_greater_than_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopGreaterThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopGreaterThanTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopGreaterThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopGreaterThanTestVtable {
        destroy: RunJSOpsTestBinopGreaterThanTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopGreaterThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopGreaterThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopGreaterThanOrEqualTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopGreaterThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a >= b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_false_f64(t, 7.0, 8.0);
        FunctionTester::check_true_f64(t, 8.0, 7.0);
        FunctionTester::check_false_f64(t, -8.1, -8.0);
        FunctionTester::check_true_f64(t, -8.0, -8.1);
        FunctionTester::check_true_f64(t, 0.111, 0.111);
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"6.1".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7.1".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.1)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"8.1".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_greater_than_or_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BinopGreaterThanOrEqual".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 234)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 234), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 234), UniquePtrRunJSOpsTestBinopGreaterThanOrEqualTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestBinopGreaterThanOrEqualTest>, UniquePtrRunJSOpsTestBinopGreaterThanOrEqualTest>(TestFactoryImpl::<RunJSOpsTestBinopGreaterThanOrEqualTest>::new_run_js_ops_test_binop_greater_than_or_equal_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestBinopGreaterThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopGreaterThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopGreaterThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopGreaterThanOrEqualTestVtable {
        destroy: RunJSOpsTestBinopGreaterThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopGreaterThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopGreaterThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopInTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopInTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a in b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:42})".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 123.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:65})".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([1,2,3])".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_IN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_in_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_IN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                249,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrRunJSOpsTestBinopInTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopInTest>,
                    UniquePtrRunJSOpsTestBinopInTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopInTest>::new_run_js_ops_test_binop_in_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopInTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_IN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopInTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_IN_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopInTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestBinopInTestVtable {
            destroy: RunJSOpsTestBinopInTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestBinopInTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestBinopInTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopInstanceOfTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBinopInstanceOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a instanceof b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new Number(23))".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"Number".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new Number(23))".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"String".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new String('a'))".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"Number".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new String('b'))".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"String".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"Number".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"abc".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"String".as_ptr())),
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var bound = (function() {}).bind(undefined)".as_ptr(),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new bound())".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"bound".as_ptr())),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new bound())".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"Object".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(new bound())".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"Number".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_instance_of_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinopInstanceOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                258,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrRunJSOpsTestBinopInstanceOfTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBinopInstanceOfTest>,
                    UniquePtrRunJSOpsTestBinopInstanceOfTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBinopInstanceOfTest>::new_run_js_ops_test_binop_instance_of_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBinopInstanceOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopInstanceOfTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopInstanceOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBinopInstanceOfTestVtable {
        destroy: RunJSOpsTestBinopInstanceOfTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBinopInstanceOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBinopInstanceOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopNotTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestUnopNotTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return !a; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 123.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_UNOP_NOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_unop_not_test_test_info() {
    *RUN_JS_OPS_TEST_UNOP_NOT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnopNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                274,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrRunJSOpsTestUnopNotTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestUnopNotTest>,
                    UniquePtrRunJSOpsTestUnopNotTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestUnopNotTest>::new_run_js_ops_test_unop_not_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestUnopNotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_UNOP_NOT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopNotTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub delete: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub setup: unsafe fn(*mut RunJSOpsTestUnopNotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_UNOP_NOT_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestUnopNotTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestUnopNotTestVtable {
            destroy: RunJSOpsTestUnopNotTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestUnopNotTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestUnopNotTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopCountPostTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestUnopCountPostTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return a++; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.3)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.3)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 123.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 123.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_unop_count_post_test_test_info() {
    *RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnopCountPost".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                286,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                286,
            ),
            UniquePtrRunJSOpsTestUnopCountPostTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestUnopCountPostTest>,
                    UniquePtrRunJSOpsTestUnopCountPostTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestUnopCountPostTest>::new_run_js_ops_test_unop_count_post_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestUnopCountPostTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopCountPostTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub delete: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub setup: unsafe fn(*mut RunJSOpsTestUnopCountPostTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestUnopCountPostTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestUnopCountPostTestVtable {
            destroy: RunJSOpsTestUnopCountPostTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestUnopCountPostTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestUnopCountPostTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopCountPreTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestUnopCountPreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return ++a; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.3)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.3)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 124.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 123.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"7".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_unop_count_pre_test_test_info() {
    *RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnopCountPre".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                300,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                300,
            ),
            UniquePtrRunJSOpsTestUnopCountPreTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestUnopCountPreTest>,
                    UniquePtrRunJSOpsTestUnopCountPreTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestUnopCountPreTest>::new_run_js_ops_test_unop_count_pre_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestUnopCountPreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopCountPreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestUnopCountPreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestUnopCountPreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestUnopCountPreTestVtable {
            destroy: RunJSOpsTestUnopCountPreTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestUnopCountPreTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestUnopCountPreTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedLoadTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestPropertyNamedLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a.x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({y:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_named_load_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PropertyNamedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                314,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                314,
            ),
            UniquePtrRunJSOpsTestPropertyNamedLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestPropertyNamedLoadTest>,
                    UniquePtrRunJSOpsTestPropertyNamedLoadTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestPropertyNamedLoadTest>::new_run_js_ops_test_property_named_load_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestPropertyNamedLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyNamedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestPropertyNamedLoadTestVtable {
        destroy: RunJSOpsTestPropertyNamedLoadTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestPropertyNamedLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestPropertyNamedLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedLoadTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestPropertyKeyedLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a[b]; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([23,42,65])".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([23,42,65])".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_keyed_load_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PropertyKeyedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                321,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                321,
            ),
            UniquePtrRunJSOpsTestPropertyKeyedLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestPropertyKeyedLoadTest>,
                    UniquePtrRunJSOpsTestPropertyKeyedLoadTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestPropertyKeyedLoadTest>::new_run_js_ops_test_property_keyed_load_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestPropertyKeyedLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyKeyedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestPropertyKeyedLoadTestVtable {
        destroy: RunJSOpsTestPropertyKeyedLoadTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestPropertyKeyedLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestPropertyKeyedLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedStoreTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestPropertyNamedStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { a.x = 7; return a.x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_named_store_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropertyNamedStore".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 330)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 330), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 330), UniquePtrRunJSOpsTestPropertyNamedStoreTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestPropertyNamedStoreTest>, UniquePtrRunJSOpsTestPropertyNamedStoreTest>(TestFactoryImpl::<RunJSOpsTestPropertyNamedStoreTest>::new_run_js_ops_test_property_named_store_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestPropertyNamedStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyNamedStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestPropertyNamedStoreTestVtable {
        destroy: RunJSOpsTestPropertyNamedStoreTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestPropertyNamedStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestPropertyNamedStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedStoreTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestPropertyKeyedStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { a[b] = 7; return a.x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 9.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:9})".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_keyed_store_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropertyKeyedStore".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 337)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 337), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 337), UniquePtrRunJSOpsTestPropertyKeyedStoreTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestPropertyKeyedStoreTest>, UniquePtrRunJSOpsTestPropertyKeyedStoreTest>(TestFactoryImpl::<RunJSOpsTestPropertyKeyedStoreTest>::new_run_js_ops_test_property_keyed_store_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestPropertyKeyedStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyKeyedStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestPropertyKeyedStoreTestVtable {
        destroy: RunJSOpsTestPropertyKeyedStoreTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestPropertyKeyedStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestPropertyKeyedStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedDeleteTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestPropertyNamedDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return delete a.x; })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var o = Object.create({}, { x: { value:23 } });".as_ptr(),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:42})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_named_delete_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropertyNamedDelete".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 345)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 345), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 345), UniquePtrRunJSOpsTestPropertyNamedDeleteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestPropertyNamedDeleteTest>, UniquePtrRunJSOpsTestPropertyNamedDeleteTest>(TestFactoryImpl::<RunJSOpsTestPropertyNamedDeleteTest>::new_run_js_ops_test_property_named_delete_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestPropertyNamedDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedDeleteTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyNamedDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestPropertyNamedDeleteTestVtable {
        destroy: RunJSOpsTestPropertyNamedDeleteTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestPropertyNamedDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestPropertyNamedDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedDeleteTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestPropertyKeyedDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a, b) { return delete a[b]; })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function getX() { return 'x'; }".as_ptr());
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var o = Object.create({}, { x: { value:23 } });".as_ptr(),
        );
        FunctionTester::check_true_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:42})".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
        );
        FunctionTester::check_false_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"(o)".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({toString:getX})".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_keyed_delete_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropertyKeyedDelete".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 354)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 354), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 354), UniquePtrRunJSOpsTestPropertyKeyedDeleteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestPropertyKeyedDeleteTest>, UniquePtrRunJSOpsTestPropertyKeyedDeleteTest>(TestFactoryImpl::<RunJSOpsTestPropertyKeyedDeleteTest>::new_run_js_ops_test_property_keyed_delete_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestPropertyKeyedDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedDeleteTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyKeyedDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestPropertyKeyedDeleteTestVtable {
        destroy: RunJSOpsTestPropertyKeyedDeleteTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestPropertyKeyedDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestPropertyKeyedDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestGlobalLoadTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestGlobalLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function() { return g; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_throws_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var g = 23;".as_ptr());
        FunctionTester::check_call(t, DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)));
    }
}

pub static RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_global_load_test_test_info() {
    *RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GlobalLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                364,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrRunJSOpsTestGlobalLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestGlobalLoadTest>,
                    UniquePtrRunJSOpsTestGlobalLoadTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestGlobalLoadTest>::new_run_js_ops_test_global_load_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestGlobalLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestGlobalLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestGlobalLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestGlobalLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestGlobalLoadTestVtable {
            destroy: RunJSOpsTestGlobalLoadTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestGlobalLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestGlobalLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestGlobalStoreStrictTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestGlobalStoreStrictTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { 'use strict'; g = a + b; return g; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_throws_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 22.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var g = 'a global variable';".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 33.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 22.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_global_store_strict_test_test_info() {
    *RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GlobalStoreStrict".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                372,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                372,
            ),
            UniquePtrRunJSOpsTestGlobalStoreStrictTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestGlobalStoreStrictTest>,
                    UniquePtrRunJSOpsTestGlobalStoreStrictTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestGlobalStoreStrictTest>::new_run_js_ops_test_global_store_strict_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestGlobalStoreStrictTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestGlobalStoreStrictTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub delete: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub setup: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestGlobalStoreStrictTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestGlobalStoreStrictTestVtable {
        destroy: RunJSOpsTestGlobalStoreStrictTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestGlobalStoreStrictTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestGlobalStoreStrictTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestContextLoadTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestContextLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { (function(){a}); return a + b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"ab".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_context_load_test_test_info() {
    *RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ContextLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                381,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrRunJSOpsTestContextLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestContextLoadTest>,
                    UniquePtrRunJSOpsTestContextLoadTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestContextLoadTest>::new_run_js_ops_test_context_load_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestContextLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestContextLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestContextLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestContextLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestContextLoadTestVtable {
            destroy: RunJSOpsTestContextLoadTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestContextLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestContextLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestContextStoreTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestContextStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { (function(){x}); var x = a; return x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_context_store_test_test_info() {
    *RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ContextStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                389,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrRunJSOpsTestContextStoreTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestContextStoreTest>,
                    UniquePtrRunJSOpsTestContextStoreTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestContextStoreTest>::new_run_js_ops_test_context_store_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestContextStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestContextStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestContextStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestContextStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestContextStoreTestVtable {
            destroy: RunJSOpsTestContextStoreTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestContextStoreTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestContextStoreTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestLookupLoadTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestLookupLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { with(a) { return x + b; } })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 24.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 32.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23, b:9})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 45.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({__proto__:{x:42}})".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 69.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({get x() { return 65; }})".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_lookup_load_test_test_info() {
    *RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LookupLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                397,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                397,
            ),
            UniquePtrRunJSOpsTestLookupLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestLookupLoadTest>,
                    UniquePtrRunJSOpsTestLookupLoadTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestLookupLoadTest>::new_run_js_ops_test_lookup_load_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestLookupLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestLookupLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestLookupLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestLookupLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestLookupLoadTestVtable {
            destroy: RunJSOpsTestLookupLoadTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestLookupLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestLookupLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestLookupStoreTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestLookupStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { var x; with(a) { x = b; } return x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({y:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({b:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({__proto__:{x:42}})".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_lookup_store_test_test_info() {
    *RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LookupStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                409,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                409,
            ),
            UniquePtrRunJSOpsTestLookupStoreTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestLookupStoreTest>,
                    UniquePtrRunJSOpsTestLookupStoreTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestLookupStoreTest>::new_run_js_ops_test_lookup_store_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestLookupStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestLookupStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestLookupStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestLookupStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestLookupStoreTestVtable {
            destroy: RunJSOpsTestLookupStoreTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestLookupStoreTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestLookupStoreTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBlockLoadStoreTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBlockLoadStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { 'use strict'; { let x = a+a; return x; }})".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 46.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
        );
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"aa".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_block_load_store_test_test_info() {
    *RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BlockLoadStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                420,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrRunJSOpsTestBlockLoadStoreTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestBlockLoadStoreTest>,
                    UniquePtrRunJSOpsTestBlockLoadStoreTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestBlockLoadStoreTest>::new_run_js_ops_test_block_load_store_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestBlockLoadStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBlockLoadStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_VTABLE: rt::Const<
    (rt::VTable<RunJSOpsTestBlockLoadStoreTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBlockLoadStoreTestVtable {
        destroy: RunJSOpsTestBlockLoadStoreTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBlockLoadStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBlockLoadStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBlockLoadStoreNestedTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestBlockLoadStoreNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {'use strict';{ let x = a, y = a;  { let y = b;    return x + y;  }}})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"ab".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_block_load_store_nested_test_test_info() {
    *RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BlockLoadStoreNested".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 428)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 428), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 428), UniquePtrRunJSOpsTestBlockLoadStoreNestedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestBlockLoadStoreNestedTest>, UniquePtrRunJSOpsTestBlockLoadStoreNestedTest>(TestFactoryImpl::<RunJSOpsTestBlockLoadStoreNestedTest>::new_run_js_ops_test_block_load_store_nested_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestBlockLoadStoreNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBlockLoadStoreNestedTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBlockLoadStoreNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestBlockLoadStoreNestedTestVtable {
        destroy: RunJSOpsTestBlockLoadStoreNestedTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestBlockLoadStoreNestedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestBlockLoadStoreNestedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralComputedTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestObjectLiteralComputedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { o = { x:a+b }; return o.x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"ab".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_computed_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectLiteralComputed".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 443)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 443), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 443), UniquePtrRunJSOpsTestObjectLiteralComputedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestObjectLiteralComputedTest>, UniquePtrRunJSOpsTestObjectLiteralComputedTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralComputedTest>::new_run_js_ops_test_object_literal_computed_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestObjectLiteralComputedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralComputedTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralComputedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestObjectLiteralComputedTestVtable {
        destroy: RunJSOpsTestObjectLiteralComputedTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestObjectLiteralComputedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestObjectLiteralComputedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralNonStringTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestObjectLiteralNonStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { o = { 7:a+b }; return o[7]; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"ab".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_non_string_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectLiteralNonString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 451)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 451), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 451), UniquePtrRunJSOpsTestObjectLiteralNonStringTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestObjectLiteralNonStringTest>, UniquePtrRunJSOpsTestObjectLiteralNonStringTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralNonStringTest>::new_run_js_ops_test_object_literal_non_string_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestObjectLiteralNonStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralNonStringTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralNonStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestObjectLiteralNonStringTestVtable {
        destroy: RunJSOpsTestObjectLiteralNonStringTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestObjectLiteralNonStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestObjectLiteralNonStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralPrototypeTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestObjectLiteralPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { o = { __proto__:a }; return o.x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({x:23})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({y:42})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_prototype_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectLiteralPrototype".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 459)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 459), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 459), UniquePtrRunJSOpsTestObjectLiteralPrototypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestObjectLiteralPrototypeTest>, UniquePtrRunJSOpsTestObjectLiteralPrototypeTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralPrototypeTest>::new_run_js_ops_test_object_literal_prototype_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestObjectLiteralPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralPrototypeTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestObjectLiteralPrototypeTestVtable {
        destroy: RunJSOpsTestObjectLiteralPrototypeTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestObjectLiteralPrototypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestObjectLiteralPrototypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralGetterTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestObjectLiteralGetterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { o = { get x() {return a} }; return o.x; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_getter_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectLiteralGetter".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 467)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 467), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(), 467), UniquePtrRunJSOpsTestObjectLiteralGetterTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSOpsTestObjectLiteralGetterTest>, UniquePtrRunJSOpsTestObjectLiteralGetterTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralGetterTest>::new_run_js_ops_test_object_literal_getter_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSOpsTestObjectLiteralGetterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralGetterTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralGetterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSOpsTestObjectLiteralGetterTestVtable {
        destroy: RunJSOpsTestObjectLiteralGetterTest::destroy,
        delete: |p0| unsafe {
            RunJSOpsTestObjectLiteralGetterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSOpsTestObjectLiteralGetterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestArrayLiteralTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestArrayLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { o = [1, a + b, 3]; return o[1]; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"ab".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_array_literal_test_test_info() {
    *RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ArrayLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                475,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                475,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                475,
            ),
            UniquePtrRunJSOpsTestArrayLiteralTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestArrayLiteralTest>,
                    UniquePtrRunJSOpsTestArrayLiteralTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestArrayLiteralTest>::new_run_js_ops_test_array_literal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestArrayLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestArrayLiteralTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub delete: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub setup: unsafe fn(*mut RunJSOpsTestArrayLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestArrayLiteralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestArrayLiteralTestVtable {
            destroy: RunJSOpsTestArrayLiteralTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestArrayLiteralTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestArrayLiteralTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestRegExpLiteralTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestRegExpLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { o = /b/; return o.test(a); })".as_ptr(),
                0
            )
        );
        FunctionTester::check_true(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"abc".as_ptr())),
        );
        FunctionTester::check_false(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xyz".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_regexp_literal_test_test_info() {
    *RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RegExpLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                483,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                483,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                483,
            ),
            UniquePtrRunJSOpsTestRegExpLiteralTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestRegExpLiteralTest>,
                    UniquePtrRunJSOpsTestRegExpLiteralTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestRegExpLiteralTest>::new_run_js_ops_test_regexp_literal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestRegExpLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestRegExpLiteralTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub delete: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub setup: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestRegExpLiteralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestRegExpLiteralTestVtable {
            destroy: RunJSOpsTestRegExpLiteralTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestRegExpLiteralTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestRegExpLiteralTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestClassLiteralTest {
    pub base: TestWithContext,
}

impl RunJSOpsTestClassLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  class C {    x() { return a; }    static y() { return b; }    get z() { return 0; }    constructor() {}  }  return new C().x() + C.y();})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"ab".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_class_literal_test_test_info() {
    *RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSOpsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ClassLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                490,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrRunJSOpsTestClassLiteralTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSOpsTestClassLiteralTest>,
                    UniquePtrRunJSOpsTestClassLiteralTest,
                >(
                    TestFactoryImpl::<RunJSOpsTestClassLiteralTest>::new_run_js_ops_test_class_literal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSOpsTestClassLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestClassLiteralTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub delete: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub setup: unsafe fn(*mut RunJSOpsTestClassLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestClassLiteralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSOpsTestClassLiteralTestVtable {
            destroy: RunJSOpsTestClassLiteralTest::destroy,
            delete: |p0| unsafe {
                RunJSOpsTestClassLiteralTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSOpsTestClassLiteralTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
