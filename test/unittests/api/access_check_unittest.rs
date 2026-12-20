// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/access-check-unittest.cc

use crate::include::v8_callbacks::AccessType;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DONT_DELETE, NONE, Object, SideEffectType};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, Template, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest,
    UniquePtrAccessCheckTestAccessCheckWithInterceptorTest,
    UniquePtrAccessCheckTestCallFunctionWithRemoteContextReceiverTest,
    UniquePtrAccessCheckTestGetOwnPropertyDescriptorTest, UniquePtrAccessCheckTestNewRemoteContextTest,
    UniquePtrAccessCheckTestNewRemoteInstanceTest,
    UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest,
    UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::debug::debug::{BreakPointKind, Debug};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::is_js_function_heap_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_access_check_test, get_type_id_access_regression_test,
};
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::testing::gmock_support::{IsInt32MatcherP, IsStringMatcherP, is_int32, is_string};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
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
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub static G_CROSS_CONTEXT_INT: rt::Global<i32> = rt::Global::new(0);

pub static G_EXPECT_INTERCEPTOR_CALL: rt::Global<bool> = rt::Global::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl AccessCheckTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const ACCESS_CHECK_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn check_can_run_script_in_context(this: *mut Self, context: Local<Context>) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(context_scope = ContextScope::construct(context));
        *G_EXPECT_INTERCEPTOR_CALL.p() = false;
        *G_CROSS_CONTEXT_INT.p() = 0;
        // Running script in this context should work.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"this.foo = 42; this[23] = true;".as_ptr(),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"this.cross_context_int = 23".as_ptr(),
        );
        check_eq!(*G_CROSS_CONTEXT_INT.p(), 23, c"g_cross_context_int == 23");
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(23)), c"RunJS(\"this.cross_context_int\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.cross_context_int".as_ptr()));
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn check_cross_context_access(
        this: *mut Self,
        accessing_context: Local<Context>,
        accessed_object: Local<Object>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"other".as_ptr(),
            )),
            Local::<Value>::from_local_object(accessed_object),
        ));
        rt::object!(context_scope = ContextScope::construct(accessing_context));
        *G_EXPECT_INTERCEPTOR_CALL.p() = false;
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
            check!(Object::set_native_data_property(Local::<Object>::arrow(&raw const accessed_object), accessing_context, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"foo".as_ptr())), AccessCheckTestCheckCrossContextAccessClosure::to_fn(&AccessCheckTestCheckCrossContextAccessClosure { _empty: 0 }), None, Local::<Data>::new(), NONE, SideEffectType::HasSideEffect, SideEffectType::HasSideEffect).is_nothing(), c"accessed_object ->SetNativeDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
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
            check!(Object::set_lazy_data_property(Local::<Object>::arrow(&raw const accessed_object), accessing_context, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"foo".as_ptr())), AccessCheckTestCheckCrossContextAccessClosure_2::to_fn(&AccessCheckTestCheckCrossContextAccessClosure_2 { _empty: 0 }), Local::<Data>::new(), NONE, SideEffectType::HasSideEffect, SideEffectType::HasSideEffect).is_nothing(), c"accessed_object ->SetLazyDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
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
            check!(Object::create_data_property(Local::<Object>::arrow(&raw const accessed_object), accessing_context, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"foo".as_ptr())), Local::<Value>::from_local_integer(Integer::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 42))).is_nothing(), c"accessed_object ->CreateDataProperty(accessing_context, NewString(\"foo\"), v8::Integer::New(isolate(), 42)) .IsNothing()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        *G_EXPECT_INTERCEPTOR_CALL.p() = true;
        *G_CROSS_CONTEXT_INT.p() = 23;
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
            check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other.foo".as_ptr()).is_empty(), c"TryRunJS(\"this.other.foo\").IsEmpty()");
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
            check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other[23]".as_ptr()).is_empty(), c"TryRunJS(\"this.other[23]\").IsEmpty()");
        }
        // Intercepted properties are accessible, however.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(23)), c"RunJS(\"this.other.cross_context_int\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other.cross_context_int".as_ptr()));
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"this.other.cross_context_int = 42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(42)), c"RunJS(\"this.other[7]\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other[7]".as_ptr()));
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"[\"7\",\"cross_context_int\"]".as_ptr())), c"RunJS(\"JSON.stringify(Object.getOwnPropertyNames(this.other))\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify(Object.getOwnPropertyNames(this.other))".as_ptr()));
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestCheckCrossContextAccessClosure {
    pub _empty: u8,
}

