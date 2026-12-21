// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/exception-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_message;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::GarbageCollectionType;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAPIExceptionTestExceptionMessageDoesNotKeepContextAliveTest,
    UniquePtrAPIExceptionTestHugeFunctionNameOverflowTest, UniquePtrAPIExceptionTestTryCatchCustomExceptionTest,
    UniquePtrAPIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest,
    UniquePtrAPIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest,
    UniquePtrAPIExceptionTestTryCatchInTryFinallyTest, UniquePtrAPIExceptionTestTryFinallyMessageTest,
    UniquePtrTryCatchNestedTestTryCatchNestedTest, allocator, make_unique,
};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{add_str, add_string, string, strstr};
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::check;
use crate::src::debug::debug_interface::get_function_description;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i8_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_api_exception_test, get_type_id_try_catch_nested_test,
};
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_streq,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest {
    pub base: TestWithIsolate,
}

rt::derives!(APIExceptionTest, base: TestWithIsolate);

impl APIExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_EXCEPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn c_evaluate(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
        TestWithIsolate::try_run_js_isolate(
            info.get_isolate(),
            Ptr::to(&mut info.index(0).to_string(info.get_isolate().get_current_context())).to_local_checked(),
        );
    }

    pub unsafe fn c_evaluate_plain(p0: *const FunctionCallbackInfo<Value>) { Self::c_evaluate(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn c_catcher(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        if info.length() < 1 {
            Ptr::to(&mut info.get_return_value()).set_bool(false);
            return;
        }
        let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
        rt::object!(try_catch = TryCatch::construct(info.get_isolate()));
        let result = TestWithIsolate::try_run_js_isolate(
            info.get_isolate(),
            Ptr::to(&mut info.index(0).to_string(info.get_isolate().get_current_context())).to_local_checked(),
        );
        check!(!try_catch.has_caught() || result.is_empty(), c"!try_catch.HasCaught() || result.IsEmpty()");
        Ptr::to(&mut info.get_return_value()).set_bool(try_catch.has_caught());
    }

    pub unsafe fn c_catcher_plain(p0: *const FunctionCallbackInfo<Value>) { Self::c_catcher(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTest),
    pub delete: unsafe fn(*mut APIExceptionTest),
    pub set_up: unsafe fn(*mut APIExceptionTest),
    pub tear_down: unsafe fn(*mut APIExceptionTest),
    pub test_body: unsafe fn(*mut APIExceptionTest),
    pub setup: unsafe fn(*mut APIExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_VTABLE: rt::Const<(rt::VTable<APIExceptionTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExposeGc {
    pub was_exposed: bool,
}

impl ScopedExposeGc {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { was_exposed: V8_FLAGS.expose_gc.to_value() };
        V8_FLAGS.expose_gc.set(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { V8_FLAGS.expose_gc.set(self.was_exposed); }
}

impl rt::Destroy for ScopedExposeGc {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExposeGc) { ScopedExposeGc::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest, base: APIExceptionTest);

impl APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.i_isolate().heap_mut())
        );
        let _expose_gc = rt::scoped(ScopedExposeGc::new());
        rt::scoped!(Persistent<Context>, weak_context = Persistent::<Context>::new());
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let context = Context::make(
                self.isolate(),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            weak_context.reset_with_isolate(self.isolate(), context.p());
            weak_context.set_weak();
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.isolate().throw_exception(Local::from_local_primitive(undefined(self.isolate())));
        }
        self.isolate().request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
        expect_true_2!(
            weak_context.is_empty(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"weak_context.IsEmpty()",
            79
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExceptionMessageDoesNotKeepContextAlive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 62), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestExceptionMessageDoesNotKeepContextAliveTest>(TestFactoryImpl::<APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest>::new_api_exception_test_exception_message_does_not_keep_context_alive_test())).0).release().cast())
    };
}

