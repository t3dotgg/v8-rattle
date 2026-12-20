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
use crate::lib::string::basic_string;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestConditionalTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a) { return a ? 23 : 42; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestConditionalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Conditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrRunJSBranchesTestConditionalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestConditionalTest>>(TestFactoryImplVtable::<RunJSBranchesTestConditionalTest>::new_run_js_branches_test_conditional_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_CONDITIONAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestLogicalAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { return a && b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestLogicalAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogicalAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrRunJSBranchesTestLogicalAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestLogicalAndTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestLogicalAndTest>::new_run_js_branches_test_logical_and_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestLogicalAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestLogicalOrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { return a || b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestLogicalOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogicalOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrRunJSBranchesTestLogicalOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestLogicalOrTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestLogicalOrTest>::new_run_js_branches_test_logical_or_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestLogicalOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestLogicalEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { a && (b = a); return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestLogicalEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogicalEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrRunJSBranchesTestLogicalEffectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestLogicalEffectTest>>(TestFactoryImplVtable::<RunJSBranchesTestLogicalEffectTest>::new_run_js_branches_test_logical_effect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestLogicalEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestIfStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a) { if (a) { return 1; } else { return 2; } })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestIfStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrRunJSBranchesTestIfStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestIfStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestIfStatementTest>::new_run_js_branches_test_if_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestIfStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestDoWhileStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { do { a+=23; } while(a < b) return a; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestDoWhileStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoWhileStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrRunJSBranchesTestDoWhileStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestDoWhileStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestDoWhileStatementTest>::new_run_js_branches_test_do_while_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestDoWhileStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestWhileStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { while(a < b) { a+=23; } return a; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestWhileStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WhileStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                87,
            ),
            UniquePtrRunJSBranchesTestWhileStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestWhileStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestWhileStatementTest>::new_run_js_branches_test_while_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestWhileStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestForStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { for (; a < b; a+=23) {} return a; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestForStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRunJSBranchesTestForStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestForStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestForStatementTest>::new_run_js_branches_test_for_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestForStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestForOfContinueStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  for (var x of a) {    r += x + '-';    if (b) continue;    r += 'X-';  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), src, 0));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function wrap(v) {  var iterable = {};  function next() { return { done:!v.length, value:v.shift() }; };  iterable[Symbol.iterator] = function() { return { next:next }; };  return iterable;}".as_ptr());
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestForOfContinueStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForOfContinueStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrRunJSBranchesTestForOfContinueStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestForOfContinueStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestForOfContinueStatementTest>::new_run_js_branches_test_for_of_continue_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestForOfContinueStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestSwitchStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  switch (a) {    case 'x'    : r += 'X-';    case b + 'b': r += 'B-';    default     : r += 'D-';    case 'y'    : r += 'Y-';  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), src, 0));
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
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestSwitchStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrRunJSBranchesTestSwitchStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestSwitchStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestSwitchStatementTest>::new_run_js_branches_test_switch_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestSwitchStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestBlockBreakStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { L:{ if (a) break L; b=1; } return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestBlockBreakStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BlockBreakStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrRunJSBranchesTestBlockBreakStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestBlockBreakStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestBlockBreakStatementTest>::new_run_js_branches_test_block_break_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestBlockBreakStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestBlockReturnStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { L:{ if (a) b=1; return b; } })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestBlockReturnStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BlockReturnStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrRunJSBranchesTestBlockReturnStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestBlockReturnStatementTest>>(TestFactoryImplVtable::<RunJSBranchesTestBlockReturnStatementTest>::new_run_js_branches_test_block_return_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestBlockReturnStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestNestedIfConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { if (a) { b = (b?b:7) + 1; } return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestNestedIfConditionalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedIfConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrRunJSBranchesTestNestedIfConditionalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestNestedIfConditionalTest>>(TestFactoryImplVtable::<RunJSBranchesTestNestedIfConditionalTest>::new_run_js_branches_test_nested_if_conditional_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedIfConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestNestedIfLogicalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  if (a || b) { return 1; } else { return 2; }})".as_ptr();
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), src, 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestNestedIfLogicalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedIfLogical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrRunJSBranchesTestNestedIfLogicalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestNestedIfLogicalTest>>(TestFactoryImplVtable::<RunJSBranchesTestNestedIfLogicalTest>::new_run_js_branches_test_nested_if_logical_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedIfLogicalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestNestedIfElseForTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {  if (!a) { return b - 3; } else { for (; a < b; a++); }  return a;})".as_ptr();
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), src, 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestNestedIfElseForTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedIfElseFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrRunJSBranchesTestNestedIfElseForTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestNestedIfElseForTest>>(TestFactoryImplVtable::<RunJSBranchesTestNestedIfElseForTest>::new_run_js_branches_test_nested_if_else_for_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedIfElseForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestNestedWhileWhileTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a) {  var i = a; while (false) while(false) return i;  return i;})".as_ptr();
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), src, 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestNestedWhileWhileTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedWhileWhile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrRunJSBranchesTestNestedWhileWhileTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestNestedWhileWhileTest>>(TestFactoryImplVtable::<RunJSBranchesTestNestedWhileWhileTest>::new_run_js_branches_test_nested_while_while_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedWhileWhileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestNestedForIfTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { for (; a > 1; a--) if (b) return 1; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestNestedForIfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedForIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                226,
            ),
            UniquePtrRunJSBranchesTestNestedForIfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestNestedForIfTest>>(TestFactoryImplVtable::<RunJSBranchesTestNestedForIfTest>::new_run_js_branches_test_nested_for_if_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedForIfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestNestedForConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { for (; a > 1; a--) return b ? 1 : 2; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestNestedForConditionalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedForConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                235,
            ),
            UniquePtrRunJSBranchesTestNestedForConditionalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestNestedForConditionalTest>>(TestFactoryImplVtable::<RunJSBranchesTestNestedForConditionalTest>::new_run_js_branches_test_nested_for_conditional_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestNestedForConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestIfTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { if (true) return a; return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestIfTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrRunJSBranchesTestIfTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestIfTrueTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestIfTrueTest>::new_run_js_branches_test_if_true_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestIfTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestTernaryTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { return true ? a : b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestTernaryTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TernaryTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrRunJSBranchesTestTernaryTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestTernaryTrueTest>>(TestFactoryImplVtable::<RunJSBranchesTestTernaryTrueTest>::new_run_js_branches_test_ternary_true_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestTernaryTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestIfFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { if (false) return a; return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestIfFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                259,
            ),
            UniquePtrRunJSBranchesTestIfFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestIfFalseTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestIfFalseTest>::new_run_js_branches_test_if_false_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestIfFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestTernaryFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { return false ? a : b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestTernaryFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TernaryFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrRunJSBranchesTestTernaryFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestTernaryFalseTest>>(TestFactoryImplVtable::<RunJSBranchesTestTernaryFalseTest>::new_run_js_branches_test_ternary_false_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestTernaryFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestWhileTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { while (true) return a; return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestWhileTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WhileTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrRunJSBranchesTestWhileTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestWhileTrueTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestWhileTrueTest>::new_run_js_branches_test_while_true_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestWhileTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestWhileFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { while (false) return a; return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestWhileFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WhileFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                282,
            ),
            UniquePtrRunJSBranchesTestWhileFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestWhileFalseTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestWhileFalseTest>::new_run_js_branches_test_while_false_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestWhileFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestDoWhileTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { do { return a; } while (true); return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestDoWhileTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoWhileTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                290,
            ),
            UniquePtrRunJSBranchesTestDoWhileTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestDoWhileTrueTest>>(TestFactoryImplVtable::<RunJSBranchesTestDoWhileTrueTest>::new_run_js_branches_test_do_while_true_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestDoWhileTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestDoWhileFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { do { ; } while (false); return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestDoWhileFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoWhileFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    299,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                299,
            ),
            UniquePtrRunJSBranchesTestDoWhileFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestDoWhileFalseTest>>(TestFactoryImplVtable::<RunJSBranchesTestDoWhileFalseTest>::new_run_js_branches_test_do_while_false_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestDoWhileFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSBranchesTestEmptyForTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a,b) { if (a) for(;;) ; return b; })".as_ptr(), 0));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSBranchesTestEmptyForTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    308,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                308,
            ),
            UniquePtrRunJSBranchesTestEmptyForTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSBranchesTestEmptyForTest>>(
                    TestFactoryImplVtable::<RunJSBranchesTestEmptyForTest>::new_run_js_branches_test_empty_for_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTestEmptyForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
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