impl AccessCheckTestCheckCrossContextAccessClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, p2);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                57,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestCheckCrossContextAccessClosure_2 {
    pub _empty: u8,
}

impl AccessCheckTestCheckCrossContextAccessClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, p2);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                68,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

impl AccessCheckTest {
    #[inline]
    pub unsafe fn check_cross_context_access_with_exception(
        this: *mut Self,
        accessing_context: Local<Context>,
        accessed_object: Local<Object>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"other".as_ptr(),
            )),
            Local::<Value>::from_local_object(accessed_object),
        ));
        rt::object!(context_scope = ContextScope::construct(accessing_context));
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other.should_throw".as_ptr());
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            check!(
                Value::is_string(Local::<Value>::arrow(&TryCatch::exception(try_catch))),
                c"try_catch.Exception()->IsString()"
            );
            check!(
                Maybe::<bool>::from_just_mut(&mut Value::equals(
                    Local::<String>::arrow(&WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::exception(try_catch)
                )),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other.should_throw = 8".as_ptr());
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            check!(
                Value::is_string(Local::<Value>::arrow(&TryCatch::exception(try_catch))),
                c"try_catch.Exception()->IsString()"
            );
            check!(
                Maybe::<bool>::from_just_mut(&mut Value::equals(
                    Local::<String>::arrow(&WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::exception(try_catch)
                )),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other[42]".as_ptr());
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            check!(
                Value::is_string(Local::<Value>::arrow(&TryCatch::exception(try_catch))),
                c"try_catch.Exception()->IsString()"
            );
            check!(
                Maybe::<bool>::from_just_mut(&mut Value::equals(
                    Local::<String>::arrow(&WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::exception(try_catch)
                )),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other[42] = 8".as_ptr());
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            check!(
                Value::is_string(Local::<Value>::arrow(&TryCatch::exception(try_catch))),
                c"try_catch.Exception()->IsString()"
            );
            check!(
                Maybe::<bool>::from_just_mut(&mut Value::equals(
                    Local::<String>::arrow(&WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::exception(try_catch)
                )),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTest),
    pub delete: unsafe fn(*mut AccessCheckTest),
    pub set_up: unsafe fn(*mut AccessCheckTest),
    pub tear_down: unsafe fn(*mut AccessCheckTest),
    pub test_body: unsafe fn(*mut AccessCheckTest),
    pub setup: unsafe fn(*mut AccessCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_VTABLE: rt::Const<(rt::VTable<AccessCheckTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestVtable {
        destroy: AccessCheckTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        Isolate::get_current(),
        x,
        NewStringType::Normal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_isolate(isolate: *mut Isolate, x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1))
}

pub unsafe fn access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn compile_run(isolate: *mut Isolate, source: *const i8) -> MaybeLocal<Value> {
    let source_string = v8_str_isolate(isolate, source);
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    Script::run(Local::<Script>::arrow(&raw const script), context)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTest {
    pub base: AccessCheckTest,
}

impl AccessCheckTestGetOwnPropertyDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        Isolate::set_failed_access_check_callback_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure::to_fn(
                &AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure { _empty: 0 },
            ),
        );
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(access_check_plain),
            Local::<Value>::new(),
        );
        let getter_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_2::to_fn(
                &AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_2 { _empty: 0 },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const getter_template), false);
        let setter_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_3::to_fn(
                &AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_3 { _empty: 0 },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const setter_template), false);
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            NONE,
        );
        let target_context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let accessing_context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"other".as_ptr(),
            )),
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const target_context))),
        ));
        rt::object!(context_scope = ContextScope::construct(accessing_context));
        let no_access_str = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"no access".as_ptr(),
        );
        let mut result = MaybeLocal::<Value>::to_local_checked(&mut compile_run(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .get.call(other);} catch(e) {  m = e.message;};m".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<String>::arrow(&raw const no_access_str) as *const Value,
                        accessing_context,
                        result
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
                            __data: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"no_access_str->Equals(accessing_context, result).FromJust()".as_ptr(),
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
        result = MaybeLocal::<Value>::to_local_checked(&mut compile_run(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .set.call(other, 42);} catch(e) {  m = e.message;};m".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<String>::arrow(&raw const no_access_str) as *const Value,
                        accessing_context,
                        result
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
                            __data: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        227,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"no_access_str->Equals(accessing_context, result).FromJust()".as_ptr(),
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
        rt::temp!(t_4, UniquePtrAccessCheckTestGetOwnPropertyDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetOwnPropertyDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_access_check_test(),
            SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrAccessCheckTestGetOwnPropertyDescriptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessCheckTestGetOwnPropertyDescriptorTest>>(TestFactoryImplVtable::<AccessCheckTestGetOwnPropertyDescriptorTest>::new_access_check_test_get_own_property_descriptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure {
    pub _empty: u8,
}

impl AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(host: Local<Object>, type_: AccessType, data: Local<Value>) {
        Self::call(std::ptr::null::<Self>(), host, type_, data);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: u32, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), AccessType::access_type(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, u32, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, host: Local<Object>, type_: AccessType, data: Local<Value>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                185,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl AccessCheckTestGetOwnPropertyDescriptorTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                188,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

impl AccessCheckTestGetOwnPropertyDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_CHECK_TEST_GET_OWN_PROPERTY_DESCRIPTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub delete: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub set_up: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub test_body: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub setup: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_GET_OWN_PROPERTY_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestGetOwnPropertyDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestGetOwnPropertyDescriptorTestVtable {
        destroy: AccessCheckTestGetOwnPropertyDescriptorTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTestGetOwnPropertyDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessCheckTestGetOwnPropertyDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest {
    pub base: AccessCheckTest,
}

impl AccessRegressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) = &raw const ACCESS_REGRESSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }

    #[inline]
    pub unsafe fn retrieve_function_from(
        this: *mut Self,
        context: Local<Context>,
        script: *const i8,
    ) -> DirectHandle<JSFunction> {
        rt::object!(context_scope = ContextScope::construct(context));
        let getter = MaybeLocal::<Value>::to_local_checked(&mut compile_run(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            script,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_function(Local::<Value>::arrow(
                        &raw const getter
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
                            __data: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"getter->IsFunction()".as_ptr(),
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
        let r = Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(getter)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_function_heap_object(r.deref().base)),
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
                            __data: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(*r)".as_ptr(),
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
        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestVtable {
    pub destroy: unsafe fn(*mut AccessRegressionTest),
    pub delete: unsafe fn(*mut AccessRegressionTest),
    pub set_up: unsafe fn(*mut AccessRegressionTest),
    pub tear_down: unsafe fn(*mut AccessRegressionTest),
    pub test_body: unsafe fn(*mut AccessRegressionTest),
    pub setup: unsafe fn(*mut AccessRegressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_REGRESSION_TEST_VTABLE: rt::Const<(rt::VTable<AccessRegressionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessRegressionTestVtable {
            destroy: AccessRegressionTest::destroy,
            delete: |p0| unsafe {
                AccessRegressionTest::destroy(p0);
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
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest {
    pub base: AccessRegressionTest,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The setup creates two contexts and sets an object created
        // in context 1 on the global of context 2.
        // The object has an accessor pair {property}. Accessing the
        // property descriptor of {property} causes instantiation of the
        // accessor pair. The test checks that the access pair has the
        // correct native context.
        let getter_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure::to_fn(
                &AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure {
                    _empty: 0,
                },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let setter_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure_2::to_fn(
                &AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure_2 {
                    _empty: 0,
                },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            NONE,
        );
        let context1 = Context::make(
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
        let context2 = Context::make(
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
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            context1,
        ));
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context2))),
            context2,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"object_from_context1".as_ptr(),
            )),
            Local::<Value>::from_local_object(object),
        )
        .check();
        let getter = AccessRegressionTest::retrieve_function_from(
            this as *mut AccessRegressionTest,
            context2,
            c"Object.getOwnPropertyDescriptor(object_from_context1, 'property').get".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<NativeContext>, Tagged<NativeContext>>(
                &raw mut gtest_ar,
                c"getter->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context1)".as_ptr(),
                &JSFunction::native_context(getter.arrow().arrow().arrow()),
                &Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context1)).deref(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_test_test_info()
{
    *ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessRegressionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstantiatedLazyAccessorPairsHaveCorrectNativeContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            get_type_id_access_regression_test(),
            SuiteApiResolver::<AccessRegressionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<AccessRegressionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                246,
            ),
            UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest,
                    >::new_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure {
    pub _empty: u8,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                254,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                256,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessRegressionTest::construct(this as *mut AccessRegressionTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessRegressionTest::destroy(this as *mut AccessRegressionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestVtable {
    pub destroy: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub delete: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub set_up: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub tear_down: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub test_body: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub setup: unsafe fn(
        *mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_VTABLE: rt::Const<
    (rt::VTable<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestVtable {
        destroy: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest::destroy,
        delete: |p0| unsafe {
            AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for https://crbug.com/986063.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest {
    pub base: AccessRegressionTest,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The setup creates two contexts and installs an object "object"
        // on the global this for each context.
        // The object consists of:
        //    - an accessor pair "property".
        //    - a normal function "breakfn".
        //
        // The test sets a break point on {object.breakfn} in the first context.
        // This forces instantiation of the JSFunction for the {object.property}
        // accessor pair. The test verifies afterwards that the respective
        // JSFunction of the getter have the correct native context.

        let getter_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure::to_fn(
                &AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure {
                    _empty: 0,
                },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let setter_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_2::to_fn(
                &AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_2 {
                    _empty: 0,
                },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let break_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_3::to_fn(
                &AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_3 {
                    _empty: 0,
                },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let context1 = Context::make(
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
        let context2 = Context::make(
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
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"breakfn".as_ptr(),
            Local::<Data>::from_local_function_template(break_template),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            NONE,
        );
        let object1 = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            context1,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::set(
                            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context1))),
                            context1,
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"object".as_ptr()
                            )),
                            Local::<Value>::from_local_object(object1)
                        )
                        .is_just()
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
                            __data: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        310,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->Global()->Set(context1, NewString(\"object\"), object1).IsJust()".as_ptr(),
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
        let object2 = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            context2,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::set(
                            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context2))),
                            context2,
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"object".as_ptr()
                            )),
                            Local::<Value>::from_local_object(object2)
                        )
                        .is_just()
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
                            __data: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        315,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->Global()->Set(context2, NewString(\"object\"), object2).IsJust()".as_ptr(),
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
        // Force instantiation of the JSFunction for the getter and setter
        // of {object.property} by setting a break point on {object.breakfn}
        {
            rt::object!(context_scope = ContextScope::construct(context1));
            let iso = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>) as *mut isolate::Isolate;
            let break_fn = AccessRegressionTest::retrieve_function_from(
                this as *mut AccessRegressionTest,
                context1,
                c"object.breakfn".as_ptr(),
            );
            let mut id: i32 = 0;
            Debug::set_breakpoint_for_function(
                isolate::Isolate::debug(iso),
                handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    JSFunction::shared(break_fn.arrow().arrow().arrow()),
                    iso,
                ),
                DirectHandle::<string::String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                    isolate::Isolate::factory(iso) as *mut FactoryBase<Factory>,
                )),
                &raw mut id,
                BreakPointKind::Regular,
            );
        }
        let getter_c1 = AccessRegressionTest::retrieve_function_from(
            this as *mut AccessRegressionTest,
            context1,
            c"Object.getOwnPropertyDescriptor(object, 'property').get".as_ptr(),
        );
        let getter_c2 = AccessRegressionTest::retrieve_function_from(
            this as *mut AccessRegressionTest,
            context2,
            c"Object.getOwnPropertyDescriptor(object, 'property').get".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<NativeContext>, Tagged<NativeContext>>(
                &raw mut gtest_ar,
                c"getter_c1->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context1)".as_ptr(),
                &JSFunction::native_context(getter_c1.arrow().arrow().arrow()),
                &Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context1)).deref(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<NativeContext>, Tagged<NativeContext>>(
                &raw mut gtest_ar,
                c"getter_c2->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context2)".as_ptr(),
                &JSFunction::native_context(getter_c2.arrow().arrow().arrow()),
                &Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context2)).deref(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_debug_test_test_info()
 {
    *ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessRegressionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            get_type_id_access_regression_test(),
            SuiteApiResolver::<AccessRegressionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<AccessRegressionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                280,
            ),
            UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest>>(TestFactoryImplVtable::<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest>::new_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_debug_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure {
    pub _empty: u8,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                293,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                295,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                297,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessRegressionTest::construct(this as *mut AccessRegressionTest);
        *(this as *mut *const rt::Table) = &raw const ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://crbug.com/986063.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessRegressionTest::destroy(this as *mut AccessRegressionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestVtable {
    pub destroy: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub delete: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub set_up: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub tear_down: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub test_body: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub setup: unsafe fn(
        *mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_VTABLE:
    rt::Const<(rt::VTable<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestVtable {
            destroy: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest::destroy,
            delete: |p0| unsafe {
                AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    if !Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return Intercepted::No;
    }
    ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), *G_CROSS_CONTEXT_INT.p());
    Intercepted::Yes
}

pub unsafe fn named_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    named_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn named_setter(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    if !Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return Intercepted::No;
    }
    if Value::is_int32(Local::<Value>::arrow(&raw const value)) {
        *G_CROSS_CONTEXT_INT.p() = Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(
            &mut Value::to_int32(Local::<Value>::arrow(&raw const value), context),
        )));
    }
    Intercepted::Yes
}

pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    named_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_query(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Integer>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    if !Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return Intercepted::No;
    }
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), DONT_DELETE as i32);
    Intercepted::Yes
}

pub unsafe fn named_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    named_deleter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_deleter(property: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    if !Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return Intercepted::No;
    }
    ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
    Intercepted::Yes
}

pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Array>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let names = Array::make(isolate, 1);
    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
        Local::<Array>::arrow(&raw const names) as *mut Object,
        context,
        0,
        Local::<Value>::from_local(v8_str(c"cross_context_int".as_ptr())),
    ));
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), names);
}

pub unsafe fn indexed_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *G_CROSS_CONTEXT_INT.p(),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_getter(p0, p1) as u32
}

pub unsafe fn indexed_setter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        if Value::is_int32(Local::<Value>::arrow(&raw const value)) {
            *G_CROSS_CONTEXT_INT.p() = Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(
                &mut Value::to_int32(Local::<Value>::arrow(&raw const value), context),
            )));
        }
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    indexed_setter(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn indexed_query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue::<Integer>::set_i32(
            &mut PropertyCallbackInfo::<Integer>::get_return_value(info),
            DONT_DELETE as i32,
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    indexed_query(p0, p1) as u32
}

pub unsafe fn indexed_deleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    indexed_deleter(p0, p1) as u32
}

pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Array>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let names = Array::make(isolate, 1);
    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
        Local::<Array>::arrow(&raw const names) as *mut Object,
        context,
        0,
        Local::<Value>::from_local(v8_str_isolate(isolate, c"7".as_ptr())),
    ));
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), names);
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const FUNCTION_TEMPLATE_TAG: u16 = 24;

pub unsafe fn method_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    method_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn method_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let data = PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
        .as_external();
    let function_template = External::value(Local::<External>::arrow(&raw const data), FUNCTION_TEMPLATE_TAG)
        as *mut Local<FunctionTemplate>;
    ReturnValue::<Value>::set_local::<Function>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(function_template),
            context,
        )),
    );
    Intercepted::Yes
}

pub unsafe fn method_callback(info: *const FunctionCallbackInfo<Value>) {
    ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), 8);
}

pub unsafe fn named_getter_throws_exception_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter_throws_exception(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_getter_throws_exception(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    Isolate::throw_exception(isolate, Local::<Value>::from_local(v8_str_isolate(isolate, c"exception".as_ptr())));
    Intercepted::Yes
}

pub unsafe fn named_setter_throws_exception_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    named_setter_throws_exception(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn named_setter_throws_exception(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
    Isolate::throw_exception(isolate, Local::<Value>::from_local(v8_str_isolate(isolate, c"exception".as_ptr())));
    Intercepted::Yes
}

pub unsafe fn indexed_getter_throws_exception(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    Isolate::throw_exception(isolate, Local::<Value>::from_local(v8_str_isolate(isolate, c"exception".as_ptr())));
    Intercepted::Yes
}

pub unsafe fn indexed_getter_throws_exception_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_getter_throws_exception(p0, p1) as u32
}

pub unsafe fn indexed_setter_throws_exception(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
    Isolate::throw_exception(isolate, Local::<Value>::from_local(v8_str_isolate(isolate, c"exception".as_ptr())));
    Intercepted::Yes
}

pub unsafe fn indexed_setter_throws_exception_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    indexed_setter_throws_exception(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn get_cross_context_int_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    get_cross_context_int(rt::same_bytes(p0), p1)
}

pub unsafe fn get_cross_context_int(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    check!(!*G_EXPECT_INTERCEPTOR_CALL.p(), c"!g_expect_interceptor_call");
    ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), *G_CROSS_CONTEXT_INT.p());
}

