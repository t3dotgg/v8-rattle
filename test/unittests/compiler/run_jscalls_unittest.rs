// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jscalls-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRunJSCallsTestCallEvalTest, UniquePtrRunJSCallsTestConstCall2Test, UniquePtrRunJSCallsTestConstCallTest,
    UniquePtrRunJSCallsTestConstructorCallTest, UniquePtrRunJSCallsTestEvalCallTest,
    UniquePtrRunJSCallsTestGlobalCallTest, UniquePtrRunJSCallsTestLookupCallTest,
    UniquePtrRunJSCallsTestMismatchCallTooFewTest, UniquePtrRunJSCallsTestMismatchCallTooManyTest,
    UniquePtrRunJSCallsTestPropertyKeyedCallTest, UniquePtrRunJSCallsTestPropertyNamedCallTest,
    UniquePtrRunJSCallsTestReceiverPatchingTest, UniquePtrRunJSCallsTestRuntimeCallTest,
    UniquePtrRunJSCallsTestSimpleCall2Test, UniquePtrRunJSCallsTestSimpleCallTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::tagged::Tagged;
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
pub struct RunJSCallsTestSimpleCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestSimpleCallTest, base: TestWithContext);

impl RunJSCallsTestSimpleCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(foo,a) { return foo(a); })".p(),
                0
            )
        );
        let foo = t.new_function(c"(function(a) { return a; })".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle_js_function(foo),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.1)),
            DirectHandle::from_handle_js_function(foo),
            DirectHandle::from_handle(t.new_number(3.1)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_js_function(foo),
            DirectHandle::from_handle_js_function(foo),
            DirectHandle::from_handle_js_function(foo),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"Abba".p())),
            DirectHandle::from_handle_js_function(foo),
            DirectHandle::from_handle_string(t.new_string(c"Abba".p())),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    18,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                18,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                18,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestSimpleCallTest>(
                    TestFactoryImpl::<RunJSCallsTestSimpleCallTest>::new_run_js_calls_test_simple_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestSimpleCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_SIMPLE_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestSimpleCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestSimpleCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestSimpleCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestSimpleCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestSimpleCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestSimpleCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestSimpleCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_SIMPLE_CALL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestSimpleCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestSimpleCallTestVtable {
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
pub struct RunJSCallsTestSimpleCall2Test {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestSimpleCall2Test, base: TestWithContext);

impl RunJSCallsTestSimpleCall2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(foo,a) { return foo(a); })".p(),
                0
            )
        );
        rt::local!(
            u = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a) { return a; })".p(), 0)
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.1)),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle(t.new_number(3.1)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_js_function(u.function),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"Abba".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_string(t.new_string(c"Abba".p())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_simple_call2_test_test_info() {
    *RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleCall2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    28,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                28,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                28,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestSimpleCall2Test>(
                    TestFactoryImpl::<RunJSCallsTestSimpleCall2Test>::new_run_js_calls_test_simple_call2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestSimpleCall2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestSimpleCall2TestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestSimpleCall2Test),
    pub delete: unsafe fn(*mut RunJSCallsTestSimpleCall2Test),
    pub set_up: unsafe fn(*mut RunJSCallsTestSimpleCall2Test),
    pub tear_down: unsafe fn(*mut RunJSCallsTestSimpleCall2Test),
    pub test_body: unsafe fn(*mut RunJSCallsTestSimpleCall2Test),
    pub setup: unsafe fn(*mut RunJSCallsTestSimpleCall2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestSimpleCall2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestSimpleCall2TestVtable {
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
pub struct RunJSCallsTestConstCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestConstCallTest, base: TestWithContext);

impl RunJSCallsTestConstCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(foo,a) { return foo(a,3); })".p(),
                0
            )
        );
        rt::local!(
            u = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function (a,b) { return a + b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.1)),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle(t.new_number(3.1)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"function (a,b) { return a + b; }3".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_js_function(u.function),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"Abba3".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_string(t.new_string(c"Abba".p())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CONST_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_const_call_test_test_info() {
    *RUN_JS_CALLS_TEST_CONST_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    38,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                38,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                38,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestConstCallTest>(
                    TestFactoryImpl::<RunJSCallsTestConstCallTest>::new_run_js_calls_test_const_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestConstCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_CONST_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestConstCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestConstCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestConstCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestConstCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestConstCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestConstCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestConstCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_CONST_CALL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestConstCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestConstCallTestVtable {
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
pub struct RunJSCallsTestConstCall2Test {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestConstCall2Test, base: TestWithContext);

impl RunJSCallsTestConstCall2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(foo,a) { return foo(a,\"3\"); })".p(),
                0
            )
        );
        rt::local!(
            u = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function (a,b) { return a + b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"33".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"3.13".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle(t.new_number(3.1)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"function (a,b) { return a + b; }3".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_js_function(u.function),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"Abba3".p())),
            DirectHandle::from_handle_js_function(u.function),
            DirectHandle::from_handle_string(t.new_string(c"Abba".p())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CONST_CALL2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_const_call2_test_test_info() {
    *RUN_JS_CALLS_TEST_CONST_CALL2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstCall2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    49,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                49,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                49,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestConstCall2Test>(
                    TestFactoryImpl::<RunJSCallsTestConstCall2Test>::new_run_js_calls_test_const_call2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestConstCall2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_CONST_CALL2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestConstCall2TestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestConstCall2Test),
    pub delete: unsafe fn(*mut RunJSCallsTestConstCall2Test),
    pub set_up: unsafe fn(*mut RunJSCallsTestConstCall2Test),
    pub tear_down: unsafe fn(*mut RunJSCallsTestConstCall2Test),
    pub test_body: unsafe fn(*mut RunJSCallsTestConstCall2Test),
    pub setup: unsafe fn(*mut RunJSCallsTestConstCall2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_CONST_CALL2_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestConstCall2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestConstCall2TestVtable {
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
pub struct RunJSCallsTestPropertyNamedCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestPropertyNamedCallTest, base: TestWithContext);

impl RunJSCallsTestPropertyNamedCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a.foo(b,23); })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function foo(y,z) { return this.x + y + z; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(32.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:foo, x:4 })".p())),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"xy23".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:foo, x:'x' })".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:foo, y:0 })".p())),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_property_named_call_test_test_info() {
    *RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertyNamedCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 60), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestPropertyNamedCallTest>(TestFactoryImpl::<RunJSCallsTestPropertyNamedCallTest>::new_run_js_calls_test_property_named_call_test())).0).release().cast())
    };
}

impl RunJSCallsTestPropertyNamedCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestPropertyNamedCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestPropertyNamedCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestPropertyNamedCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestPropertyNamedCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestPropertyNamedCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestPropertyNamedCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestPropertyNamedCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTestPropertyNamedCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSCallsTestPropertyNamedCallTestVtable {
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
pub struct RunJSCallsTestPropertyKeyedCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestPropertyKeyedCallTest, base: TestWithContext);

impl RunJSCallsTestPropertyKeyedCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { var f = 'foo'; return a[f](b,23); })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function foo(y,z) { return this.x + y + z; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(32.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:foo, x:4 })".p())),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"xy23".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:foo, x:'x' })".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:foo, y:0 })".p())),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_property_keyed_call_test_test_info() {
    *RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertyKeyedCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 71), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestPropertyKeyedCallTest>(TestFactoryImpl::<RunJSCallsTestPropertyKeyedCallTest>::new_run_js_calls_test_property_keyed_call_test())).0).release().cast())
    };
}

impl RunJSCallsTestPropertyKeyedCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestPropertyKeyedCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestPropertyKeyedCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestPropertyKeyedCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestPropertyKeyedCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestPropertyKeyedCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestPropertyKeyedCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestPropertyKeyedCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTestPropertyKeyedCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSCallsTestPropertyKeyedCallTestVtable {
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
pub struct RunJSCallsTestGlobalCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestGlobalCallTest, base: TestWithContext);

impl RunJSCallsTestGlobalCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return foo(a,b); })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function foo(a,b) { return a + b + this.c; }".p());
        TestWithIsolate::try_run_js(self, c"var c = 23;".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(32.0)),
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"xy23".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_global_call_test_test_info() {
    *RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    83,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                83,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                83,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestGlobalCallTest>(
                    TestFactoryImpl::<RunJSCallsTestGlobalCallTest>::new_run_js_calls_test_global_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestGlobalCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestGlobalCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestGlobalCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestGlobalCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestGlobalCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestGlobalCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestGlobalCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestGlobalCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestGlobalCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestGlobalCallTestVtable {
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
pub struct RunJSCallsTestLookupCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestLookupCallTest, base: TestWithContext);

impl RunJSCallsTestLookupCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { with (a) { return foo(a,b); } })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function f1(a,b) { return a.val + b; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(5.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:f1, val:2 })".p())),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"xy".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:f1, val:'x' })".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
        TestWithIsolate::try_run_js(self, c"function f2(a,b) { return this.val + b; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(9.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:f2, val:4 })".p())),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"xy".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({ foo:f2, val:'x' })".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_lookup_call_test_test_info() {
    *RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LookupCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    93,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                93,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                93,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestLookupCallTest>(
                    TestFactoryImpl::<RunJSCallsTestLookupCallTest>::new_run_js_calls_test_lookup_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestLookupCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestLookupCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestLookupCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestLookupCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestLookupCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestLookupCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestLookupCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestLookupCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestLookupCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestLookupCallTestVtable {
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
pub struct RunJSCallsTestMismatchCallTooFewTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestMismatchCallTooFewTest, base: TestWithContext);

impl RunJSCallsTestMismatchCallTooFewTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return foo(a,b); })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function foo(a,b,c) { return a + b + c; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.new_number(4.2)),
            DirectHandle::from_handle(t.new_number(2.3)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"abundefined".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_mismatch_call_too_few_test_test_info() {
    *RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MismatchCallTooFew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 110)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 110), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 110), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestMismatchCallTooFewTest>(TestFactoryImpl::<RunJSCallsTestMismatchCallTooFewTest>::new_run_js_calls_test_mismatch_call_too_few_test())).0).release().cast())
    };
}

impl RunJSCallsTestMismatchCallTooFewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestMismatchCallTooFewTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestMismatchCallTooFewTest),
    pub delete: unsafe fn(*mut RunJSCallsTestMismatchCallTooFewTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestMismatchCallTooFewTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestMismatchCallTooFewTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestMismatchCallTooFewTest),
    pub setup: unsafe fn(*mut RunJSCallsTestMismatchCallTooFewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTestMismatchCallTooFewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSCallsTestMismatchCallTooFewTestVtable {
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
pub struct RunJSCallsTestMismatchCallTooManyTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestMismatchCallTooManyTest, base: TestWithContext);

impl RunJSCallsTestMismatchCallTooManyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return foo(a,b); })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function foo(a) { return a; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.2)),
            DirectHandle::from_handle(t.new_number(4.2)),
            DirectHandle::from_handle(t.new_number(2.3)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_mismatch_call_too_many_test_test_info() {
    *RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MismatchCallTooMany".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 119), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestMismatchCallTooManyTest>(TestFactoryImpl::<RunJSCallsTestMismatchCallTooManyTest>::new_run_js_calls_test_mismatch_call_too_many_test())).0).release().cast())
    };
}

impl RunJSCallsTestMismatchCallTooManyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestMismatchCallTooManyTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestMismatchCallTooManyTest),
    pub delete: unsafe fn(*mut RunJSCallsTestMismatchCallTooManyTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestMismatchCallTooManyTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestMismatchCallTooManyTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestMismatchCallTooManyTest),
    pub setup: unsafe fn(*mut RunJSCallsTestMismatchCallTooManyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTestMismatchCallTooManyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSCallsTestMismatchCallTooManyTestVtable {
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
pub struct RunJSCallsTestConstructorCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestConstructorCallTest, base: TestWithContext);

impl RunJSCallsTestConstructorCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return new foo(a,b).value; })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function foo(a,b) { return { value: a + b + this.c }; }".p());
        TestWithIsolate::try_run_js(self, c"foo.prototype.c = 23;".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(32.0)),
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"xy23".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_constructor_call_test_test_info() {
    *RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstructorCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    128,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                128,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                128,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestConstructorCallTest>(
                    TestFactoryImpl::<RunJSCallsTestConstructorCallTest>::new_run_js_calls_test_constructor_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestConstructorCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestConstructorCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestConstructorCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestConstructorCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestConstructorCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestConstructorCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestConstructorCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestConstructorCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTestConstructorCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSCallsTestConstructorCallTestVtable {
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
pub struct RunJSCallsTestRuntimeCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestRuntimeCallTest, base: TestWithContext);

impl RunJSCallsTestRuntimeCallTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { return %IsJSReceiver(a); })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(4.2)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle_string(t.new_string(c"str".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle_js_object(t.new_object(c"([])".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_runtime_call_test_test_info() {
    *RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RuntimeCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    139,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                139,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                139,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestRuntimeCallTest>(
                    TestFactoryImpl::<RunJSCallsTestRuntimeCallTest>::new_run_js_calls_test_runtime_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestRuntimeCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestRuntimeCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestRuntimeCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestRuntimeCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestRuntimeCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestRuntimeCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestRuntimeCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestRuntimeCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestRuntimeCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestRuntimeCallTestVtable {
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
pub struct RunJSCallsTestEvalCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestEvalCallTest, base: TestWithContext);

impl RunJSCallsTestEvalCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return eval(a); })".p(),
                0
            )
        );
        let g = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(t.function.context().global_proxy()),
            t.isolate,
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle_string(t.new_string(c"17 + 6".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"'Y'; a".p())),
            DirectHandle::from_handle_string(t.new_string(c"'Y'; a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b-val".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"b-val".p())),
            DirectHandle::from_handle_string(t.new_string(c"'Y'; b".p())),
            DirectHandle::from_handle_string(t.new_string(c"b-val".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_direct_handle_js_object(g),
            DirectHandle::from_handle_string(t.new_string(c"this".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_direct_handle_js_object(g),
            DirectHandle::from_handle_string(t.new_string(c"'use strict'; this".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        TestWithIsolate::try_run_js(self, c"eval = function(x) { return x; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"17 + 6".p())),
            DirectHandle::from_handle_string(t.new_string(c"17 + 6".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        TestWithIsolate::try_run_js(self, c"eval = function(x) { return this; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_direct_handle_js_object(g),
            DirectHandle::from_handle_string(t.new_string(c"17 + 6".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        TestWithIsolate::try_run_js(self, c"eval = function(x) { 'use strict'; return this; }".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_string(t.new_string(c"17 + 6".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_CALLS_TEST_EVAL_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_eval_call_test_test_info() {
    *RUN_JS_CALLS_TEST_EVAL_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EvalCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    153,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                153,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                153,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestEvalCallTest>(
                    TestFactoryImpl::<RunJSCallsTestEvalCallTest>::new_run_js_calls_test_eval_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestEvalCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_EVAL_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestEvalCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestEvalCallTest),
    pub delete: unsafe fn(*mut RunJSCallsTestEvalCallTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestEvalCallTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestEvalCallTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestEvalCallTest),
    pub setup: unsafe fn(*mut RunJSCallsTestEvalCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_EVAL_CALL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestEvalCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestEvalCallTestVtable {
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
pub struct RunJSCallsTestReceiverPatchingTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestReceiverPatchingTest, base: TestWithContext);

impl RunJSCallsTestReceiverPatchingTest {
    pub unsafe fn test_body(&self) {
        // TODO(turbofan): Note that this test only checks that the function prologue
        // patches an undefined receiver to the global receiver. If this starts to
        // fail once we fix the calling protocol, just remove this test.
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a) { return this; })".p(), 0)
        );
        let g = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(t.function.context().global_proxy()),
            t.isolate,
        );
        t.check_call_with_object(
            DirectHandle::from_direct_handle_js_object(g),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_receiver_patching_test_test_info() {
    *RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReceiverPatching".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    175,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                175,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                175,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestReceiverPatchingTest>(
                    TestFactoryImpl::<RunJSCallsTestReceiverPatchingTest>::new_run_js_calls_test_receiver_patching_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestReceiverPatchingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestReceiverPatchingTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestReceiverPatchingTest),
    pub delete: unsafe fn(*mut RunJSCallsTestReceiverPatchingTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestReceiverPatchingTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestReceiverPatchingTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestReceiverPatchingTest),
    pub setup: unsafe fn(*mut RunJSCallsTestReceiverPatchingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTestReceiverPatchingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSCallsTestReceiverPatchingTestVtable {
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
pub struct RunJSCallsTestCallEvalTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSCallsTestCallEvalTest, base: TestWithContext);

impl RunJSCallsTestCallEvalTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"var x = 42;(function () {function bar() { return eval('x') };return bar;})();".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(42.0)),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CALL_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_call_eval_test_test_info() {
    *RUN_JS_CALLS_TEST_CALL_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSCallsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CallEval".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    184,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                184,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".p(),
                184,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSCallsTestCallEvalTest>(
                    TestFactoryImpl::<RunJSCallsTestCallEvalTest>::new_run_js_calls_test_call_eval_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSCallsTestCallEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_CALLS_TEST_CALL_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestCallEvalTestVtable {
    pub destroy: unsafe fn(*mut RunJSCallsTestCallEvalTest),
    pub delete: unsafe fn(*mut RunJSCallsTestCallEvalTest),
    pub set_up: unsafe fn(*mut RunJSCallsTestCallEvalTest),
    pub tear_down: unsafe fn(*mut RunJSCallsTestCallEvalTest),
    pub test_body: unsafe fn(*mut RunJSCallsTestCallEvalTest),
    pub setup: unsafe fn(*mut RunJSCallsTestCallEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_CALLS_TEST_CALL_EVAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSCallsTestCallEvalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSCallsTestCallEvalTestVtable {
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