impl APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_EXCEPTION_TEST_EXCEPTION_MESSAGE_DOES_NOT_KEEP_CONTEXT_ALIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestExceptionMessageDoesNotKeepContextAliveTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest),
    pub delete: unsafe fn(*mut APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest),
    pub set_up: unsafe fn(*mut APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest),
    pub test_body: unsafe fn(*mut APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest),
    pub setup: unsafe fn(
        *mut APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_EXCEPTION_MESSAGE_DOES_NOT_KEEP_CONTEXT_ALIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestExceptionMessageDoesNotKeepContextAliveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestExceptionMessageDoesNotKeepContextAliveTestVtable {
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
pub struct APIExceptionTestTryCatchCustomExceptionTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestTryCatchCustomExceptionTest, base: APIExceptionTest);

impl APIExceptionTestTryCatchCustomExceptionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        self.try_run_js(c"function CustomError() { this.a = 'b'; }(function f() { throw new CustomError(); })();".p());
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            90
        );
        expect_true_2!(Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut try_catch.exception().to_object(context)).to_local_checked().get(context, Local::from_local(self.new_string(c"a".p())))).to_local_checked().equals(context, Local::from_local(self.new_string(c"b".p())))).from_just_move(), c"../../test/unittests/api/exception-unittest.cc", c"try_catch.Exception() ->ToObject(context) .ToLocalChecked() ->Get(context, NewString(\"a\")) .ToLocalChecked() ->Equals(context, NewString(\"b\")) .FromJust()", 97);
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_custom_exception_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryCatchCustomException".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 82), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestTryCatchCustomExceptionTest>(TestFactoryImpl::<APIExceptionTestTryCatchCustomExceptionTest>::new_api_exception_test_try_catch_custom_exception_test())).0).release().cast())
    };
}

impl APIExceptionTestTryCatchCustomExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchCustomExceptionTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestTryCatchCustomExceptionTest),
    pub delete: unsafe fn(*mut APIExceptionTestTryCatchCustomExceptionTest),
    pub set_up: unsafe fn(*mut APIExceptionTestTryCatchCustomExceptionTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestTryCatchCustomExceptionTest),
    pub test_body: unsafe fn(*mut APIExceptionTestTryCatchCustomExceptionTest),
    pub setup: unsafe fn(*mut APIExceptionTestTryCatchCustomExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestTryCatchCustomExceptionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestTryCatchCustomExceptionTestVtable {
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
pub struct TryCatchNestedTest {
    pub base: TestWithIsolate,
}

rt::derives!(TryCatchNestedTest, base: TestWithIsolate);

impl TryCatchNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRY_CATCH_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn try_catch_nested1_helper(&self, depth: i32) {
        if depth > 0 {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            try_catch.set_verbose(true);
            self.try_catch_nested1_helper(depth - 1);
            expect_true!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                107
            );
            try_catch.re_throw();
        } else {
            self.isolate().throw_exception(Local::from_local(self.new_string(c"E1".p())));
        }
    }

    #[inline]
    pub unsafe fn try_catch_nested2_helper(&self, depth: i32) {
        if depth > 0 {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            try_catch.set_verbose(true);
            self.try_catch_nested2_helper(depth - 1);
            expect_true!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                119
            );
            try_catch.re_throw();
        } else {
            self.try_run_js(c"throw 'E2';".p());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTestVtable {
    pub destroy: unsafe fn(*mut TryCatchNestedTest),
    pub delete: unsafe fn(*mut TryCatchNestedTest),
    pub set_up: unsafe fn(*mut TryCatchNestedTest),
    pub tear_down: unsafe fn(*mut TryCatchNestedTest),
    pub test_body: unsafe fn(*mut TryCatchNestedTest),
    pub setup: unsafe fn(*mut TryCatchNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_CATCH_NESTED_TEST_VTABLE: rt::Const<(rt::VTable<TryCatchNestedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TryCatchNestedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTestTryCatchNestedTest {
    pub base: TryCatchNestedTest,
}

rt::derives!(TryCatchNestedTestTryCatchNestedTest, base: TryCatchNestedTest);

impl TryCatchNestedTestTryCatchNestedTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // Test nested try-catch with a native throw in the end.
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.try_catch_nested1_helper(5);
            expect_true!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                136
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Utf8Value);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"0".p(),
                    c"strcmp(*v8::String::Utf8Value(isolate(), try_catch.Exception()), \"E1\")".p(),
                    Ptr::to(&mut 0),
                    Ptr::to(&mut strcmp(
                        (*{
                            t.p().construct(self.isolate(), try_catch.exception());
                            t.live()
                        })
                        .deref_mut()
                        .raw(),
                        c"E1".as_ptr(),
                    )),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".p(),
                        139,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Test nested try-catch with a JavaScript throw in the end.
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        self.try_catch_nested2_helper(5);
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            146
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, Utf8Value);
            EqHelper::compare::<i32, _, ()>(
                gtest_ar.p(),
                c"0".p(),
                c"strcmp(*v8::String::Utf8Value(isolate(), try_catch.Exception()), \"E2\")".p(),
                Ptr::to(&mut 0),
                Ptr::to(&mut strcmp(
                    (*{
                        t.p().construct(self.isolate(), try_catch.exception());
                        t.live()
                    })
                    .deref_mut()
                    .raw(),
                    c"E2".as_ptr(),
                )),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/exception-unittest.cc".p(),
                    149,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_try_catch_nested_test_try_catch_nested_test_test_info() {
    *TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryCatchNestedTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryCatchNested".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 127)).0), get_type_id_try_catch_nested_test(), SuiteApiResolver::<TryCatchNestedTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 127), SuiteApiResolver::<TryCatchNestedTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryCatchNestedTestTryCatchNestedTest>(TestFactoryImpl::<TryCatchNestedTestTryCatchNestedTest>::new_try_catch_nested_test_try_catch_nested_test())).0).release().cast())
    };
}

impl TryCatchNestedTestTryCatchNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryCatchNestedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryCatchNestedTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTestTryCatchNestedTestVtable {
    pub destroy: unsafe fn(*mut TryCatchNestedTestTryCatchNestedTest),
    pub delete: unsafe fn(*mut TryCatchNestedTestTryCatchNestedTest),
    pub set_up: unsafe fn(*mut TryCatchNestedTestTryCatchNestedTest),
    pub tear_down: unsafe fn(*mut TryCatchNestedTestTryCatchNestedTest),
    pub test_body: unsafe fn(*mut TryCatchNestedTestTryCatchNestedTest),
    pub setup: unsafe fn(*mut TryCatchNestedTestTryCatchNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryCatchNestedTestTryCatchNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryCatchNestedTestTryCatchNestedTestVtable {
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
pub struct APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest, base: APIExceptionTest);

impl APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        self.try_run_js(c"try { throw ''; } catch (e) {}".p());
        expect_true!(
            !try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"!try_catch.HasCaught()",
            159
        );
        self.try_run_js(c"try { throw ''; } finally {}".p());
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            161
        );
        try_catch.reset();
        self.try_run_js(c"(function() {try { throw ''; } finally { return; }})()".p());
        expect_true!(
            !try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"!try_catch.HasCaught()",
            167
        );
        self.try_run_js(c"(function()  { try { throw ''; } finally { throw 0; }})()".p());
        expect_true_2!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            172
        );
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_finally_using_try_catch_handler_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryCatchFinallyUsingTryCatchHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 153)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 153), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 153), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest>(TestFactoryImpl::<APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest>::new_api_exception_test_try_catch_finally_using_try_catch_handler_test())).0).release().cast())
    };
}