pub unsafe fn set_cross_context_int_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    set_cross_context_int(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn set_cross_context_int(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) {
    check!(!*G_EXPECT_INTERCEPTOR_CALL.p(), c"!g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    if Value::is_int32(Local::<Value>::arrow(&raw const value)) {
        *G_CROSS_CONTEXT_INT.p() = Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(
            &mut Value::to_int32(Local::<Value>::arrow(&raw const value), context),
        )));
    }
}

pub unsafe fn return42(property: Local<String>, info: *const PropertyCallbackInfo<Value>) {
    ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
}

pub unsafe fn ctor(info: *const FunctionCallbackInfo<Value>) {
    check!(FunctionCallbackInfo::<Value>::is_construct_call(info), c"info.IsConstructCall()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithInterceptorTest {
    pub base: AccessCheckTest,
}

impl AccessCheckTestAccessCheckWithInterceptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                Some(named_setter_plain),
                Some(named_query_plain),
                Some(named_deleter_plain),
                Some(named_enumerator),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_plain),
                Some(indexed_setter_plain),
                Some(indexed_query_plain),
                Some(indexed_deleter_plain),
                Some(indexed_enumerator),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            Local::<Value>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"cross_context_int".as_ptr(),
            )),
            Some(get_cross_context_int_plain),
            Some(set_cross_context_int_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let context0 = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::check_can_run_script_in_context(this as *mut AccessCheckTest, context0);
        // Create another context.
        let context1 = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::check_cross_context_access(
            this as *mut AccessCheckTest,
            context1,
            Context::global(Local::<Context>::arrow(&raw const context0)),
        );
    }
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_access_check_test_access_check_with_interceptor_test_test_info() {
    *ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessCheckTestAccessCheckWithInterceptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccessCheckWithInterceptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            get_type_id_access_check_test(),
            SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrAccessCheckTestAccessCheckWithInterceptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessCheckTestAccessCheckWithInterceptorTest>>(TestFactoryImplVtable::<AccessCheckTestAccessCheckWithInterceptorTest>::new_access_check_test_access_check_with_interceptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTestAccessCheckWithInterceptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithInterceptorTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub delete: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub set_up: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub test_body: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub setup: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestAccessCheckWithInterceptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestAccessCheckWithInterceptorTestVtable {
        destroy: AccessCheckTestAccessCheckWithInterceptorTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTestAccessCheckWithInterceptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessCheckTestAccessCheckWithInterceptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestCallFunctionWithRemoteContextReceiverTest {
    pub base: AccessCheckTest,
}

impl AccessCheckTestCallFunctionWithRemoteContextReceiverTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let signature = Signature::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            global_template,
        );
        let mut function_template = rt::room!(Local<FunctionTemplate>);
        function_template = FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(method_callback), Local::<Data>::from_local_external(External::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut function_template as *mut rt::c_void, FUNCTION_TEMPLATE_TAG)), signature, 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        ObjectTemplate::set_access_check_callback_and_handler(Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const global_template))), Some(access_check_plain), &NamedPropertyHandlerConfiguration::new(Some(method_getter_plain), None, None, None, None, Local::<Data>::from_local_external(External::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut function_template as *mut rt::c_void, FUNCTION_TEMPLATE_TAG)), property_handler_flags::NONE), &IndexedPropertyHandlerConfiguration::new(None, None, None, None, None, Local::<Data>::new(), property_handler_flags::NONE), Local::<Value>::new());
        let accessed_object = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const global_template)),
            MaybeLocal::<Value>::new(),
        ));
        let accessing_context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(FunctionTemplate::instance_template(
                Local::<FunctionTemplate>::arrow(&raw const global_template),
            )),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"other".as_ptr(),
            )),
            Local::<Value>::from_local_object(accessed_object),
        ));
        rt::object!(context_scope = ContextScope::construct(accessing_context));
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
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(8)), c"RunJS(\"this.other.method()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"this.other.method()".as_ptr()));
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
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            579,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        }
    }
}

