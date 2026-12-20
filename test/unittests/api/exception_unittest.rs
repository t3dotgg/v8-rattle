// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/exception-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_message;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{NewStringType, String, Utf8Value, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAPIExceptionTestExceptionMessageDoesNotKeepContextAliveTest,
    UniquePtrAPIExceptionTestHugeFunctionNameOverflowTest, UniquePtrAPIExceptionTestTryCatchCustomExceptionTest,
    UniquePtrAPIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest,
    UniquePtrAPIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest,
    UniquePtrAPIExceptionTestTryCatchInTryFinallyTest, UniquePtrAPIExceptionTestTryFinallyMessageTest,
    UniquePtrTryCatchNestedTestTryCatchNestedTest, allocator, make_unique,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, add_move_str, add_str_move, basic_string, strstr};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::check;
use crate::src::debug::debug_interface::get_function_description;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i8_ptr_mutrtcvoid;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_api_exception_test, get_type_id_try_catch_nested_test,
};
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl APIExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const API_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn c_evaluate(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js_isolate(FunctionCallbackInfo::<Value>::get_isolate(info), MaybeLocal::<String>::to_local_checked(&mut Value::to_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)))));
    }

    #[inline]
    pub unsafe fn c_catcher(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            ReturnValue::<Value>::set_bool(&mut FunctionCallbackInfo::<Value>::get_return_value(info), false);
            return;
        }
        let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
        rt::object!(try_catch = TryCatch::construct(FunctionCallbackInfo::<Value>::get_isolate(info)));
        let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js_isolate(FunctionCallbackInfo::<Value>::get_isolate(info), MaybeLocal::<String>::to_local_checked(&mut Value::to_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)))));
        check!(!TryCatch::has_caught(try_catch) || result.is_empty(), c"!try_catch.HasCaught() || result.IsEmpty()");
        ReturnValue::<Value>::set_bool(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            TryCatch::has_caught(try_catch),
        );
    }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestVtable {
        destroy: APIExceptionTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        let this = Self { was_exposed: (*V8_FLAGS.p()).expose_gc.to_bool() };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, (*this).was_exposed);
    }
}

