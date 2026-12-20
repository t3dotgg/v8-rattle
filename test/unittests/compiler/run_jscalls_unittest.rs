// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jscalls-unittest.cc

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
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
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
pub struct RunJSCallsTestSimpleCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestSimpleCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(foo,a) { return foo(a); })".as_ptr(),
                0
            )
        );
        let foo = FunctionTester::new_function(t, c"(function(a) { return a; })".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle_js_function(foo),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.1)),
            DirectHandle::<Object>::from_handle_js_function(foo),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.1)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_js_function(foo),
            DirectHandle::<Object>::from_handle_js_function(foo),
            DirectHandle::<Object>::from_handle_js_function(foo),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function(foo),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba".as_ptr())),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                18,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrRunJSCallsTestSimpleCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestSimpleCallTest>,
                    UniquePtrRunJSCallsTestSimpleCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestSimpleCallTest>::new_run_js_calls_test_simple_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestSimpleCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_SIMPLE_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestSimpleCallTestVtable {
            destroy: RunJSCallsTestSimpleCallTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestSimpleCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestSimpleCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestSimpleCall2Test {
    pub base: TestWithContext,
}

impl RunJSCallsTestSimpleCall2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(foo,a) { return foo(a); })".as_ptr(),
                0
            )
        );
        rt::local!(
            u = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return a; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.1)),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.1)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba".as_ptr())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_simple_call2_test_test_info() {
    *RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleCall2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                28,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                28,
            ),
            UniquePtrRunJSCallsTestSimpleCall2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestSimpleCall2Test>,
                    UniquePtrRunJSCallsTestSimpleCall2Test,
                >(
                    TestFactoryImpl::<RunJSCallsTestSimpleCall2Test>::new_run_js_calls_test_simple_call2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestSimpleCall2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_SIMPLE_CALL2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestSimpleCall2TestVtable {
            destroy: RunJSCallsTestSimpleCall2Test::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestSimpleCall2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestSimpleCall2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestConstCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestConstCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(foo,a) { return foo(a,3); })".as_ptr(),
                0
            )
        );
        rt::local!(
            u = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function (a,b) { return a + b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 6.1)),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.1)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(
                t,
                c"function (a,b) { return a + b; }3".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba".as_ptr())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CONST_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_const_call_test_test_info() {
    *RUN_JS_CALLS_TEST_CONST_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConstCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                38,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrRunJSCallsTestConstCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestConstCallTest>,
                    UniquePtrRunJSCallsTestConstCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestConstCallTest>::new_run_js_calls_test_const_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestConstCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_CONST_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestConstCallTestVtable {
            destroy: RunJSCallsTestConstCallTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestConstCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestConstCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestConstCall2Test {
    pub base: TestWithContext,
}

impl RunJSCallsTestConstCall2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(foo,a) { return foo(a,\"3\"); })".as_ptr(),
                0
            )
        );
        rt::local!(
            u = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function (a,b) { return a + b; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"33".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"3.13".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.1)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(
                t,
                c"function (a,b) { return a + b; }3".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba3".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function((*u).function),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Abba".as_ptr())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CONST_CALL2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_const_call2_test_test_info() {
    *RUN_JS_CALLS_TEST_CONST_CALL2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConstCall2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                49,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrRunJSCallsTestConstCall2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestConstCall2Test>,
                    UniquePtrRunJSCallsTestConstCall2Test,
                >(
                    TestFactoryImpl::<RunJSCallsTestConstCall2Test>::new_run_js_calls_test_const_call2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestConstCall2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_CONST_CALL2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestConstCall2TestVtable {
            destroy: RunJSCallsTestConstCall2Test::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestConstCall2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestConstCall2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestPropertyNamedCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestPropertyNamedCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return a.foo(b,23); })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo(y,z) { return this.x + y + z; }".as_ptr(),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 32.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:foo, x:4 })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xy23".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:foo, x:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:foo, y:0 })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_property_named_call_test_test_info() {
    *RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropertyNamedCall".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 60)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 60), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 60), UniquePtrRunJSCallsTestPropertyNamedCallTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSCallsTestPropertyNamedCallTest>, UniquePtrRunJSCallsTestPropertyNamedCallTest>(TestFactoryImpl::<RunJSCallsTestPropertyNamedCallTest>::new_run_js_calls_test_property_named_call_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSCallsTestPropertyNamedCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_PROPERTY_NAMED_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunJSCallsTestPropertyNamedCallTestVtable {
        destroy: RunJSCallsTestPropertyNamedCallTest::destroy,
        delete: |p0| unsafe {
            RunJSCallsTestPropertyNamedCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSCallsTestPropertyNamedCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestPropertyKeyedCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestPropertyKeyedCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { var f = 'foo'; return a[f](b,23); })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo(y,z) { return this.x + y + z; }".as_ptr(),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 32.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:foo, x:4 })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xy23".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:foo, x:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:foo, y:0 })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_property_keyed_call_test_test_info() {
    *RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropertyKeyedCall".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 71)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 71), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 71), UniquePtrRunJSCallsTestPropertyKeyedCallTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSCallsTestPropertyKeyedCallTest>, UniquePtrRunJSCallsTestPropertyKeyedCallTest>(TestFactoryImpl::<RunJSCallsTestPropertyKeyedCallTest>::new_run_js_calls_test_property_keyed_call_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSCallsTestPropertyKeyedCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_PROPERTY_KEYED_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunJSCallsTestPropertyKeyedCallTestVtable {
        destroy: RunJSCallsTestPropertyKeyedCallTest::destroy,
        delete: |p0| unsafe {
            RunJSCallsTestPropertyKeyedCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSCallsTestPropertyKeyedCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestGlobalCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestGlobalCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return foo(a,b); })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo(a,b) { return a + b + this.c; }".as_ptr(),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var c = 23;".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 32.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xy23".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_global_call_test_test_info() {
    *RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GlobalCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                83,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrRunJSCallsTestGlobalCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestGlobalCallTest>,
                    UniquePtrRunJSCallsTestGlobalCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestGlobalCallTest>::new_run_js_calls_test_global_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestGlobalCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_GLOBAL_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestGlobalCallTestVtable {
            destroy: RunJSCallsTestGlobalCallTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestGlobalCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestGlobalCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestLookupCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestLookupCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { with (a) { return foo(a,b); } })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function f1(a,b) { return a.val + b; }".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:f1, val:2 })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xy".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:f1, val:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function f2(a,b) { return this.val + b; }".as_ptr(),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 9.0)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:f2, val:4 })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xy".as_ptr())),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(
                t,
                c"({ foo:f2, val:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_lookup_call_test_test_info() {
    *RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LookupCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                93,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrRunJSCallsTestLookupCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestLookupCallTest>,
                    UniquePtrRunJSCallsTestLookupCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestLookupCallTest>::new_run_js_calls_test_lookup_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestLookupCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_LOOKUP_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestLookupCallTestVtable {
            destroy: RunJSCallsTestLookupCallTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestLookupCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestLookupCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestMismatchCallTooFewTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestMismatchCallTooFewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return foo(a,b); })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo(a,b,c) { return a + b + c; }".as_ptr(),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.2)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.3)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"abundefined".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_mismatch_call_too_few_test_test_info() {
    *RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MismatchCallTooFew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 110)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 110), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 110), UniquePtrRunJSCallsTestMismatchCallTooFewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSCallsTestMismatchCallTooFewTest>, UniquePtrRunJSCallsTestMismatchCallTooFewTest>(TestFactoryImpl::<RunJSCallsTestMismatchCallTooFewTest>::new_run_js_calls_test_mismatch_call_too_few_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSCallsTestMismatchCallTooFewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_FEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunJSCallsTestMismatchCallTooFewTestVtable {
        destroy: RunJSCallsTestMismatchCallTooFewTest::destroy,
        delete: |p0| unsafe {
            RunJSCallsTestMismatchCallTooFewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSCallsTestMismatchCallTooFewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestMismatchCallTooManyTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestMismatchCallTooManyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return foo(a,b); })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function foo(a) { return a; }".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.2)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.2)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.3)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b".as_ptr())),
        );
    }
}

