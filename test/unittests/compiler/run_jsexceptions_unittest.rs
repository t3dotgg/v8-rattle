// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsexceptions-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just};
use crate::include::v8_message::Message;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRunJSExceptionsTestCatchBreakTest, UniquePtrRunJSExceptionsTestCatchCallTest,
    UniquePtrRunJSExceptionsTestCatchNestedTest, UniquePtrRunJSExceptionsTestCatchTest,
    UniquePtrRunJSExceptionsTestDeoptCatchTest, UniquePtrRunJSExceptionsTestDeoptFinallyReThrowTest,
    UniquePtrRunJSExceptionsTestDeoptFinallyReturnTest, UniquePtrRunJSExceptionsTestDeoptTryTest,
    UniquePtrRunJSExceptionsTestFinallyBreakTest, UniquePtrRunJSExceptionsTestFinallyTest,
    UniquePtrRunJSExceptionsTestThrowMessageDirectlyTest, UniquePtrRunJSExceptionsTestThrowMessageIndirectlyTest,
    UniquePtrRunJSExceptionsTestThrowMessagePositionTest, UniquePtrRunJSExceptionsTestThrowTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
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
pub struct RunJSExceptionsTestThrowTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestThrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { if (a) { throw b; } else { return b; }})".as_ptr(),
                0
            )
        );
        FunctionTester::check_throws_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"new Error".as_ptr())),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Throw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                15,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrRunJSExceptionsTestThrowTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestThrowTest>,
                    UniquePtrRunJSExceptionsTestThrowTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestThrowTest>::new_run_js_exceptions_test_throw_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_TEST_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTestThrowTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSExceptionsTestThrowTestVtable {
            destroy: RunJSExceptionsTestThrowTest::destroy,
            delete: |p0| unsafe {
                RunJSExceptionsTestThrowTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSExceptionsTestThrowTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessagePositionTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestThrowMessagePositionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                *TEST_BODY_SRC.p(),
                0
            )
        );
        let context = Isolate::get_current_context(TestWithIsolate::isolate(this as *const TestWithIsolate));
        let mut message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        check_eq!(
            2,
            Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&-1),
            c"2 == message->GetLineNumber(context).FromMaybe(-1)"
        );
        check_eq!(
            40,
            Message::get_start_position(Local::<Message>::arrow(&raw const message)),
            c"40 == message->GetStartPosition()"
        );
        message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        check_eq!(
            3,
            Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&-1),
            c"3 == message->GetLineNumber(context).FromMaybe(-1)"
        );
        check_eq!(
            67,
            Message::get_start_position(Local::<Message>::arrow(&raw const message)),
            c"67 == message->GetStartPosition()"
        );
        message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 3.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
        check_eq!(
            4,
            Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&-1),
            c"4 == message->GetLineNumber(context).FromMaybe(-1)"
        );
        check_eq!(
            95,
            Message::get_start_position(Local::<Message>::arrow(&raw const message)),
            c"95 == message->GetStartPosition()"
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_throw_message_position_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ThrowMessagePosition".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 23)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 23), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 23), UniquePtrRunJSExceptionsTestThrowMessagePositionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSExceptionsTestThrowMessagePositionTest>, UniquePtrRunJSExceptionsTestThrowMessagePositionTest>(TestFactoryImpl::<RunJSExceptionsTestThrowMessagePositionTest>::new_run_js_exceptions_test_throw_message_position_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_SRC: rt::Global<*const i8> = rt::Global::new(c"(function(a, b) {        \n  if (a == 1) throw 1;   \n  if (a == 2) {throw 2}  \n  if (a == 3) {0;throw 3}\n  throw 4;               \n})                       ".as_ptr());

impl RunJSExceptionsTestThrowMessagePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessagePositionTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestThrowMessagePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestThrowMessagePositionTestVtable {
        destroy: RunJSExceptionsTestThrowMessagePositionTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestThrowMessagePositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestThrowMessagePositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessageDirectlyTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestThrowMessageDirectlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_BODY_SRC.p(),
                0
            )
        );
        let context = Isolate::get_current_context(TestWithIsolate::isolate(this as *const TestWithIsolate));
        let t_2 = just::<bool>(true);
        let mut message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Wat?".as_ptr())),
        );
        check!(
            Maybe::<bool>::eq(
                &raw const t_2,
                &Value::equals(
                    Local::<String>::arrow(&Message::get(Local::<Message>::arrow(&raw const message))) as *const Value,
                    context,
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"Uncaught Error: Wat?".as_ptr()
                    ))
                )
            ),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Error: Wat?\"))"
        );
        message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Kaboom!".as_ptr())),
        );
        check!(
            Maybe::<bool>::eq(
                &raw const t_2,
                &Value::equals(
                    Local::<String>::arrow(&Message::get(Local::<Message>::arrow(&raw const message))) as *const Value,
                    context,
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"Uncaught Kaboom!".as_ptr()
                    ))
                )
            ),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Kaboom!\"))"
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_throw_message_directly_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ThrowMessageDirectly".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 48)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 48), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 48), UniquePtrRunJSExceptionsTestThrowMessageDirectlyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSExceptionsTestThrowMessageDirectlyTest>, UniquePtrRunJSExceptionsTestThrowMessageDirectlyTest>(TestFactoryImpl::<RunJSExceptionsTestThrowMessageDirectlyTest>::new_run_js_exceptions_test_throw_message_directly_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_BODY_SRC: rt::Global<*const i8> =
    rt::Global::new(c"(function(a, b) {  if (a) { throw b; } else { throw new Error(b); }})".as_ptr());