pub static ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_access_check_test_call_function_with_remote_context_receiver_test_test_info() {
    *ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessCheckTestCallFunctionWithRemoteContextReceiverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallFunctionWithRemoteContextReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_access_check_test(),
            SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrAccessCheckTestCallFunctionWithRemoteContextReceiverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessCheckTestCallFunctionWithRemoteContextReceiverTest>>(TestFactoryImplVtable::<AccessCheckTestCallFunctionWithRemoteContextReceiverTest>::new_access_check_test_call_function_with_remote_context_receiver_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTestCallFunctionWithRemoteContextReceiverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestCallFunctionWithRemoteContextReceiverTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub delete: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub set_up: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub test_body: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub setup:
        unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestCallFunctionWithRemoteContextReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestCallFunctionWithRemoteContextReceiverTestVtable {
        destroy: AccessCheckTestCallFunctionWithRemoteContextReceiverTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTestCallFunctionWithRemoteContextReceiverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessCheckTestCallFunctionWithRemoteContextReceiverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest {
    pub base: AccessCheckTest,
}

impl AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        Isolate::set_failed_access_check_callback_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestTestBodyClosure::to_fn(
                &AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestTestBodyClosure { _empty: 0 },
            ),
        );
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_throws_exception_plain),
                Some(named_setter_throws_exception_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_throws_exception_plain),
                Some(indexed_setter_throws_exception_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            Local::<Value>::new(),
        );
        // Create two contexts.
        let context0 = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context1 = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::check_cross_context_access_with_exception(
            this as *mut AccessCheckTest,
            context1,
            Context::global(Local::<Context>::arrow(&raw const context0)),
        );
    }
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_access_check_test_access_check_with_exception_throwing_interceptor_test_test_info() {
    *ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccessCheckWithExceptionThrowingInterceptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    584,
                );
                t_2.live()
            },
            get_type_id_access_check_test(),
            SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                584,
            ),
            SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                584,
            ),
            UniquePtrAccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest>>(TestFactoryImplVtable::<AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest>::new_access_check_test_access_check_with_exception_throwing_interceptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestTestBodyClosure {
    pub _empty: u8,
}

impl AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(target: Local<Object>, type_: AccessType, data: Local<Value>) {
        Self::call(std::ptr::null::<Self>(), target, type_, data);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: u32, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), AccessType::access_type(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, u32, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, target: Local<Object>, type_: AccessType, data: Local<Value>) {
        // This should never be called.
        unreachable!()
    }
}

