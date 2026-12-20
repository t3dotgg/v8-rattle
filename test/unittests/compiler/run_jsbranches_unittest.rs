// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsbranches-unittest.cc

use crate::lib::memory::{
    UniquePtrRunJSBranchesTestBlockBreakStatementTest, UniquePtrRunJSBranchesTestBlockReturnStatementTest,
    UniquePtrRunJSBranchesTestConditionalTest, UniquePtrRunJSBranchesTestDoWhileFalseTest,
    UniquePtrRunJSBranchesTestDoWhileStatementTest, UniquePtrRunJSBranchesTestDoWhileTrueTest,
    UniquePtrRunJSBranchesTestEmptyForTest, UniquePtrRunJSBranchesTestForOfContinueStatementTest,
    UniquePtrRunJSBranchesTestForStatementTest, UniquePtrRunJSBranchesTestIfFalseTest,
    UniquePtrRunJSBranchesTestIfStatementTest, UniquePtrRunJSBranchesTestIfTrueTest,
    UniquePtrRunJSBranchesTestLogicalAndTest, UniquePtrRunJSBranchesTestLogicalEffectTest,
    UniquePtrRunJSBranchesTestLogicalOrTest, UniquePtrRunJSBranchesTestNestedForConditionalTest,
    UniquePtrRunJSBranchesTestNestedForIfTest, UniquePtrRunJSBranchesTestNestedIfConditionalTest,
    UniquePtrRunJSBranchesTestNestedIfElseForTest, UniquePtrRunJSBranchesTestNestedIfLogicalTest,
    UniquePtrRunJSBranchesTestNestedWhileWhileTest, UniquePtrRunJSBranchesTestSwitchStatementTest,
    UniquePtrRunJSBranchesTestTernaryFalseTest, UniquePtrRunJSBranchesTestTernaryTrueTest,
    UniquePtrRunJSBranchesTestWhileFalseTest, UniquePtrRunJSBranchesTestWhileStatementTest,
    UniquePtrRunJSBranchesTestWhileTrueTest, allocator, make_unique,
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
pub struct RunJSBranchesTestConditionalTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return a ? 23 : 42; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Conditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                15,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrRunJSBranchesTestConditionalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestConditionalTest>,
                    UniquePtrRunJSBranchesTestConditionalTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestConditionalTest>::new_run_js_branches_test_conditional_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_CONDITIONAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestConditionalTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestConditionalTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestConditionalTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestConditionalTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestConditionalTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestConditionalTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestConditionalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_CONDITIONAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestConditionalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestConditionalTestVtable {
        destroy: RunJSBranchesTestConditionalTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestConditionalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestConditionalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalAndTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestLogicalAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a && b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 777.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_logical_and_test_test_info() {
    *RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LogicalAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                26,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrRunJSBranchesTestLogicalAndTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestLogicalAndTest>,
                    UniquePtrRunJSBranchesTestLogicalAndTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestLogicalAndTest>::new_run_js_branches_test_logical_and_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestLogicalAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalAndTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestLogicalAndTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestLogicalAndTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestLogicalAndTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestLogicalAndTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestLogicalAndTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestLogicalAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestLogicalAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestLogicalAndTestVtable {
        destroy: RunJSBranchesTestLogicalAndTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestLogicalAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestLogicalAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalOrTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestLogicalOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a || b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 777.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 777.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_logical_or_test_test_info() {
    *RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LogicalOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                39,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrRunJSBranchesTestLogicalOrTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestLogicalOrTest>,
                    UniquePtrRunJSBranchesTestLogicalOrTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestLogicalOrTest>::new_run_js_branches_test_logical_or_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestLogicalOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalOrTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestLogicalOrTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestLogicalOrTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestLogicalOrTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestLogicalOrTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestLogicalOrTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestLogicalOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTestLogicalOrTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTestLogicalOrTestVtable {
            destroy: RunJSBranchesTestLogicalOrTest::destroy,
            delete: |p0| unsafe {
                RunJSBranchesTestLogicalOrTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSBranchesTestLogicalOrTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalEffectTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestLogicalEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { a && (b = a); return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 777.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 777.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_logical_effect_test_test_info() {
    *RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LogicalEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                52,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrRunJSBranchesTestLogicalEffectTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestLogicalEffectTest>,
                    UniquePtrRunJSBranchesTestLogicalEffectTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestLogicalEffectTest>::new_run_js_branches_test_logical_effect_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestLogicalEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalEffectTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestLogicalEffectTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestLogicalEffectTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestLogicalEffectTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestLogicalEffectTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestLogicalEffectTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestLogicalEffectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestLogicalEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestLogicalEffectTestVtable {
        destroy: RunJSBranchesTestLogicalEffectTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestLogicalEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestLogicalEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestIfStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { if (a) { return 1; } else { return 2; } })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 999.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_if_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IfStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                65,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrRunJSBranchesTestIfStatementTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestIfStatementTest>,
                    UniquePtrRunJSBranchesTestIfStatementTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestIfStatementTest>::new_run_js_branches_test_if_statement_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestIfStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestIfStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestIfStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestIfStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestIfStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestIfStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestIfStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestIfStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestIfStatementTestVtable {
        destroy: RunJSBranchesTestIfStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestIfStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestIfStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestDoWhileStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { do { a+=23; } while(a < b) return a; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 24.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 24.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 47.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 25.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str23".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_do_while_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoWhileStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 77)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 77), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 77), UniquePtrRunJSBranchesTestDoWhileStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestDoWhileStatementTest>, UniquePtrRunJSBranchesTestDoWhileStatementTest>(TestFactoryImpl::<RunJSBranchesTestDoWhileStatementTest>::new_run_js_branches_test_do_while_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestDoWhileStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestDoWhileStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestDoWhileStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestDoWhileStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestDoWhileStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestDoWhileStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestDoWhileStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestDoWhileStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestDoWhileStatementTestVtable {
        destroy: RunJSBranchesTestDoWhileStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestDoWhileStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestDoWhileStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestWhileStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { while(a < b) { a+=23; } return a; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 24.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 47.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 25.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_while_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WhileStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 87)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 87), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 87), UniquePtrRunJSBranchesTestWhileStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestWhileStatementTest>, UniquePtrRunJSBranchesTestWhileStatementTest>(TestFactoryImpl::<RunJSBranchesTestWhileStatementTest>::new_run_js_branches_test_while_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestWhileStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestWhileStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestWhileStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestWhileStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestWhileStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestWhileStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestWhileStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestWhileStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestWhileStatementTestVtable {
        destroy: RunJSBranchesTestWhileStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestWhileStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestWhileStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestForStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestForStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { for (; a < b; a+=23) {} return a; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 24.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 47.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 25.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_for_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ForStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                97,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRunJSBranchesTestForStatementTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestForStatementTest>,
                    UniquePtrRunJSBranchesTestForStatementTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestForStatementTest>::new_run_js_branches_test_for_statement_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestForStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestForStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestForStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestForStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestForStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestForStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestForStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestForStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestForStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestForStatementTestVtable {
        destroy: RunJSBranchesTestForStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestForStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestForStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestForOfContinueStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestForOfContinueStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  for (var x of a) {    r += x + '-';    if (b) continue;    r += 'X-';  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function wrap(v) {  var iterable = {};  function next() { return { done:!v.length, value:v.shift() }; };  iterable[Symbol.iterator] = function() { return { next:next }; };  return iterable;}".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"wrap([])".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-1-2-".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"wrap([1,2])".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-1-X-2-X-".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"wrap([1,2])".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_for_of_continue_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ForOfContinueStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 107)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 107), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 107), UniquePtrRunJSBranchesTestForOfContinueStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestForOfContinueStatementTest>, UniquePtrRunJSBranchesTestForOfContinueStatementTest>(TestFactoryImpl::<RunJSBranchesTestForOfContinueStatementTest>::new_run_js_branches_test_for_of_continue_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestForOfContinueStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestForOfContinueStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestForOfContinueStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestForOfContinueStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestForOfContinueStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestForOfContinueStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestForOfContinueStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestForOfContinueStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestForOfContinueStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestForOfContinueStatementTestVtable {
        destroy: RunJSBranchesTestForOfContinueStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestForOfContinueStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestForOfContinueStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestSwitchStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestSwitchStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  switch (a) {    case 'x'    : r += 'X-';    case b + 'b': r += 'B-';    default     : r += 'D-';    case 'y'    : r += 'Y-';  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-X-B-D-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-B-D-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Bb".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-D-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"z".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"B".as_ptr())),
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var c = 0; var o = { toString:function(){return c++} };".as_ptr(),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-D-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"1b".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"o".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-B-D-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"1b".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"o".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-D-Y-".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"1b".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"o".as_ptr())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_switch_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SwitchStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 134)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 134), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 134), UniquePtrRunJSBranchesTestSwitchStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestSwitchStatementTest>, UniquePtrRunJSBranchesTestSwitchStatementTest>(TestFactoryImpl::<RunJSBranchesTestSwitchStatementTest>::new_run_js_branches_test_switch_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestSwitchStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestSwitchStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestSwitchStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestSwitchStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestSwitchStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestSwitchStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestSwitchStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestSwitchStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestSwitchStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestSwitchStatementTestVtable {
        destroy: RunJSBranchesTestSwitchStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestSwitchStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestSwitchStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestBlockBreakStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestBlockBreakStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { L:{ if (a) break L; b=1; } return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_block_break_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BlockBreakStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 159)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 159), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 159), UniquePtrRunJSBranchesTestBlockBreakStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestBlockBreakStatementTest>, UniquePtrRunJSBranchesTestBlockBreakStatementTest>(TestFactoryImpl::<RunJSBranchesTestBlockBreakStatementTest>::new_run_js_branches_test_block_break_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestBlockBreakStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestBlockBreakStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestBlockBreakStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestBlockBreakStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestBlockBreakStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestBlockBreakStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestBlockBreakStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestBlockBreakStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestBlockBreakStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestBlockBreakStatementTestVtable {
        destroy: RunJSBranchesTestBlockBreakStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestBlockBreakStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestBlockBreakStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestBlockReturnStatementTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestBlockReturnStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { L:{ if (a) b=1; return b; } })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_block_return_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BlockReturnStatement".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 167)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 167), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 167), UniquePtrRunJSBranchesTestBlockReturnStatementTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestBlockReturnStatementTest>, UniquePtrRunJSBranchesTestBlockReturnStatementTest>(TestFactoryImpl::<RunJSBranchesTestBlockReturnStatementTest>::new_run_js_branches_test_block_return_statement_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestBlockReturnStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestBlockReturnStatementTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestBlockReturnStatementTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestBlockReturnStatementTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestBlockReturnStatementTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestBlockReturnStatementTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestBlockReturnStatementTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestBlockReturnStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestBlockReturnStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestBlockReturnStatementTestVtable {
        destroy: RunJSBranchesTestBlockReturnStatementTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestBlockReturnStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestBlockReturnStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfConditionalTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestNestedIfConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { if (a) { b = (b?b:7) + 1; } return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_if_conditional_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NestedIfConditional".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 175)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 175), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 175), UniquePtrRunJSBranchesTestNestedIfConditionalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestNestedIfConditionalTest>, UniquePtrRunJSBranchesTestNestedIfConditionalTest>(TestFactoryImpl::<RunJSBranchesTestNestedIfConditionalTest>::new_run_js_branches_test_nested_if_conditional_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestNestedIfConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfConditionalTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestNestedIfConditionalTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestNestedIfConditionalTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestNestedIfConditionalTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestNestedIfConditionalTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestNestedIfConditionalTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestNestedIfConditionalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestNestedIfConditionalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestNestedIfConditionalTestVtable {
        destroy: RunJSBranchesTestNestedIfConditionalTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestNestedIfConditionalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestNestedIfConditionalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfLogicalTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestNestedIfLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  if (a || b) { return 1; } else { return 2; }})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_if_logical_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NestedIfLogical".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 184)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 184), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 184), UniquePtrRunJSBranchesTestNestedIfLogicalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestNestedIfLogicalTest>, UniquePtrRunJSBranchesTestNestedIfLogicalTest>(TestFactoryImpl::<RunJSBranchesTestNestedIfLogicalTest>::new_run_js_branches_test_nested_if_logical_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestNestedIfLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfLogicalTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestNestedIfLogicalTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestNestedIfLogicalTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestNestedIfLogicalTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestNestedIfLogicalTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestNestedIfLogicalTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestNestedIfLogicalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestNestedIfLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestNestedIfLogicalTestVtable {
        destroy: RunJSBranchesTestNestedIfLogicalTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestNestedIfLogicalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestNestedIfLogicalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfElseForTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestNestedIfElseForTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {  if (!a) { return b - 3; } else { for (; a < b; a++); }  return a;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_if_else_for_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NestedIfElseFor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 201)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 201), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 201), UniquePtrRunJSBranchesTestNestedIfElseForTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestNestedIfElseForTest>, UniquePtrRunJSBranchesTestNestedIfElseForTest>(TestFactoryImpl::<RunJSBranchesTestNestedIfElseForTest>::new_run_js_branches_test_nested_if_else_for_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestNestedIfElseForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfElseForTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestNestedIfElseForTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestNestedIfElseForTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestNestedIfElseForTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestNestedIfElseForTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestNestedIfElseForTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestNestedIfElseForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestNestedIfElseForTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestNestedIfElseForTestVtable {
        destroy: RunJSBranchesTestNestedIfElseForTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestNestedIfElseForTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestNestedIfElseForTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedWhileWhileTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestNestedWhileWhileTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a) {  var i = a; while (false) while(false) return i;  return i;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -1.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 65.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -1.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_while_while_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NestedWhileWhile".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 214)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 214), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 214), UniquePtrRunJSBranchesTestNestedWhileWhileTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestNestedWhileWhileTest>, UniquePtrRunJSBranchesTestNestedWhileWhileTest>(TestFactoryImpl::<RunJSBranchesTestNestedWhileWhileTest>::new_run_js_branches_test_nested_while_while_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestNestedWhileWhileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedWhileWhileTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestNestedWhileWhileTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestNestedWhileWhileTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestNestedWhileWhileTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestNestedWhileWhileTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestNestedWhileWhileTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestNestedWhileWhileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestNestedWhileWhileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestNestedWhileWhileTestVtable {
        destroy: RunJSBranchesTestNestedWhileWhileTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestNestedWhileWhileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestNestedWhileWhileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedForIfTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestNestedForIfTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { for (; a > 1; a--) if (b) return 1; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::null(t)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_for_if_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NestedForIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                226,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                226,
            ),
            UniquePtrRunJSBranchesTestNestedForIfTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestNestedForIfTest>,
                    UniquePtrRunJSBranchesTestNestedForIfTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestNestedForIfTest>::new_run_js_branches_test_nested_for_if_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedForIfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedForIfTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestNestedForIfTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestNestedForIfTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestNestedForIfTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestNestedForIfTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestNestedForIfTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestNestedForIfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestNestedForIfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestNestedForIfTestVtable {
        destroy: RunJSBranchesTestNestedForIfTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestNestedForIfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestNestedForIfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedForConditionalTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestNestedForConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { for (; a > 1; a--) return b ? 1 : 2; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::null(t)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_for_conditional_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NestedForConditional".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 235)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 235), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(), 235), UniquePtrRunJSBranchesTestNestedForConditionalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSBranchesTestNestedForConditionalTest>, UniquePtrRunJSBranchesTestNestedForConditionalTest>(TestFactoryImpl::<RunJSBranchesTestNestedForConditionalTest>::new_run_js_branches_test_nested_for_conditional_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSBranchesTestNestedForConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedForConditionalTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestNestedForConditionalTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestNestedForConditionalTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestNestedForConditionalTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestNestedForConditionalTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestNestedForConditionalTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestNestedForConditionalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestNestedForConditionalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestNestedForConditionalTestVtable {
        destroy: RunJSBranchesTestNestedForConditionalTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestNestedForConditionalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestNestedForConditionalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfTrueTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestIfTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { if (true) return a; return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 55.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 55.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 666.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 666.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_if_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IfTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                244,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrRunJSBranchesTestIfTrueTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestIfTrueTest>,
                    UniquePtrRunJSBranchesTestIfTrueTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestIfTrueTest>::new_run_js_branches_test_if_true_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestIfTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfTrueTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestIfTrueTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestIfTrueTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestIfTrueTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestIfTrueTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestIfTrueTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestIfTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTestIfTrueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTestIfTrueTestVtable {
            destroy: RunJSBranchesTestIfTrueTest::destroy,
            delete: |p0| unsafe {
                RunJSBranchesTestIfTrueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSBranchesTestIfTrueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestTernaryTrueTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestTernaryTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return true ? a : b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 77.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 77.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 111.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 111.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_ternary_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TernaryTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                252,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrRunJSBranchesTestTernaryTrueTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestTernaryTrueTest>,
                    UniquePtrRunJSBranchesTestTernaryTrueTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestTernaryTrueTest>::new_run_js_branches_test_ternary_true_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestTernaryTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestTernaryTrueTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestTernaryTrueTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestTernaryTrueTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestTernaryTrueTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestTernaryTrueTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestTernaryTrueTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestTernaryTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestTernaryTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestTernaryTrueTestVtable {
        destroy: RunJSBranchesTestTernaryTrueTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestTernaryTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestTernaryTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfFalseTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestIfFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { if (false) return a; return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 22.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 11.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -555.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 333.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -555.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_if_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IfFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                259,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                259,
            ),
            UniquePtrRunJSBranchesTestIfFalseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestIfFalseTest>,
                    UniquePtrRunJSBranchesTestIfFalseTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestIfFalseTest>::new_run_js_branches_test_if_false_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestIfFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfFalseTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestIfFalseTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestIfFalseTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestIfFalseTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestIfFalseTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestIfFalseTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestIfFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTestIfFalseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTestIfFalseTestVtable {
            destroy: RunJSBranchesTestIfFalseTest::destroy,
            delete: |p0| unsafe {
                RunJSBranchesTestIfFalseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSBranchesTestIfFalseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestTernaryFalseTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestTernaryFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return false ? a : b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 99.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 33.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 99.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -99.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -33.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -99.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_ternary_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TernaryFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                267,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrRunJSBranchesTestTernaryFalseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestTernaryFalseTest>,
                    UniquePtrRunJSBranchesTestTernaryFalseTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestTernaryFalseTest>::new_run_js_branches_test_ternary_false_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestTernaryFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestTernaryFalseTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestTernaryFalseTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestTernaryFalseTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestTernaryFalseTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestTernaryFalseTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestTernaryFalseTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestTernaryFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestTernaryFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestTernaryFalseTestVtable {
        destroy: RunJSBranchesTestTernaryFalseTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestTernaryFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestTernaryFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileTrueTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestWhileTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { while (true) return a; return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 551.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 551.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 111.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 661.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 661.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_while_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"WhileTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                274,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrRunJSBranchesTestWhileTrueTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestWhileTrueTest>,
                    UniquePtrRunJSBranchesTestWhileTrueTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestWhileTrueTest>::new_run_js_branches_test_while_true_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestWhileTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileTrueTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestWhileTrueTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestWhileTrueTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestWhileTrueTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestWhileTrueTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestWhileTrueTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestWhileTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTestWhileTrueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTestWhileTrueTestVtable {
            destroy: RunJSBranchesTestWhileTrueTest::destroy,
            delete: |p0| unsafe {
                RunJSBranchesTestWhileTrueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSBranchesTestWhileTrueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileFalseTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestWhileFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { while (false) return a; return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 115.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 551.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 115.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -445.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 661.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -445.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_while_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"WhileFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                282,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                282,
            ),
            UniquePtrRunJSBranchesTestWhileFalseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestWhileFalseTest>,
                    UniquePtrRunJSBranchesTestWhileFalseTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestWhileFalseTest>::new_run_js_branches_test_while_false_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestWhileFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileFalseTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestWhileFalseTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestWhileFalseTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestWhileFalseTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestWhileFalseTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestWhileFalseTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestWhileFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestWhileFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestWhileFalseTestVtable {
        destroy: RunJSBranchesTestWhileFalseTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestWhileFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestWhileFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileTrueTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestDoWhileTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { do { return a; } while (true); return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7551.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7551.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7111.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7661.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 7661.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -7444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_do_while_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DoWhileTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                290,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                290,
            ),
            UniquePtrRunJSBranchesTestDoWhileTrueTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestDoWhileTrueTest>,
                    UniquePtrRunJSBranchesTestDoWhileTrueTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestDoWhileTrueTest>::new_run_js_branches_test_do_while_true_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestDoWhileTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileTrueTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestDoWhileTrueTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestDoWhileTrueTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestDoWhileTrueTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestDoWhileTrueTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestDoWhileTrueTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestDoWhileTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestDoWhileTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestDoWhileTrueTestVtable {
        destroy: RunJSBranchesTestDoWhileTrueTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestDoWhileTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestDoWhileTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileFalseTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestDoWhileFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { do { ; } while (false); return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8115.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8551.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8115.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -8445.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8661.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, -8445.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_do_while_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DoWhileFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                299,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                299,
            ),
            UniquePtrRunJSBranchesTestDoWhileFalseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestDoWhileFalseTest>,
                    UniquePtrRunJSBranchesTestDoWhileFalseTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestDoWhileFalseTest>::new_run_js_branches_test_do_while_false_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestDoWhileFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileFalseTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestDoWhileFalseTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestDoWhileFalseTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestDoWhileFalseTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestDoWhileFalseTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestDoWhileFalseTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestDoWhileFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTestDoWhileFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTestDoWhileFalseTestVtable {
        destroy: RunJSBranchesTestDoWhileFalseTest::destroy,
        delete: |p0| unsafe {
            RunJSBranchesTestDoWhileFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSBranchesTestDoWhileFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestEmptyForTest {
    pub base: TestWithContext,
}

impl RunJSBranchesTestEmptyForTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { if (a) for(;;) ; return b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8126.1)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 8126.1)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1123.1)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 0.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1123.1)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_empty_for_test_test_info() {
    *RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EmptyFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                308,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                308,
            ),
            UniquePtrRunJSBranchesTestEmptyForTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSBranchesTestEmptyForTest>,
                    UniquePtrRunJSBranchesTestEmptyForTest,
                >(
                    TestFactoryImpl::<RunJSBranchesTestEmptyForTest>::new_run_js_branches_test_empty_for_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestEmptyForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestEmptyForTestVtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTestEmptyForTest),
    pub delete: unsafe fn(*mut RunJSBranchesTestEmptyForTest),
    pub set_up: unsafe fn(*mut RunJSBranchesTestEmptyForTest),
    pub tear_down: unsafe fn(*mut RunJSBranchesTestEmptyForTest),
    pub test_body: unsafe fn(*mut RunJSBranchesTestEmptyForTest),
    pub setup: unsafe fn(*mut RunJSBranchesTestEmptyForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTestEmptyForTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTestEmptyForTestVtable {
            destroy: RunJSBranchesTestEmptyForTest::destroy,
            delete: |p0| unsafe {
                RunJSBranchesTestEmptyForTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSBranchesTestEmptyForTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