pub static RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_mismatch_call_too_many_test_test_info() {
    *RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MismatchCallTooMany".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 119)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 119), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(), 119), UniquePtrRunJSCallsTestMismatchCallTooManyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSCallsTestMismatchCallTooManyTest>, UniquePtrRunJSCallsTestMismatchCallTooManyTest>(TestFactoryImpl::<RunJSCallsTestMismatchCallTooManyTest>::new_run_js_calls_test_mismatch_call_too_many_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSCallsTestMismatchCallTooManyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_MISMATCH_CALL_TOO_MANY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunJSCallsTestMismatchCallTooManyTestVtable {
        destroy: RunJSCallsTestMismatchCallTooManyTest::destroy,
        delete: |p0| unsafe {
            RunJSCallsTestMismatchCallTooManyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSCallsTestMismatchCallTooManyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestConstructorCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestConstructorCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return new foo(a,b).value; })".as_ptr(),
                0
            )
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo(a,b) { return { value: a + b + this.c }; }".as_ptr(),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"foo.prototype.c = 23;".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 32.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 5.0)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"xy23".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"y".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::nan(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_constructor_call_test_test_info() {
    *RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConstructorCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                128,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrRunJSCallsTestConstructorCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestConstructorCallTest>,
                    UniquePtrRunJSCallsTestConstructorCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestConstructorCallTest>::new_run_js_calls_test_constructor_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestConstructorCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_CONSTRUCTOR_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunJSCallsTestConstructorCallTestVtable {
        destroy: RunJSCallsTestConstructorCallTest::destroy,
        delete: |p0| unsafe {
            RunJSCallsTestConstructorCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSCallsTestConstructorCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestRuntimeCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestRuntimeCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return %IsJSReceiver(a); })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 4.2)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"str".as_ptr())),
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
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"({})".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"([])".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_runtime_call_test_test_info() {
    *RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RuntimeCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                139,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrRunJSCallsTestRuntimeCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestRuntimeCallTest>,
                    UniquePtrRunJSCallsTestRuntimeCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestRuntimeCallTest>::new_run_js_calls_test_runtime_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestRuntimeCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_RUNTIME_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestRuntimeCallTestVtable {
            destroy: RunJSCallsTestRuntimeCallTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestRuntimeCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestRuntimeCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestEvalCallTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestEvalCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return eval(a); })".as_ptr(),
                0
            )
        );
        let g = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(Context::global_proxy(
                JSFunction::context((*t).function.arrow().arrow()).arrow(),
            )),
            (*t).isolate,
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"17 + 6".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"'Y'; a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"'Y'; a".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b-val".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b-val".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"'Y'; b".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"b-val".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_direct_handle_js_object(g),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"this".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_direct_handle_js_object(g),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"'use strict'; this".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"eval = function(x) { return x; }".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"17 + 6".as_ptr())),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"17 + 6".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"eval = function(x) { return this; }".as_ptr());
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_direct_handle_js_object(g),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"17 + 6".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"eval = function(x) { 'use strict'; return this; }".as_ptr(),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"17 + 6".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_EVAL_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_eval_call_test_test_info() {
    *RUN_JS_CALLS_TEST_EVAL_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EvalCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                153,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                153,
            ),
            UniquePtrRunJSCallsTestEvalCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestEvalCallTest>,
                    UniquePtrRunJSCallsTestEvalCallTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestEvalCallTest>::new_run_js_calls_test_eval_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestEvalCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_EVAL_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestEvalCallTestVtable {
            destroy: RunJSCallsTestEvalCallTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestEvalCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestEvalCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestReceiverPatchingTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestReceiverPatchingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(turbofan): Note that this test only checks that the function prologue
        // patches an undefined receiver to the global receiver. If this starts to
        // fail once we fix the calling protocol, just remove this test.
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a) { return this; })".as_ptr(),
                0
            )
        );
        let g = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(Context::global_proxy(
                JSFunction::context((*t).function.arrow().arrow()).arrow(),
            )),
            (*t).isolate,
        );
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_direct_handle_js_object(g),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_receiver_patching_test_test_info() {
    *RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ReceiverPatching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                175,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrRunJSCallsTestReceiverPatchingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestReceiverPatchingTest>,
                    UniquePtrRunJSCallsTestReceiverPatchingTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestReceiverPatchingTest>::new_run_js_calls_test_receiver_patching_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestReceiverPatchingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_RECEIVER_PATCHING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunJSCallsTestReceiverPatchingTestVtable {
        destroy: RunJSCallsTestReceiverPatchingTest::destroy,
        delete: |p0| unsafe {
            RunJSCallsTestReceiverPatchingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSCallsTestReceiverPatchingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTestCallEvalTest {
    pub base: TestWithContext,
}

impl RunJSCallsTestCallEvalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"var x = 42;(function () {function bar() { return eval('x') };return bar;})();".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 42.0)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"x".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static RUN_JS_CALLS_TEST_CALL_EVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_calls_test_call_eval_test_test_info() {
    *RUN_JS_CALLS_TEST_CALL_EVAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CallEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                184,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrRunJSCallsTestCallEvalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSCallsTestCallEvalTest>,
                    UniquePtrRunJSCallsTestCallEvalTest,
                >(
                    TestFactoryImpl::<RunJSCallsTestCallEvalTest>::new_run_js_calls_test_call_eval_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTestCallEvalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_CALLS_TEST_CALL_EVAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: RunJSCallsTestCallEvalTestVtable {
            destroy: RunJSCallsTestCallEvalTest::destroy,
            delete: |p0| unsafe {
                RunJSCallsTestCallEvalTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSCallsTestCallEvalTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