impl RunJSExceptionsTestThrowMessageDirectlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessageDirectlyTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestThrowMessageDirectlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestThrowMessageDirectlyTestVtable {
        destroy: RunJSExceptionsTestThrowMessageDirectlyTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestThrowMessageDirectlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestThrowMessageDirectlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessageIndirectlyTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestThrowMessageIndirectlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_BODY_SRC.p(),
                0
            )
        );
        let context = Isolate::get_current_context(TestWithIsolate::isolate(this as *const TestWithIsolate));
        let t_2 = just::<bool>(true);
        let mut message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Wat?".as_ptr())),
        );
        check!(
            Maybe::<bool>::eq(
                &raw const t_2,
                &Value::equals(
                    Local::<String>::arrow(&Message::get(Local::<Message>::arrow(&raw const message))) as *const Value,
                    context,
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"Uncaught Error: Wat?".as_ptr()
                    ))
                )
            ),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Error: Wat?\"))"
        );
        message = FunctionTester::check_throws_return_message_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"Kaboom!".as_ptr())),
        );
        check!(
            Maybe::<bool>::eq(
                &raw const t_2,
                &Value::equals(
                    Local::<String>::arrow(&Message::get(Local::<Message>::arrow(&raw const message))) as *const Value,
                    context,
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"Uncaught Kaboom!".as_ptr()
                    ))
                )
            ),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Kaboom!\"))"
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_throw_message_indirectly_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ThrowMessageIndirectly".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 66)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 66), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 66), UniquePtrRunJSExceptionsTestThrowMessageIndirectlyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSExceptionsTestThrowMessageIndirectlyTest>, UniquePtrRunJSExceptionsTestThrowMessageIndirectlyTest>(TestFactoryImpl::<RunJSExceptionsTestThrowMessageIndirectlyTest>::new_run_js_exceptions_test_throw_message_indirectly_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_BODY_SRC: rt::Global<*const i8> = rt::Global::new(c"(function(a, b) {  try {    if (a) { throw b; } else { throw new Error(b); }  } finally {    try { throw 'clobber'; } catch (e) { 'unclobber'; }  }})".as_ptr());