impl APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest),
    pub delete: unsafe fn(*mut APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest),
    pub set_up: unsafe fn(*mut APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest),
    pub test_body: unsafe fn(*mut APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest),
    pub setup:
        unsafe fn(*mut APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTestVtable {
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
pub struct APIExceptionTestTryFinallyMessageTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestTryFinallyMessageTest, base: APIExceptionTest);

impl APIExceptionTestTryFinallyMessageTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // Test that the original error message is not lost if there is a
            // recursive call into Javascript is done in the finally block, e.g. to
            // initialize an IC. (crbug.com/129171)
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            // Trigger an IC initialization here.
            let trigger_ic = c"try {                      \n  throw new Error('test'); \n} finally {                \n  var x = 0;               \n  x++;                     \n}                          \n".p();
            self.try_run_js(trigger_ic);
            expect_true!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                192
            );
            let message = try_catch.message();
            expect_true!(
                !message.base.is_empty(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"!message.IsEmpty()",
                194
            );
            expect_eq_2!(
                Ptr::to(&mut 2),
                Ptr::to(&mut Ptr::to(&mut message.get_line_number(context)).from_just_move()),
                i32,
                i32,
                c"2",
                c"message->GetLineNumber(context).FromJust()",
                c"../../test/unittests/api/exception-unittest.cc",
                195
            );
        }
        // Test that the original exception message is indeed overwritten if
        // a new error is thrown in the finally block.
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        // This is the new uncaught error.
        let throw_again = c"try {                       \n  throw new Error('test');  \n} finally {                 \n  var x = 0;                \n  x++;                      \n  throw new Error('again'); \n}                           \n".p();
        self.try_run_js(throw_again);
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            211
        );
        let message = try_catch.message();
        expect_true!(
            !message.base.is_empty(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"!message.IsEmpty()",
            213
        );
        expect_eq_2!(
            Ptr::to(&mut 6),
            Ptr::to(&mut Ptr::to(&mut message.get_line_number(context)).from_just_move()),
            i32,
            i32,
            c"6",
            c"message->GetLineNumber(context).FromJust()",
            c"../../test/unittests/api/exception-unittest.cc",
            214
        );
    }
}

