// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsbranches-unittest.cc

use std::ptr;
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
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestConditionalTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestConditionalTest, base: TestWithContext);

impl RunJSBranchesTestConditionalTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { return a ? 23 : 42; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(42.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(42.0)),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(42.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Conditional".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    15,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                15,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                15,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestConditionalTest>(
                    TestFactoryImpl::<RunJSBranchesTestConditionalTest>::new_run_js_branches_test_conditional_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestConditionalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_CONDITIONAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestConditionalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalAndTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestLogicalAndTest, base: TestWithContext);

impl RunJSBranchesTestLogicalAndTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a && b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(999.0)),
            DirectHandle::from_handle(t.new_number(777.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_logical_and_test_test_info() {
    *RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogicalAnd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    26,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                26,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                26,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestLogicalAndTest>(
                    TestFactoryImpl::<RunJSBranchesTestLogicalAndTest>::new_run_js_branches_test_logical_and_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestLogicalAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_LOGICAL_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestLogicalAndTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalOrTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestLogicalOrTest, base: TestWithContext);

impl RunJSBranchesTestLogicalOrTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a || b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(777.0)),
            DirectHandle::from_handle(t.new_number(777.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(999.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_logical_or_test_test_info() {
    *RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogicalOr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    39,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                39,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                39,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestLogicalOrTest>(
                    TestFactoryImpl::<RunJSBranchesTestLogicalOrTest>::new_run_js_branches_test_logical_or_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestLogicalOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_LOGICAL_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: RunJSBranchesTestLogicalOrTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestLogicalEffectTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestLogicalEffectTest, base: TestWithContext);

impl RunJSBranchesTestLogicalEffectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { a && (b = a); return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(777.0)),
            DirectHandle::from_handle(t.new_number(777.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(999.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_logical_effect_test_test_info() {
    *RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogicalEffect".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestLogicalEffectTest>(
                    TestFactoryImpl::<RunJSBranchesTestLogicalEffectTest>::new_run_js_branches_test_logical_effect_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestLogicalEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_LOGICAL_EFFECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestLogicalEffectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestIfStatementTest, base: TestWithContext);

impl RunJSBranchesTestIfStatementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { if (a) { return 1; } else { return 2; } })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(999.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_if_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IfStatement".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    65,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                65,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                65,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestIfStatementTest>(
                    TestFactoryImpl::<RunJSBranchesTestIfStatementTest>::new_run_js_branches_test_if_statement_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestIfStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_IF_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestIfStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestDoWhileStatementTest, base: TestWithContext);

impl RunJSBranchesTestDoWhileStatementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { do { a+=23; } while(a < b) return a; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(24.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(24.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(47.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(25.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"str23".p())),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_do_while_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoWhileStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 77), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestDoWhileStatementTest>(TestFactoryImpl::<RunJSBranchesTestDoWhileStatementTest>::new_run_js_branches_test_do_while_statement_test())).0).release().cast())
    };
}

impl RunJSBranchesTestDoWhileStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_DO_WHILE_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestDoWhileStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestWhileStatementTest, base: TestWithContext);

impl RunJSBranchesTestWhileStatementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { while(a < b) { a+=23; } return a; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(24.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(47.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(25.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_while_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WhileStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 87), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestWhileStatementTest>(TestFactoryImpl::<RunJSBranchesTestWhileStatementTest>::new_run_js_branches_test_while_statement_test())).0).release().cast())
    };
}

impl RunJSBranchesTestWhileStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_WHILE_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestWhileStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestForStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestForStatementTest, base: TestWithContext);

impl RunJSBranchesTestForStatementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { for (; a < b; a+=23) {} return a; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(24.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(47.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(25.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_for_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ForStatement".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    97,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                97,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                97,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestForStatementTest>(
                    TestFactoryImpl::<RunJSBranchesTestForStatementTest>::new_run_js_branches_test_for_statement_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestForStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_FOR_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestForStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestForOfContinueStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestForOfContinueStatementTest, base: TestWithContext);

impl RunJSBranchesTestForOfContinueStatementTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  for (var x of a) {    r += x + '-';    if (b) continue;    r += 'X-';  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        TestWithIsolate::try_run_js(self, c"function wrap(v) {  var iterable = {};  function next() { return { done:!v.length, value:v.shift() }; };  iterable[Symbol.iterator] = function() { return { next:next }; };  return iterable;}".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"wrap([])".p())),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-1-2-".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"wrap([1,2])".p())),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-1-X-2-X-".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"wrap([1,2])".p())),
            DirectHandle::from_handle(t.false_value()),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_for_of_continue_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForOfContinueStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 107), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestForOfContinueStatementTest>(TestFactoryImpl::<RunJSBranchesTestForOfContinueStatementTest>::new_run_js_branches_test_for_of_continue_statement_test())).0).release().cast())
    };
}

impl RunJSBranchesTestForOfContinueStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_FOR_OF_CONTINUE_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestForOfContinueStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestSwitchStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestSwitchStatementTest, base: TestWithContext);

impl RunJSBranchesTestSwitchStatementTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  switch (a) {    case 'x'    : r += 'X-';    case b + 'b': r += 'B-';    default     : r += 'D-';    case 'y'    : r += 'Y-';  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-X-B-D-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-B-D-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"Bb".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-D-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"z".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        TestWithIsolate::try_run_js(self, c"var c = 0; var o = { toString:function(){return c++} };".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-D-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"1b".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"o".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-B-D-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"1b".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"o".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-D-Y-".p())),
            DirectHandle::from_handle_string(t.new_string(c"1b".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"o".p())),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_switch_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 134)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 134), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestSwitchStatementTest>(TestFactoryImpl::<RunJSBranchesTestSwitchStatementTest>::new_run_js_branches_test_switch_statement_test())).0).release().cast())
    };
}

impl RunJSBranchesTestSwitchStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_SWITCH_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestSwitchStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestBlockBreakStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestBlockBreakStatementTest, base: TestWithContext);

impl RunJSBranchesTestBlockBreakStatementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { L:{ if (a) break L; b=1; } return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.new_number(7.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(7.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_block_break_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"BlockBreakStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 159), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestBlockBreakStatementTest>(TestFactoryImpl::<RunJSBranchesTestBlockBreakStatementTest>::new_run_js_branches_test_block_break_statement_test())).0).release().cast())
    };
}

impl RunJSBranchesTestBlockBreakStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_BLOCK_BREAK_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestBlockBreakStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestBlockReturnStatementTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestBlockReturnStatementTest, base: TestWithContext);

impl RunJSBranchesTestBlockReturnStatementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { L:{ if (a) b=1; return b; } })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.new_number(7.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(7.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_block_return_statement_test_test_info() {
    *RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"BlockReturnStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 167), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestBlockReturnStatementTest>(TestFactoryImpl::<RunJSBranchesTestBlockReturnStatementTest>::new_run_js_branches_test_block_return_statement_test())).0).release().cast())
    };
}

impl RunJSBranchesTestBlockReturnStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_BLOCK_RETURN_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestBlockReturnStatementTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfConditionalTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestNestedIfConditionalTest, base: TestWithContext);

impl RunJSBranchesTestNestedIfConditionalTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { if (a) { b = (b?b:7) + 1; } return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(4.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_if_conditional_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedIfConditional".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 175), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestNestedIfConditionalTest>(TestFactoryImpl::<RunJSBranchesTestNestedIfConditionalTest>::new_run_js_branches_test_nested_if_conditional_test())).0).release().cast())
    };
}

impl RunJSBranchesTestNestedIfConditionalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_NESTED_IF_CONDITIONAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestNestedIfConditionalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfLogicalTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestNestedIfLogicalTest, base: TestWithContext);

impl RunJSBranchesTestNestedIfLogicalTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  if (a || b) { return 1; } else { return 2; }})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_if_logical_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedIfLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 184), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestNestedIfLogicalTest>(TestFactoryImpl::<RunJSBranchesTestNestedIfLogicalTest>::new_run_js_branches_test_nested_if_logical_test())).0).release().cast())
    };
}

impl RunJSBranchesTestNestedIfLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_NESTED_IF_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestNestedIfLogicalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedIfElseForTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestNestedIfElseForTest, base: TestWithContext);

impl RunJSBranchesTestNestedIfElseForTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  if (!a) { return b - 3; } else { for (; a < b; a++); }  return a;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(4.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.new_number(2.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_if_else_for_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedIfElseFor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 201), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestNestedIfElseForTest>(TestFactoryImpl::<RunJSBranchesTestNestedIfElseForTest>::new_run_js_branches_test_nested_if_else_for_test())).0).release().cast())
    };
}

impl RunJSBranchesTestNestedIfElseForTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_NESTED_IF_ELSE_FOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestNestedIfElseForTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedWhileWhileTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestNestedWhileWhileTest, base: TestWithContext);

impl RunJSBranchesTestNestedWhileWhileTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a) {  var i = a; while (false) while(false) return i;  return i;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(-1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(-1.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_while_while_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedWhileWhile".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 214)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 214), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestNestedWhileWhileTest>(TestFactoryImpl::<RunJSBranchesTestNestedWhileWhileTest>::new_run_js_branches_test_nested_while_while_test())).0).release().cast())
    };
}

impl RunJSBranchesTestNestedWhileWhileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_NESTED_WHILE_WHILE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestNestedWhileWhileTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedForIfTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestNestedForIfTest, base: TestWithContext);

impl RunJSBranchesTestNestedForIfTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { for (; a > 1; a--) if (b) return 1; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.null()),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_for_if_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NestedForIf".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    226,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                226,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                226,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestNestedForIfTest>(
                    TestFactoryImpl::<RunJSBranchesTestNestedForIfTest>::new_run_js_branches_test_nested_for_if_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestNestedForIfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_NESTED_FOR_IF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestNestedForIfTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestNestedForConditionalTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestNestedForConditionalTest, base: TestWithContext);

impl RunJSBranchesTestNestedForConditionalTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { for (; a > 1; a--) return b ? 1 : 2; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.null()),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_nested_for_conditional_test_test_info() {
    *RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedForConditional".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 235)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 235), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(), 235), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestNestedForConditionalTest>(TestFactoryImpl::<RunJSBranchesTestNestedForConditionalTest>::new_run_js_branches_test_nested_for_conditional_test())).0).release().cast())
    };
}

impl RunJSBranchesTestNestedForConditionalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_NESTED_FOR_CONDITIONAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestNestedForConditionalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfTrueTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestIfTrueTest, base: TestWithContext);

impl RunJSBranchesTestIfTrueTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { if (true) return a; return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(55.0)),
            DirectHandle::from_handle(t.new_number(55.0)),
            DirectHandle::from_handle(t.new_number(11.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(666.0)),
            DirectHandle::from_handle(t.new_number(666.0)),
            DirectHandle::from_handle(t.new_number(-444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_if_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IfTrue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    244,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                244,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                244,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestIfTrueTest>(
                    TestFactoryImpl::<RunJSBranchesTestIfTrueTest>::new_run_js_branches_test_if_true_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestIfTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_IF_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: RunJSBranchesTestIfTrueTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestTernaryTrueTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestTernaryTrueTest, base: TestWithContext);

impl RunJSBranchesTestTernaryTrueTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return true ? a : b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(77.0)),
            DirectHandle::from_handle(t.new_number(77.0)),
            DirectHandle::from_handle(t.new_number(11.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(111.0)),
            DirectHandle::from_handle(t.new_number(111.0)),
            DirectHandle::from_handle(t.new_number(-444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_ternary_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TernaryTrue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    252,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                252,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                252,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestTernaryTrueTest>(
                    TestFactoryImpl::<RunJSBranchesTestTernaryTrueTest>::new_run_js_branches_test_ternary_true_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestTernaryTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_TERNARY_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestTernaryTrueTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestIfFalseTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestIfFalseTest, base: TestWithContext);

impl RunJSBranchesTestIfFalseTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { if (false) return a; return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(11.0)),
            DirectHandle::from_handle(t.new_number(22.0)),
            DirectHandle::from_handle(t.new_number(11.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(-555.0)),
            DirectHandle::from_handle(t.new_number(333.0)),
            DirectHandle::from_handle(t.new_number(-555.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_if_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IfFalse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    259,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                259,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                259,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestIfFalseTest>(
                    TestFactoryImpl::<RunJSBranchesTestIfFalseTest>::new_run_js_branches_test_if_false_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestIfFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_IF_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: RunJSBranchesTestIfFalseTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestTernaryFalseTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestTernaryFalseTest, base: TestWithContext);

impl RunJSBranchesTestTernaryFalseTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return false ? a : b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(99.0)),
            DirectHandle::from_handle(t.new_number(33.0)),
            DirectHandle::from_handle(t.new_number(99.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(-99.0)),
            DirectHandle::from_handle(t.new_number(-33.0)),
            DirectHandle::from_handle(t.new_number(-99.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_ternary_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TernaryFalse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    267,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                267,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                267,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestTernaryFalseTest>(
                    TestFactoryImpl::<RunJSBranchesTestTernaryFalseTest>::new_run_js_branches_test_ternary_false_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestTernaryFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_TERNARY_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestTernaryFalseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileTrueTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestWhileTrueTest, base: TestWithContext);

impl RunJSBranchesTestWhileTrueTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { while (true) return a; return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(551.0)),
            DirectHandle::from_handle(t.new_number(551.0)),
            DirectHandle::from_handle(t.new_number(111.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(661.0)),
            DirectHandle::from_handle(t.new_number(661.0)),
            DirectHandle::from_handle(t.new_number(-444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_while_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WhileTrue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    274,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                274,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                274,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestWhileTrueTest>(
                    TestFactoryImpl::<RunJSBranchesTestWhileTrueTest>::new_run_js_branches_test_while_true_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestWhileTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_WHILE_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: RunJSBranchesTestWhileTrueTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestWhileFalseTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestWhileFalseTest, base: TestWithContext);

impl RunJSBranchesTestWhileFalseTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { while (false) return a; return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(115.0)),
            DirectHandle::from_handle(t.new_number(551.0)),
            DirectHandle::from_handle(t.new_number(115.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(-445.0)),
            DirectHandle::from_handle(t.new_number(661.0)),
            DirectHandle::from_handle(t.new_number(-445.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_while_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WhileFalse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    282,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                282,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                282,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestWhileFalseTest>(
                    TestFactoryImpl::<RunJSBranchesTestWhileFalseTest>::new_run_js_branches_test_while_false_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestWhileFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_WHILE_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestWhileFalseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileTrueTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestDoWhileTrueTest, base: TestWithContext);

impl RunJSBranchesTestDoWhileTrueTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { do { return a; } while (true); return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7551.0)),
            DirectHandle::from_handle(t.new_number(7551.0)),
            DirectHandle::from_handle(t.new_number(7111.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7661.0)),
            DirectHandle::from_handle(t.new_number(7661.0)),
            DirectHandle::from_handle(t.new_number(-7444.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_do_while_true_test_test_info() {
    *RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DoWhileTrue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    290,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                290,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                290,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestDoWhileTrueTest>(
                    TestFactoryImpl::<RunJSBranchesTestDoWhileTrueTest>::new_run_js_branches_test_do_while_true_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestDoWhileTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_DO_WHILE_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestDoWhileTrueTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestDoWhileFalseTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestDoWhileFalseTest, base: TestWithContext);

impl RunJSBranchesTestDoWhileFalseTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { do { ; } while (false); return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(8115.0)),
            DirectHandle::from_handle(t.new_number(8551.0)),
            DirectHandle::from_handle(t.new_number(8115.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(-8445.0)),
            DirectHandle::from_handle(t.new_number(8661.0)),
            DirectHandle::from_handle(t.new_number(-8445.0)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_do_while_false_test_test_info() {
    *RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DoWhileFalse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    299,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                299,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                299,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestDoWhileFalseTest>(
                    TestFactoryImpl::<RunJSBranchesTestDoWhileFalseTest>::new_run_js_branches_test_do_while_false_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestDoWhileFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_DO_WHILE_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunJSBranchesTestDoWhileFalseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTestEmptyForTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSBranchesTestEmptyForTest, base: TestWithContext);

impl RunJSBranchesTestEmptyForTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { if (a) for(;;) ; return b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(8126.1)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(8126.1)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1123.1)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(1123.1)),
        );
    }
}

pub static RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_branches_test_empty_for_test_test_info() {
    *RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSBranchesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyFor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    308,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                308,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".p(),
                308,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSBranchesTestEmptyForTest>(
                    TestFactoryImpl::<RunJSBranchesTestEmptyForTest>::new_run_js_branches_test_empty_for_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSBranchesTestEmptyForTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_BRANCHES_TEST_EMPTY_FOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: RunJSBranchesTestEmptyForTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