impl RunJSExceptionsTestThrowMessageIndirectlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessageIndirectlyTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestThrowMessageIndirectlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestThrowMessageIndirectlyTestVtable {
        destroy: RunJSExceptionsTestThrowMessageIndirectlyTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestThrowMessageIndirectlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestThrowMessageIndirectlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  try {    r += 'A-';    throw 'B-';  } catch (e) {    r += e;  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-".as_ptr())),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Catch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                88,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrRunJSExceptionsTestCatchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestCatchTest>,
                    UniquePtrRunJSExceptionsTestCatchTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestCatchTest>::new_run_js_exceptions_test_catch_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTestCatchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSExceptionsTestCatchTestVtable {
            destroy: RunJSExceptionsTestCatchTest::destroy,
            delete: |p0| unsafe {
                RunJSExceptionsTestCatchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSExceptionsTestCatchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchNestedTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestCatchNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  try {    r += 'A-';    throw 'C-';  } catch (e) {    try {      throw 'B-';    } catch (e) {      r += e;    }    r += e;  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-C-".as_ptr())),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_nested_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CatchNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                105,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrRunJSExceptionsTestCatchNestedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestCatchNestedTest>,
                    UniquePtrRunJSExceptionsTestCatchNestedTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestCatchNestedTest>::new_run_js_exceptions_test_catch_nested_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestCatchNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchNestedTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestCatchNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestCatchNestedTestVtable {
        destroy: RunJSExceptionsTestCatchNestedTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestCatchNestedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestCatchNestedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchBreakTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestCatchBreakTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  L: try {    r += 'A-';    if (a) break L;    r += 'B-';    throw 'C-';  } catch (e) {    if (b) break L;    r += e;  }  r += 'D-';  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-D-".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-D-".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-C-D-".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_break_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CatchBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                127,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrRunJSExceptionsTestCatchBreakTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestCatchBreakTest>,
                    UniquePtrRunJSExceptionsTestCatchBreakTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestCatchBreakTest>::new_run_js_exceptions_test_catch_break_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestCatchBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchBreakTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestCatchBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestCatchBreakTestVtable {
        destroy: RunJSExceptionsTestCatchBreakTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestCatchBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestCatchBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchCallTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestCatchCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(fun) {  var r = '-';  try {    r += 'A-';    return r + 'B-' + fun();  } catch (e) {    r += e;  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function thrower() { throw 'T-'; }".as_ptr());
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-T-".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function(FunctionTester::new_function(t, c"thrower".as_ptr())),
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function returner() { return 'R-'; }".as_ptr());
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-R-".as_ptr())),
            DirectHandle::<Object>::from_handle_js_function(FunctionTester::new_function(t, c"returner".as_ptr())),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_call_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CatchCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                150,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrRunJSExceptionsTestCatchCallTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestCatchCallTest>,
                    UniquePtrRunJSExceptionsTestCatchCallTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestCatchCallTest>::new_run_js_exceptions_test_catch_call_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestCatchCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestCatchCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestCatchCallTestVtable {
        destroy: RunJSExceptionsTestCatchCallTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestCatchCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestCatchCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestFinallyTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestFinallyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {  var r = '-';  try {    r += 'A-';  } finally {    r += 'B-';  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-".as_ptr())),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_finally_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Finally".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                170,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrRunJSExceptionsTestFinallyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestFinallyTest>,
                    UniquePtrRunJSExceptionsTestFinallyTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestFinallyTest>::new_run_js_exceptions_test_finally_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestFinallyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestFinallyTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestFinallyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTestFinallyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSExceptionsTestFinallyTestVtable {
            destroy: RunJSExceptionsTestFinallyTest::destroy,
            delete: |p0| unsafe {
                RunJSExceptionsTestFinallyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunJSExceptionsTestFinallyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestFinallyBreakTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestFinallyBreakTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  L: try {    r += 'A-';    if (a) return r;    r += 'B-';    if (b) break L;    r += 'C-';  } finally {    r += 'D-';  }  return r;})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-D-".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::true_value(t)),
        );
        FunctionTester::check_call_with_a_and_b(
            t,
            DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(t, c"-A-B-C-D-".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::false_value(t)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_finally_break_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FinallyBreak".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 186)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 186), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 186), UniquePtrRunJSExceptionsTestFinallyBreakTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSExceptionsTestFinallyBreakTest>, UniquePtrRunJSExceptionsTestFinallyBreakTest>(TestFactoryImpl::<RunJSExceptionsTestFinallyBreakTest>::new_run_js_exceptions_test_finally_break_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSExceptionsTestFinallyBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestFinallyBreakTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestFinallyBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestFinallyBreakTestVtable {
        destroy: RunJSExceptionsTestFinallyBreakTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestFinallyBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestFinallyBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptTryTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestDeoptTryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    %DeoptimizeFunction(f);    throw a;  } catch (e) {    return e + 1;  }})"
                .as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_try_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DeoptTry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                208,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrRunJSExceptionsTestDeoptTryTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestDeoptTryTest>,
                    UniquePtrRunJSExceptionsTestDeoptTryTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestDeoptTryTest>::new_run_js_exceptions_test_deopt_try_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestDeoptTryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptTryTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptTryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestDeoptTryTestVtable {
        destroy: RunJSExceptionsTestDeoptTryTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestDeoptTryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestDeoptTryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptCatchTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestDeoptCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    throw a;  } catch (e) {    %DeoptimizeFunction(f);    return e + 1;  }})"
                .as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_catch_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DeoptCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                223,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                223,
            ),
            UniquePtrRunJSExceptionsTestDeoptCatchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunJSExceptionsTestDeoptCatchTest>,
                    UniquePtrRunJSExceptionsTestDeoptCatchTest,
                >(
                    TestFactoryImpl::<RunJSExceptionsTestDeoptCatchTest>::new_run_js_exceptions_test_deopt_catch_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTestDeoptCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptCatchTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestDeoptCatchTestVtable {
        destroy: RunJSExceptionsTestDeoptCatchTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestDeoptCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestDeoptCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptFinallyReturnTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestDeoptFinallyReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    throw a;  } finally {    %DeoptimizeFunction(f);    return a + 1;  }})"
                .as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_finally_return_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DeoptFinallyReturn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 238)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 238), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 238), UniquePtrRunJSExceptionsTestDeoptFinallyReturnTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSExceptionsTestDeoptFinallyReturnTest>, UniquePtrRunJSExceptionsTestDeoptFinallyReturnTest>(TestFactoryImpl::<RunJSExceptionsTestDeoptFinallyReturnTest>::new_run_js_exceptions_test_deopt_finally_return_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSExceptionsTestDeoptFinallyReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptFinallyReturnTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptFinallyReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestDeoptFinallyReturnTestVtable {
        destroy: RunJSExceptionsTestDeoptFinallyReturnTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestDeoptFinallyReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestDeoptFinallyReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptFinallyReThrowTest {
    pub base: TestWithContext,
}

impl RunJSExceptionsTestDeoptFinallyReThrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    throw a;  } finally {    %DeoptimizeFunction(f);  }})".as_ptr();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), src, 0));
        FunctionTester::check_throws_with_b(
            t,
            DirectHandle::<Object>::from_handle_js_object(FunctionTester::new_object(t, c"new Error".as_ptr())),
            DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_finally_re_throw_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DeoptFinallyReThrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 253)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 253), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(), 253), UniquePtrRunJSExceptionsTestDeoptFinallyReThrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunJSExceptionsTestDeoptFinallyReThrowTest>, UniquePtrRunJSExceptionsTestDeoptFinallyReThrowTest>(TestFactoryImpl::<RunJSExceptionsTestDeoptFinallyReThrowTest>::new_run_js_exceptions_test_deopt_finally_re_throw_test())).0) as *mut TestFactoryBase)
    };
}

impl RunJSExceptionsTestDeoptFinallyReThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptFinallyReThrowTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptFinallyReThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTestDeoptFinallyReThrowTestVtable {
        destroy: RunJSExceptionsTestDeoptFinallyReThrowTest::destroy,
        delete: |p0| unsafe {
            RunJSExceptionsTestDeoptFinallyReThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSExceptionsTestDeoptFinallyReThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