pub static API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_finally_message_test_test_info() {
    *API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryFinallyMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 175), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestTryFinallyMessageTest>(TestFactoryImpl::<APIExceptionTestTryFinallyMessageTest>::new_api_exception_test_try_finally_message_test())).0).release().cast())
    };
}

impl APIExceptionTestTryFinallyMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryFinallyMessageTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestTryFinallyMessageTest),
    pub delete: unsafe fn(*mut APIExceptionTestTryFinallyMessageTest),
    pub set_up: unsafe fn(*mut APIExceptionTestTryFinallyMessageTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestTryFinallyMessageTest),
    pub test_body: unsafe fn(*mut APIExceptionTestTryFinallyMessageTest),
    pub setup: unsafe fn(*mut APIExceptionTestTryFinallyMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestTryFinallyMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestTryFinallyMessageTestVtable {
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

/// Test that a try-finally block doesn't shadow a try-catch block
/// when setting up an external handler.
///
/// BUG(271): Some of the exception propagation does not work on the
/// ARM simulator because the simulator separates the C++ stack and the
/// JS stack.  This test therefore fails on the simulator.  The test is
/// not threaded to allow the threading tests to run on the simulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchInTryFinallyTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestTryCatchInTryFinallyTest, base: APIExceptionTest);

impl APIExceptionTestTryCatchInTryFinallyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let templ = ObjectTemplate::make(self.isolate(), Local::new());
        templ.set_isolate(
            self.isolate(),
            c"CCatcher".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(APIExceptionTest::c_catcher_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(templ),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let result = self.run_js(c"try {  try {    CCatcher('throw 7;');  } finally {  }} catch (e) {}".p());
        expect_true_2!(result.is_true(), c"../../test/unittests/api/exception-unittest.cc", c"result->IsTrue()", 240);
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_in_try_finally_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryCatchInTryFinally".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 225), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestTryCatchInTryFinallyTest>(TestFactoryImpl::<APIExceptionTestTryCatchInTryFinallyTest>::new_api_exception_test_try_catch_in_try_finally_test())).0).release().cast())
    };
}

impl APIExceptionTestTryCatchInTryFinallyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_VTABLE));
        // Test that a try-finally block doesn't shadow a try-catch block
        // when setting up an external handler.
        //
        // BUG(271): Some of the exception propagation does not work on the
        // ARM simulator because the simulator separates the C++ stack and the
        // JS stack.  This test therefore fails on the simulator.  The test is
        // not threaded to allow the threading tests to run on the simulator.
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchInTryFinallyTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestTryCatchInTryFinallyTest),
    pub delete: unsafe fn(*mut APIExceptionTestTryCatchInTryFinallyTest),
    pub set_up: unsafe fn(*mut APIExceptionTestTryCatchInTryFinallyTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestTryCatchInTryFinallyTest),
    pub test_body: unsafe fn(*mut APIExceptionTestTryCatchInTryFinallyTest),
    pub setup: unsafe fn(*mut APIExceptionTestTryCatchInTryFinallyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestTryCatchInTryFinallyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestTryCatchInTryFinallyTestVtable {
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
pub struct APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest, base: APIExceptionTest);

impl APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let templ = ObjectTemplate::make(self.isolate(), Local::new());
        templ.set_isolate(
            self.isolate(),
            c"CEvaluate".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(APIExceptionTest::c_evaluate_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(templ),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        self.try_run_js(c"try {  CEvaluate('throw 1;');} finally {}".p());
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            256
        );
        expect_true!(
            !try_catch.message().base.is_empty(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"!try_catch.Message().IsEmpty()",
            257
        );
        rt::object!(exception_value = Utf8Value::construct(self.isolate(), try_catch.exception()));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp((*exception_value).deref_mut().raw(), c"1".as_ptr())),
            i32,
            i32,
            c"0",
            c"strcmp(*exception_value, \"1\")",
            c"../../test/unittests/api/exception-unittest.cc",
            259
        );
        try_catch.reset();
        self.try_run_js(c"try {  CEvaluate('throw 1;');} finally {  throw 2;}".p());
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"try_catch.HasCaught()",
            267
        );
        expect_true!(
            !try_catch.message().base.is_empty(),
            c"../../test/unittests/api/exception-unittest.cc",
            c"!try_catch.Message().IsEmpty()",
            268
        );
        rt::object!(finally_exception_value = Utf8Value::construct(self.isolate(), try_catch.exception()));
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strcmp((*finally_exception_value).deref_mut().raw(), c"2".as_ptr())),
            i32,
            i32,
            c"0",
            c"strcmp(*finally_exception_value, \"2\")",
            c"../../test/unittests/api/exception-unittest.cc",
            270
        );
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_finally_stores_message_using_try_catch_handler_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryCatchFinallyStoresMessageUsingTryCatchHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 243), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest>(TestFactoryImpl::<APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest>::new_api_exception_test_try_catch_finally_stores_message_using_try_catch_handler_test())).0).release().cast())
    };
}