impl AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub delete: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub set_up: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub test_body: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub setup: unsafe fn(
        *mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestVtable {
        destroy: AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestNewRemoteContextTest {
    pub base: AccessCheckTest,
}

impl AccessCheckTestNewRemoteContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                Some(named_setter_plain),
                Some(named_query_plain),
                Some(named_deleter_plain),
                Some(named_enumerator),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_plain),
                Some(indexed_setter_plain),
                Some(indexed_query_plain),
                Some(indexed_deleter_plain),
                Some(indexed_enumerator),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            Local::<Value>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"cross_context_int".as_ptr(),
            )),
            Some(get_cross_context_int_plain),
            Some(set_cross_context_int_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let global0 = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            global_template,
            MaybeLocal::<Value>::new(),
        ));
        // Create a real context.
        {
            let _other_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context1 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            AccessCheckTest::check_cross_context_access(this as *mut AccessCheckTest, context1, global0);
        }
        // Create a context using the detached global.
        {
            let _other_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context2 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::from_local_2::<Object>(global0), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            AccessCheckTest::check_can_run_script_in_context(this as *mut AccessCheckTest, context2);
        }
        // Turn a regular context into a remote context.
        {
            let _other_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context3 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            AccessCheckTest::check_can_run_script_in_context(this as *mut AccessCheckTest, context3);
            // Turn the global object into a remote context, and try to access it.
            let context3_global = Context::global(Local::<Context>::arrow(&raw const context3));
            Context::detach_global(Local::<Context>::arrow(&raw const context3));
            let global3 = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), global_template, MaybeLocal::<Value>::from_local_2::<Object>(context3_global)));
            let context4 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            AccessCheckTest::check_cross_context_access(this as *mut AccessCheckTest, context4, global3);
            // Turn it back into a regular context.
            let context5 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::from_local_2::<Object>(global3), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            AccessCheckTest::check_can_run_script_in_context(this as *mut AccessCheckTest, context5);
        }
    }
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_access_check_test_new_remote_context_test_test_info() {
    *ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessCheckTestNewRemoteContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NewRemoteContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    605,
                );
                t_2.live()
            },
            get_type_id_access_check_test(),
            SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                605,
            ),
            SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                605,
            ),
            UniquePtrAccessCheckTestNewRemoteContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessCheckTestNewRemoteContextTest>>(TestFactoryImplVtable::<AccessCheckTestNewRemoteContextTest>::new_access_check_test_new_remote_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTestNewRemoteContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestNewRemoteContextTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub delete: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub set_up: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub test_body: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub setup: unsafe fn(*mut AccessCheckTestNewRemoteContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestNewRemoteContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestNewRemoteContextTestVtable {
        destroy: AccessCheckTestNewRemoteContextTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTestNewRemoteContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessCheckTestNewRemoteContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestNewRemoteInstanceTest {
    pub base: AccessCheckTest,
}

impl AccessCheckTestNewRemoteInstanceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let tmpl = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(ctor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let instance = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const tmpl));
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const instance),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                Some(named_setter_plain),
                Some(named_query_plain),
                Some(named_deleter_plain),
                Some(named_enumerator),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_plain),
                Some(indexed_setter_plain),
                Some(indexed_query_plain),
                Some(indexed_deleter_plain),
                Some(indexed_enumerator),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            Local::<Value>::new(),
        );
        let obj =
            MaybeLocal::<Object>::to_local_checked(&mut FunctionTemplate::new_remote_instance(
                Local::<FunctionTemplate>::arrow(&raw const tmpl),
            ));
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
        AccessCheckTest::check_cross_context_access(this as *mut AccessCheckTest, context, obj);
    }
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_access_check_test_new_remote_instance_test_test_info() {
    *ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessCheckTestNewRemoteInstanceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NewRemoteInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    662,
                );
                t_2.live()
            },
            get_type_id_access_check_test(),
            SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                662,
            ),
            SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                662,
            ),
            UniquePtrAccessCheckTestNewRemoteInstanceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessCheckTestNewRemoteInstanceTest>>(TestFactoryImplVtable::<AccessCheckTestNewRemoteInstanceTest>::new_access_check_test_new_remote_instance_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTestNewRemoteInstanceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccessCheckTest::construct(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessCheckTest::destroy(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestNewRemoteInstanceTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub delete: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub set_up: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub test_body: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub setup: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestNewRemoteInstanceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTestNewRemoteInstanceTestVtable {
        destroy: AccessCheckTestNewRemoteInstanceTest::destroy,
        delete: |p0| unsafe {
            AccessCheckTestNewRemoteInstanceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessCheckTestNewRemoteInstanceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