impl rt::Destroy for ScopedExposeGc {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExposeGc) { ScopedExposeGc::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest {
    pub base: APIExceptionTest,
}

impl APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let _expose_gc = rt::scoped(ScopedExposeGc::new());
        rt::scoped!(Persistent<Context>, weak_context = Persistent::<Context>::new());
        {
            let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            PersistentBase::<Context>::reset_with_isolate(&raw mut weak_context.base, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const context);
            PersistentBase::<Context>::set_weak(&raw mut weak_context.base);
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            Isolate::throw_exception(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
        }
        Isolate::request_garbage_collection_for_testing(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            GarbageCollectionType::FullGarbageCollection,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak_context.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_context.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestExceptionMessageDoesNotKeepContextAliveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExceptionMessageDoesNotKeepContextAlive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrAPIExceptionTestExceptionMessageDoesNotKeepContextAliveTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest>,
                >(TestFactoryImplVtable::<
                    APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest,
                >::new_api_exception_test_exception_message_does_not_keep_context_alive_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_EXCEPTION_MESSAGE_DOES_NOT_KEEP_CONTEXT_ALIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestExceptionMessageDoesNotKeepContextAliveTestVtable {
        destroy: APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestExceptionMessageDoesNotKeepContextAliveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchCustomExceptionTest {
    pub base: APIExceptionTest,
}

impl APIExceptionTestTryCatchCustomExceptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function CustomError() { this.a = 'b'; }(function f() { throw new CustomError(); })();".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                            Local::<Object>::arrow(&MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
                                Local::<Value>::arrow(&TryCatch::exception(try_catch)),
                                context
                            ))),
                            context,
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"a".as_ptr()
                            ))
                        ))),
                        context,
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"b".as_ptr()
                        ))
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"try_catch.Exception() ->ToObject(context) .ToLocalChecked() ->Get(context, NewString(\"a\")) .ToLocalChecked() ->Equals(context, NewString(\"b\")) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_custom_exception_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestTryCatchCustomExceptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryCatchCustomException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrAPIExceptionTestTryCatchCustomExceptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<APIExceptionTestTryCatchCustomExceptionTest>>(TestFactoryImplVtable::<APIExceptionTestTryCatchCustomExceptionTest>::new_api_exception_test_try_catch_custom_exception_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestTryCatchCustomExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_TRY_CATCH_CUSTOM_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestTryCatchCustomExceptionTestVtable {
        destroy: APIExceptionTestTryCatchCustomExceptionTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestTryCatchCustomExceptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestTryCatchCustomExceptionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TryCatchNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const TRY_CATCH_NESTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn try_catch_nested1_helper(this: *mut Self, depth: i32) {
        if depth > 0 {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            TryCatch::set_verbose(try_catch, true);
            Self::try_catch_nested1_helper(this, depth - 1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            107,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            TryCatch::re_throw(try_catch);
        } else {
            Isolate::throw_exception(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"E1".as_ptr())));
        }
    }

    #[inline]
    pub unsafe fn try_catch_nested2_helper(this: *mut Self, depth: i32) {
        if depth > 0 {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            TryCatch::set_verbose(try_catch, true);
            Self::try_catch_nested2_helper(this, depth - 1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            119,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            TryCatch::re_throw(try_catch);
        } else {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"throw 'E2';".as_ptr());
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
        type_info: std::ptr::null(),
        slots: TryCatchNestedTestVtable {
            destroy: TryCatchNestedTest::destroy,
            delete: |p0| unsafe {
                TryCatchNestedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTestTryCatchNestedTest {
    pub base: TryCatchNestedTest,
}

impl TryCatchNestedTestTryCatchNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // Test nested try-catch with a native throw in the end.
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            TryCatchNestedTest::try_catch_nested1_helper(this as *mut TryCatchNestedTest, 5);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            136,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Utf8Value);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"strcmp(*v8::String::Utf8Value(isolate(), try_catch.Exception()), \"E1\")".as_ptr(),
                        &0,
                        &strcmp(
                            Utf8Value::deref({
                                Utf8Value::construct(
                                    t.p(),
                                    WithIsolateScopeMixinVtable::<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >::isolate(
                                        this as *const WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    ),
                                    TryCatch::exception(try_catch),
                                );
                                t.live()
                            }),
                            c"E1".as_ptr(),
                        ),
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            139,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Test nested try-catch with a JavaScript throw in the end.
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            TryCatchNestedTest::try_catch_nested2_helper(this as *mut TryCatchNestedTest, 5);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            146,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Utf8Value);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"strcmp(*v8::String::Utf8Value(isolate(), try_catch.Exception()), \"E2\")".as_ptr(),
                        &0,
                        &strcmp(
                            Utf8Value::deref({
                                Utf8Value::construct(
                                    t.p(),
                                    WithIsolateScopeMixinVtable::<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >::isolate(
                                        this as *const WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    ),
                                    TryCatch::exception(try_catch),
                                );
                                t.live()
                            }),
                            c"E2".as_ptr(),
                        ),
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_try_catch_nested_test_try_catch_nested_test_test_info() {
    *TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryCatchNestedTestTryCatchNestedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TryCatchNestedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryCatchNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_try_catch_nested_test(),
            SuiteApiResolver::<TryCatchNestedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<TryCatchNestedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrTryCatchNestedTestTryCatchNestedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryCatchNestedTestTryCatchNestedTest>>(TestFactoryImplVtable::<TryCatchNestedTestTryCatchNestedTest>::new_try_catch_nested_test_try_catch_nested_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryCatchNestedTestTryCatchNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryCatchNestedTest::construct(this as *mut TryCatchNestedTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_CATCH_NESTED_TEST_TRY_CATCH_NESTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TryCatchNestedTest::destroy(this as *mut TryCatchNestedTest); }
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
    type_info: std::ptr::null(),
    slots: TryCatchNestedTestTryCatchNestedTestVtable {
        destroy: TryCatchNestedTestTryCatchNestedTest::destroy,
        delete: |p0| unsafe {
            TryCatchNestedTestTryCatchNestedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryCatchNestedTestTryCatchNestedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest {
    pub base: APIExceptionTest,
}

impl APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"try { throw ''; } catch (e) {}".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"try { throw ''; } finally {}".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        TryCatch::reset(try_catch);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"(function() {try { throw ''; } finally { return; }})()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"(function()  { try { throw ''; } finally { throw 0; }})()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_finally_using_try_catch_handler_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryCatchFinallyUsingTryCatchHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                153,
            ),
            UniquePtrAPIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest>>(TestFactoryImplVtable::<APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest>::new_api_exception_test_try_catch_finally_using_try_catch_handler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_TRY_CATCH_FINALLY_USING_TRY_CATCH_HANDLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTestVtable {
        destroy: APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestTryCatchFinallyUsingTryCatchHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryFinallyMessageTest {
    pub base: APIExceptionTest,
}

impl APIExceptionTestTryFinallyMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // Test that the original error message is not lost if there is a
            // recursive call into Javascript is done in the finally block, e.g. to
            // initialize an IC. (crbug.com/129171)
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            // Trigger an IC initialization here.
            let trigger_ic: *const i8 = c"try {                      \n  throw new Error('test'); \n} finally {                \n  var x = 0;               \n  x++;                     \n}                          \n".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, trigger_ic);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            192,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let message = TryCatch::message(try_catch);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!message.base.base.is_empty()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            194,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!message.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"2".as_ptr(),
                    c"message->GetLineNumber(context).FromJust()".as_ptr(),
                    &2,
                    &Maybe::<i32>::from_just_mut(&mut v8_message::Message::get_line_number(
                        Local::<v8_message::Message>::arrow(&raw const message),
                        context,
                    )),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            195,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // Test that the original exception message is indeed overwritten if
            // a new error is thrown in the finally block.
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            // This is the new uncaught error.
            let throw_again: *const i8 = c"try {                       \n  throw new Error('test');  \n} finally {                 \n  var x = 0;                \n  x++;                      \n  throw new Error('again'); \n}                           \n".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, throw_again);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            211,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let message = TryCatch::message(try_catch);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!message.base.base.is_empty()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            213,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!message.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"6".as_ptr(),
                    c"message->GetLineNumber(context).FromJust()".as_ptr(),
                    &6,
                    &Maybe::<i32>::from_just_mut(&mut v8_message::Message::get_line_number(
                        Local::<v8_message::Message>::arrow(&raw const message),
                        context,
                    )),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            214,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_finally_message_test_test_info() {
    *API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestTryFinallyMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryFinallyMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrAPIExceptionTestTryFinallyMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<APIExceptionTestTryFinallyMessageTest>>(TestFactoryImplVtable::<APIExceptionTestTryFinallyMessageTest>::new_api_exception_test_try_finally_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestTryFinallyMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_TRY_FINALLY_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestTryFinallyMessageTestVtable {
        destroy: APIExceptionTestTryFinallyMessageTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestTryFinallyMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestTryFinallyMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl APIExceptionTestTryCatchInTryFinallyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_isolate(Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"CCatcher".as_ptr(), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(APIExceptionTest::c_catcher), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(templ),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"try {  try {    CCatcher('throw 7;');  } finally {  }} catch (e) {}".as_ptr(),
            );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_true(Local::<Value>::arrow(
                        &raw const result
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsTrue()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_in_try_finally_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestTryCatchInTryFinallyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryCatchInTryFinally".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrAPIExceptionTestTryCatchInTryFinallyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<APIExceptionTestTryCatchInTryFinallyTest>>(TestFactoryImplVtable::<APIExceptionTestTryCatchInTryFinallyTest>::new_api_exception_test_try_catch_in_try_finally_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestTryCatchInTryFinallyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_TRY_CATCH_IN_TRY_FINALLY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that a try-finally block doesn't shadow a try-catch block
        // when setting up an external handler.
        //
        // BUG(271): Some of the exception propagation does not work on the
        // ARM simulator because the simulator separates the C++ stack and the
        // JS stack.  This test therefore fails on the simulator.  The test is
        // not threaded to allow the threading tests to run on the simulator.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestTryCatchInTryFinallyTestVtable {
        destroy: APIExceptionTestTryCatchInTryFinallyTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestTryCatchInTryFinallyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestTryCatchInTryFinallyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest {
    pub base: APIExceptionTest,
}

impl APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_isolate(Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"CEvaluate".as_ptr(), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(APIExceptionTest::c_evaluate), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(templ),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"try {  CEvaluate('throw 1;');} finally {}".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        256,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!TryCatch::message(try_catch).base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.Message().IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::object!(exception_value = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), TryCatch::exception(try_catch)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(*exception_value, \"1\")".as_ptr(),
                &0,
                &strcmp(Utf8Value::deref(exception_value), c"1".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TryCatch::reset(try_catch);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"try {  CEvaluate('throw 1;');} finally {  throw 2;}".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!TryCatch::message(try_catch).base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.Message().IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::object!(finally_exception_value = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), TryCatch::exception(try_catch)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(*finally_exception_value, \"2\")".as_ptr(),
                &0,
                &strcmp(Utf8Value::deref(finally_exception_value), c"2".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_try_catch_finally_stores_message_using_try_catch_handler_test_test_info() {
    *API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryCatchFinallyStoresMessageUsingTryCatchHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrAPIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest>>(TestFactoryImplVtable::<APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest>::new_api_exception_test_try_catch_finally_stores_message_using_try_catch_handler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_TRY_CATCH_FINALLY_STORES_MESSAGE_USING_TRY_CATCH_HANDLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTestVtable {
        destroy: APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestTryCatchFinallyStoresMessageUsingTryCatchHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn print_stack_callback(info: *const FunctionCallbackInfo<Value>) {
    rt::object!(out = basic_ostringstream::construct());
    v8_message::Message::print_current_stack_trace(
        FunctionCallbackInfo::<Value>::get_isolate(info),
        out as *mut basic_ostream,
        None,
    );
    {
        rt::temp!(t, basic_string<i8>);
        ReturnValue::<Value>::set_local::<String>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), out);
                    t.live()
                }),
                NewStringType::Normal,
                -1,
            )),
        );
    }
}

/// Regression test for https://crbug.com/575539921.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTestHugeFunctionNameOverflowTest {
    pub base: APIExceptionTest,
}

impl APIExceptionTestHugeFunctionNameOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Build a ConsString close to String::MAX_LENGTH without flattening 512MB.
        let mut make_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"'a'.repeat(".as_ptr(), {
                to_string(t.p(), String::MAX_LENGTH - 10);
                t.live()
            });
            add_move_str(&raw mut make_name, t_2.live(), c")".as_ptr());
        }
        let _make_name = rt::guard(&raw mut make_name);
        let huge_name =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                <basic_string<i8>>::c_str(&raw const make_name),
            )
            .as_string();
        // 1. Native/API JSFunction with an overflowing NativeCodeFunctionSourceString
        // ("function " + name + "() { [native code] }").
        let api_fn = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            context,
            Some(print_stack_callback),
            Local::<Data>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ));
        Function::set_name(Local::<Function>::arrow(&raw const api_fn), huge_name);
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"apiFn".as_ptr(),
            )),
            Local::<Value>::from_local_function(api_fn),
        ));
        // Function.prototype.toString throws range_error.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::try_run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"apiFn.toString()".as_ptr()
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            304,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"apiFn.toString()\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            305,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // Object::no_side_effects_to_maybe_string falls back to "[object Function]".
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::try_run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"Promise.prototype.then.call(apiFn)".as_ptr()
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            311,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"Promise.prototype.then.call(apiFn)\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            312,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            rt::object!(msg = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), TryCatch::exception(try_catch)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_i8_ptr_mutrtcvoid(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"strstr(*msg, \"[object Function]\")".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &strstr(Utf8Value::deref(msg), c"[object Function]".as_ptr()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            314,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // v8::debug::get_function_description falls back without throwing inside
        // DisallowExceptionsDebugOnly.
        let desc = get_function_description(api_fn);
        rt::object!(desc_utf8 = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local(desc)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"function () { [native code] }\"".as_ptr(),
                c"*desc_utf8".as_ptr(),
                c"function () { [native code] }".as_ptr(),
                Utf8Value::deref(desc_utf8),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 2. User JSFunction in a Script whose ScriptOrigin name is huge_name, so
        // append_eval_origin overflows String::MAX_LENGTH without flattening huge_name.
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(huge_name),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        MaybeLocal::<Value>::to_local_checked(
            &mut Script::run(
                Local::<Script>::arrow(
                    &MaybeLocal::<Script>::to_local_checked(
                        &mut Script::compile(
                            context,
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"function evalFn(s) { return eval(s); }".as_ptr(),
                            ),
                            origin,
                        ),
                    ),
                ),
                context,
            ),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Error.prepareStackTrace = (e, frames) => frames;globalThis.frames = evalFn('new Error().stack');Error.prepareStackTrace = undefined;".as_ptr());
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::try_run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"frames[0].getEvalOrigin()".as_ptr()
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            339,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"frames[0].getEvalOrigin()\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            340,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::try_run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"frames[0].toString()".as_ptr()
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            344,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"frames[0].toString()\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            345,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::try_run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"Error.stackTraceLimit = 1; evalFn('new Error()').stack".as_ptr()
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            351,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"Error.stackTraceLimit = 1; evalFn('new Error()').stack\") .IsEmpty()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            352,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // v8::Message::print_current_stack_trace prints "<error>" for overflowing frames
        // without crashing or tripping DisallowExceptionsDebugOnly.
        let printed =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"evalFn('apiFn()')".as_ptr(),
            )
            .as_string();
        rt::object!(printed_utf8 = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local(printed)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i8_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"strstr(*printed_utf8, \"<error>\")".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &strstr(Utf8Value::deref(printed_utf8), c"<error>".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_api_exception_test_huge_function_name_overflow_test_test_info() {
    *API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAPIExceptionTestHugeFunctionNameOverflowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HugeFunctionNameOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            get_type_id_api_exception_test(),
            SuiteApiResolver::<APIExceptionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<APIExceptionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                284,
            ),
            UniquePtrAPIExceptionTestHugeFunctionNameOverflowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<APIExceptionTestHugeFunctionNameOverflowTest>>(TestFactoryImplVtable::<APIExceptionTestHugeFunctionNameOverflowTest>::new_api_exception_test_huge_function_name_overflow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTestHugeFunctionNameOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        APIExceptionTest::construct(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const API_EXCEPTION_TEST_HUGE_FUNCTION_NAME_OVERFLOW_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://crbug.com/575539921.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { APIExceptionTest::destroy(this as *mut APIExceptionTest); }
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
    type_info: std::ptr::null(),
    slots: APIExceptionTestHugeFunctionNameOverflowTestVtable {
        destroy: APIExceptionTestHugeFunctionNameOverflowTest::destroy,
        delete: |p0| unsafe {
            APIExceptionTestHugeFunctionNameOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: APIExceptionTestHugeFunctionNameOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