impl APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest),
    pub delete: unsafe fn(*mut APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest),
    pub set_up: unsafe fn(*mut APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest),
    pub test_body: unsafe fn(*mut APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest),
    pub setup: unsafe fn(
        *mut APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTestVtable {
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

pub unsafe fn print_stack_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::object!(out = ostringstream::construct());
    v8_message::Message::print_current_stack_trace(info.get_isolate(), out.cast(), None);
    rt::temp!(t, string);
    Ptr::to(&mut info.get_return_value()).set_local(
        Ptr::to(&mut String::new_from_utf8(
            info.get_isolate(),
            ({
                out.str(t.p());
                t.live()
            })
            .c_str(),
            NewStringType::Normal,
            -1,
        ))
        .to_local_checked(),
    );
}

pub unsafe fn print_stack_callback_plain(p0: *const FunctionCallbackInfo<Value>) { print_stack_callback(Ptr::new(p0)) }

/// Regression test for https://crbug.com/575539921.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestHugeFunctionNameOverflowTest {
    pub base: APIExceptionTest,
}

rt::derives!(APIExceptionTestHugeFunctionNameOverflowTest, base: APIExceptionTest);

impl APIExceptionTestHugeFunctionNameOverflowTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Build a ConsString close to String::MAX_LENGTH without flattening 512MB.
        let mut make_name = rt::room!(string);
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), String::MAX_LENGTH - 10);
            rt::object!(string, t_2 = add_str(c"'a'.repeat(".p(), t.live()));
            add_string(make_name.p(), t_2, c")".p());
        }
        let _make_name = rt::guard(make_name.p());
        let huge_name = self.run_js(make_name.c_str()).as_string();
        // 1. Native/API JSFunction with an overflowing NativeCodeFunctionSourceString
        // ("function " + name + "() { [native code] }").
        let api_fn = Ptr::to(&mut Function::make(
            context,
            Some(print_stack_callback_plain),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        api_fn.set_name(huge_name);
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(self.new_string(c"apiFn".p())),
            Local::from_local_function(api_fn),
        ))
        .from_just_move();
        // Function.prototype.toString throws range_error.
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            expect_true!(
                self.try_run_js(c"apiFn.toString()".p()).is_empty(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"TryRunJS(\"apiFn.toString()\").IsEmpty()",
                304
            );
            expect_true_2!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                305
            );
        }
        // Object::no_side_effects_to_maybe_string falls back to "[object Function]".
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            expect_true!(
                self.try_run_js(c"Promise.prototype.then.call(apiFn)".p()).is_empty(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"TryRunJS(\"Promise.prototype.then.call(apiFn)\").IsEmpty()",
                311
            );
            expect_true!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                312
            );
            rt::object!(msg = Utf8Value::construct(self.isolate(), try_catch.exception()));
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i8_ptr(c"nullptr".p(), c"strstr(*msg, \"[object Function]\")".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut strstr((*msg).deref_mut(), c"[object Function]".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".p(),
                        314,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // v8::debug::get_function_description falls back without throwing inside
        // DisallowExceptionsDebugOnly.
        let desc = get_function_description(api_fn);
        rt::object!(desc_utf8 = Utf8Value::construct(self.isolate(), Local::from_local(desc)));
        expect_streq!(
            c"function () { [native code] }".p(),
            (*desc_utf8).deref_mut(),
            c"\"function () { [native code] }\"",
            c"*desc_utf8",
            c"../../test/unittests/api/exception-unittest.cc",
            321
        );
        // 2. User JSFunction in a Script whose ScriptOrigin name is huge_name, so
        // append_eval_origin overflows String::MAX_LENGTH without flattening huge_name.
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(huge_name),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        Ptr::to(
            &mut Ptr::to(&mut Script::compile(
                context,
                self.new_string(c"function evalFn(s) { return eval(s); }".p()),
                origin,
            ))
            .to_local_checked()
            .run(context),
        )
        .to_local_checked();
        self.run_js(c"Error.prepareStackTrace = (e, frames) => frames;globalThis.frames = evalFn('new Error().stack');Error.prepareStackTrace = undefined;".p());
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            expect_true!(
                self.try_run_js(c"frames[0].getEvalOrigin()".p()).is_empty(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"TryRunJS(\"frames[0].getEvalOrigin()\").IsEmpty()",
                339
            );
            expect_true_2!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                340
            );
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            expect_true!(
                self.try_run_js(c"frames[0].toString()".p()).is_empty(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"TryRunJS(\"frames[0].toString()\").IsEmpty()",
                344
            );
            expect_true_2!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                345
            );
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            expect_true!(
                self.try_run_js(c"Error.stackTraceLimit = 1; evalFn('new Error()').stack".p()).is_empty(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"TryRunJS(\"Error.stackTraceLimit = 1; evalFn('new Error()').stack\") .IsEmpty()",
                351
            );
            expect_true_2!(
                try_catch.has_caught(),
                c"../../test/unittests/api/exception-unittest.cc",
                c"try_catch.HasCaught()",
                352
            );
        }
        // v8::Message::print_current_stack_trace prints "<error>" for overflowing frames
        // without crashing or tripping DisallowExceptionsDebugOnly.
        let printed = self.run_js(c"evalFn('apiFn()')".p()).as_string();
        rt::object!(printed_utf8 = Utf8Value::construct(self.isolate(), Local::from_local(printed)));
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i8_ptr(c"nullptr".p(), c"strstr(*printed_utf8, \"<error>\")".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut strstr((*printed_utf8).deref_mut(), c"<error>".p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/exception-unittest.cc".p(),
                    359,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_huge_function_name_overflow_test_test_info() {
    *API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"APIExceptionTest".p(), rt::zeroed!(allocator<i8>))).0), c"HugeFunctionNameOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/exception-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_api_exception_test(), SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 284), SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/exception-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAPIExceptionTestHugeFunctionNameOverflowTest>(TestFactoryImpl::<APIExceptionTestHugeFunctionNameOverflowTest>::new_api_exception_test_huge_function_name_overflow_test())).0).release().cast())
    };
}

impl APIExceptionTestHugeFunctionNameOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        APIExceptionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_VTABLE));
        // Regression test for https://crbug.com/575539921.
    }

    #[inline]
    pub unsafe fn destroy(&self) { APIExceptionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestHugeFunctionNameOverflowTestVtable {
    pub destroy: unsafe fn(*mut APIExceptionTestHugeFunctionNameOverflowTest),
    pub delete: unsafe fn(*mut APIExceptionTestHugeFunctionNameOverflowTest),
    pub set_up: unsafe fn(*mut APIExceptionTestHugeFunctionNameOverflowTest),
    pub tear_down: unsafe fn(*mut APIExceptionTestHugeFunctionNameOverflowTest),
    pub test_body: unsafe fn(*mut APIExceptionTestHugeFunctionNameOverflowTest),
    pub setup: unsafe fn(*mut APIExceptionTestHugeFunctionNameOverflowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTestHugeFunctionNameOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: APIExceptionTestHugeFunctionNameOverflowTestVtable {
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
