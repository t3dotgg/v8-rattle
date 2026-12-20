// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/accessor-unittest.cc

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DONT_DELETE, NONE, Object, Private, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String, Utf8Value, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAccessorTestAccessorSetHasNoSideEffectTest,
    UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestAccessorsWithSideEffectsTest,
    UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest,
    UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest,
    UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest, UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest,
    UniquePtrAccessorTestCachedAccessorTest, UniquePtrAccessorTestCachedAccessorTurboFanTest,
    UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest,
    UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest,
    UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest,
    UniquePtrAccessorTestRedeclareAccessorTest,
    UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test,
    UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test,
    UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest,
    UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_3, check_eq, check_ne, unreachable, v8_fatal};
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_interface::{DebugDelegate, EvaluateGlobalMode, ExceptionType, evaluate_global};
use crate::src::debug::interface_types::Location;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_shadow_realm_with_context, get_type_id_test_with_context,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestShadowRealmWithContext, TestWithContext, TestWithIsolate, WithDefaultPlatformMixin,
    WithIsolateMixin, WithIsolateScopeMixin, WithShadowRealmFeatureFlagsMixin,
};
use crate::testing::gmock_support::{
    IsInt32MatcherP, IsStringMatcherP, IsUndefinedMatcher, is_int32, is_string, is_undefined,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// The goal is to avoid the callback.
pub unsafe fn unreachable_callback(info: *const FunctionCallbackInfo<Value>) { unreachable!() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTest {
    pub base: TestWithContext,
}

impl AccessorTestCachedAccessorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let priv_ =
            Private::for_api(isolate, TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Foo#draft".as_ptr()));
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const foo) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::new_with_cache(
                isolate,
                Some(unreachable_callback),
                priv_,
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        // Create 'obj', instance of 'foo'.
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const foo),
            TestWithContext::context(this as *const TestWithContext),
        ));
        // Install the private property on the instance.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
                priv_,
                Local::<Value>::from_local_primitive(undefined(isolate))
            )),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Access cached accessor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()),
                c"RunJS(\"obj.draft\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"obj.draft".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Set hidden property.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
                priv_,
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"Shhh, I'm private!".as_ptr()
                ))
            )),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, NewString(\"Shhh, I'm private!\")) .FromJust()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"Shhh, I'm private!".as_ptr())),
                c"RunJS(\"obj.draft\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"obj.draft".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Stress the accessor to use the IC.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"Shhh, I'm private!".as_ptr())), c"RunJS(\"var result = '';\" \"for (var i = 0; i < 10; ++i) { \" \"  result = obj.draft; \" \"} \" \"result; \")".as_ptr(), &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"var result = '';for (var i = 0; i < 10; ++i) {   result = obj.draft; } result; ".as_ptr()));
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CachedAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                34,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrAccessorTestCachedAccessorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<AccessorTestCachedAccessorTest>,
                    UniquePtrAccessorTestCachedAccessorTest,
                >(
                    TestFactoryImpl::<AccessorTestCachedAccessorTest>::new_accessor_test_cached_accessor_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestCachedAccessorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_TEST_VTABLE: rt::Const<(rt::VTable<AccessorTestCachedAccessorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessorTestCachedAccessorTestVtable {
            destroy: AccessorTestCachedAccessorTest::destroy,
            delete: |p0| unsafe {
                AccessorTestCachedAccessorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AccessorTestCachedAccessorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTurboFanTest {
    pub base: TestWithContext,
}

impl AccessorTestCachedAccessorTurboFanTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let isolate = TestWithIsolate::isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let priv_ =
            Private::for_api(isolate, TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Foo#draft".as_ptr()));
        // Install the private property on the template.
        // foo->set_private(priv, v8::Undefined(isolate));

        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const foo) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::new_with_cache(
                isolate,
                Some(unreachable_callback),
                priv_,
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        // Create 'obj', instance of 'foo'.
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const foo),
            TestWithContext::context(this as *const TestWithContext),
        ));
        // Install the private property on the instance.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
                priv_,
                Local::<Value>::from_local_primitive(undefined(isolate))
            )),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Access surrogate accessor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()),
                c"RunJS(\"obj.draft\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"obj.draft".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Set hidden property.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 123))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 123)) .FromJust()"
        );
        // Test ICs.
        TestWithIsolate::run_js(this as *mut TestWithIsolate, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = obj.draft;  }  return x;};%PrepareFunctionForOptimization(f);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                c"RunJS(\"f()\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"f()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reset hidden property.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 456))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test TurboFan.
        TestWithIsolate::run_js(this as *mut TestWithIsolate, c"%OptimizeFunctionOnNextCall(f);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)),
                c"RunJS(\"f()\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"f()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 456))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test non-global ICs.
        TestWithIsolate::run_js(this as *mut TestWithIsolate, c"function g() {  var x = obj;  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;};%PrepareFunctionForOptimization(g);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)),
                c"RunJS(\"g()\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"g()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reset hidden property.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 789))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 789)) .FromJust()"
        );
        // Test non-global access in TurboFan.
        TestWithIsolate::run_js(this as *mut TestWithIsolate, c"%OptimizeFunctionOnNextCall(g);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(789)),
                c"RunJS(\"g()\")".as_ptr(),
                &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"g()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_turbo_fan_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CachedAccessorTurboFan".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 78)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 78), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 78), UniquePtrAccessorTestCachedAccessorTurboFanTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestCachedAccessorTurboFanTest>, UniquePtrAccessorTestCachedAccessorTurboFanTest>(TestFactoryImpl::<AccessorTestCachedAccessorTurboFanTest>::new_accessor_test_cached_accessor_turbo_fan_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestCachedAccessorTurboFanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTurboFanTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorTurboFanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestCachedAccessorTurboFanTestVtable {
        destroy: AccessorTestCachedAccessorTurboFanTest::destroy,
        delete: |p0| unsafe {
            AccessorTestCachedAccessorTurboFanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestCachedAccessorTurboFanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectTest {
    pub base: TestWithContext,
}

impl AccessorTestCachedAccessorOnGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        let priv_ = Private::for_api(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::new_with_cache(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                Some(unreachable_callback),
                priv_,
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let obj = Context::global(Local::<Context>::arrow(&raw const ctx));
        // Install the private property on the instance.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(TestWithIsolate::isolate(this as *const TestWithIsolate)),
                priv_,
                Local::<Value>::from_local_primitive(undefined(TestWithIsolate::isolate(
                    this as *const TestWithIsolate
                )))
            )),
            c"obj->SetPrivate(isolate()->GetCurrentContext(), priv, v8::Undefined(isolate())) .FromJust()"
        );
        {
            rt::object!(context_scope = ContextScope::construct(ctx));
            // Access surrogate accessor.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()),
                    c"RunJS(\"draft\")".as_ptr(),
                    &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"draft".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            188,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Set hidden property.
            check!(
                Maybe::<bool>::from_just_move(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local::<Value>::from_local_integer(Integer::make(
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                        123
                    ))
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 123)) .FromJust()"
            );
            // Test ICs.
            TestWithIsolate::run_js(this as *mut TestWithIsolate, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = draft;  }  return x;}%PrepareFunctionForOptimization(f);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(\"f()\")".as_ptr(),
                    &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"f()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Reset hidden property.
            check!(
                Maybe::<bool>::from_just_move(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local::<Value>::from_local_integer(Integer::make(
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                        456
                    ))
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
            );
            // Test TurboFan.
            TestWithIsolate::run_js(this as *mut TestWithIsolate, c"%OptimizeFunctionOnNextCall(f);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)),
                    c"RunJS(\"f()\")".as_ptr(),
                    &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"f()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            214,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            check!(
                Maybe::<bool>::from_just_move(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local::<Value>::from_local_integer(Integer::make(
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                        456
                    ))
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
            );
            // Test non-global ICs.
            TestWithIsolate::run_js(this as *mut TestWithIsolate, c"var x = this;function g() {  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;}%PrepareFunctionForOptimization(g);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)),
                    c"RunJS(\"g()\")".as_ptr(),
                    &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"g()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            230,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Reset hidden property.
            check!(
                Maybe::<bool>::from_just_move(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local::<Value>::from_local_integer(Integer::make(
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                        789
                    ))
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 789)) .FromJust()"
            );
            // Test non-global access in TurboFan.
            TestWithIsolate::run_js(this as *mut TestWithIsolate, c"%OptimizeFunctionOnNextCall(g);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(789)),
                    c"RunJS(\"g()\")".as_ptr(),
                    &TestWithIsolate::run_js(this as *mut TestWithIsolate, c"g()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            239,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_on_global_object_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CachedAccessorOnGlobalObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 161)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 161), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 161), UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestCachedAccessorOnGlobalObjectTest>, UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest>(TestFactoryImpl::<AccessorTestCachedAccessorOnGlobalObjectTest>::new_accessor_test_cached_accessor_on_global_object_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorOnGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestCachedAccessorOnGlobalObjectTestVtable {
        destroy: AccessorTestCachedAccessorOnGlobalObjectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestCachedAccessorOnGlobalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestCachedAccessorOnGlobalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static CACHED_ACCESSOR_SETTER_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn counting_setter_callback(info: *const FunctionCallbackInfo<Value>) {
    *CACHED_ACCESSOR_SETTER_CALL_COUNT.p() = (*CACHED_ACCESSOR_SETTER_CALL_COUNT.p()).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    pub base: TestWithContext,
}

impl AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        let priv_ = Private::for_api(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::new_with_cache(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                Some(unreachable_callback),
                priv_,
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            FunctionTemplate::make(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                Some(counting_setter_callback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            NONE,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let obj = Context::global(Local::<Context>::arrow(&raw const ctx));
        *CACHED_ACCESSOR_SETTER_CALL_COUNT.p() = 0;
        // Write the cache a few times so that its PropertyCell leaves the kConstant
        // state and becomes kMutable.
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                priv_,
                Local::<Value>::from_local_integer(Integer::make(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    11
                ))
            )),
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 11)).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                priv_,
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"str".as_ptr()))
            )),
            c"obj->SetPrivate(ctx, priv, NewString(\"str\")).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                priv_,
                Local::<Value>::from_local_integer(Integer::make(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    123
                ))
            )),
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 123)).FromJust()"
        );
        {
            rt::object!(context_scope = ContextScope::construct(ctx));
            TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"function f(v) { globalThis.draft = v; }%PrepareFunctionForOptimization(f);f(1); f(2);%OptimizeMaglevOnNextCall(f);f(3);%OptimizeFunctionOnNextCall(f);f(4);".as_ptr());
            // The setter must have been invoked for every store, and the private cache
            // value must be untouched by the stores.
            check_eq!(4, *CACHED_ACCESSOR_SETTER_CALL_COUNT.p(), c"4 == cached_accessor_setter_call_count");
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"draft\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"draft".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            292,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_on_global_object_store_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CachedAccessorOnGlobalObjectStore".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 250)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 250), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 250), UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestCachedAccessorOnGlobalObjectStoreTest>, UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest>(TestFactoryImpl::<AccessorTestCachedAccessorOnGlobalObjectStoreTest>::new_accessor_test_cached_accessor_on_global_object_store_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectStoreTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorOnGlobalObjectStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestCachedAccessorOnGlobalObjectStoreTestVtable {
        destroy: AccessorTestCachedAccessorOnGlobalObjectStoreTest::destroy,
        delete: |p0| unsafe {
            AccessorTestCachedAccessorOnGlobalObjectStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestCachedAccessorOnGlobalObjectStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    pub base: TestWithContext,
}

impl AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        let priv_ = Private::for_api(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        let cached_getter = FunctionTemplate::new_with_cache(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(unreachable_callback),
            priv_,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            SideEffectType::HasSideEffect,
        );
        Template::set_private(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            priv_,
            Local::<Data>::from_local_integer(Integer::make(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                123,
            )),
            DONT_DELETE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft".as_ptr())),
            cached_getter,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft2".as_ptr())),
            cached_getter,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"draft3".as_ptr())),
            cached_getter,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"keep".as_ptr())),
            cached_getter,
            Local::<FunctionTemplate>::new(),
            DONT_DELETE,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::object!(context_scope = ContextScope::construct(ctx));
            TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"function loadGlobal() { return draft; }function loadProp(o) { return o.draft; }function loadGlobal2() { return draft2; }function loadProp2(o) { return o.draft2; }function loadGlobal3() { return draft3; }function loadProp3(o) { return o.draft3; }function loadKeep() { return keep; }%PrepareFunctionForOptimization(loadGlobal);%PrepareFunctionForOptimization(loadProp);%PrepareFunctionForOptimization(loadGlobal2);%PrepareFunctionForOptimization(loadProp2);%PrepareFunctionForOptimization(loadGlobal3);%PrepareFunctionForOptimization(loadProp3);%PrepareFunctionForOptimization(loadKeep);for (let i = 0; i < 10; i++) {  loadGlobal(); loadProp(globalThis);  loadGlobal2(); loadProp2(globalThis);  loadGlobal3(); loadProp3(globalThis);  loadKeep();}%OptimizeFunctionOnNextCall(loadGlobal);%OptimizeFunctionOnNextCall(loadProp);%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);%OptimizeFunctionOnNextCall(loadKeep);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadGlobal()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            352,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadProp(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            353,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadGlobal2()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal2()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            354,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp2(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            355,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal3()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            356,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp3(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            357,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadKeep()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Reconfiguring "draft" into a data property must invalidate cached loads
            // of "draft" while keeping "keep" intact.
            TestWithIsolate::run_js_context(
                this as *mut TestWithIsolate,
                ctx,
                c"Object.defineProperty(globalThis, 'draft', {  value: 42, configurable: true, writable: true});"
                    .as_ptr(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(42)),
                    c"RunJS(ctx, \"loadGlobal()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            367,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(42)),
                    c"RunJS(ctx, \"loadProp(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadKeep()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Warm up loadGlobal2 and loadProp2 again after the first invalidation,
            // then delete "draft2".
            TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal2(); loadProp2(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadGlobal2()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal2()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            379,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp2(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            380,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"delete globalThis.draft2;".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()),
                    c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp2(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            383,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"undefined".as_ptr())),
                    c"RunJS(ctx, \"typeof draft2\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"typeof draft2".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            384,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadKeep()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            385,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Warm up loadGlobal3 and loadProp3 again, then shadow "draft3" with a
            // top-level lexical declaration.
            TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal3(); loadProp3(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal3()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            395,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp3(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            396,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"let draft3 = 99;".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(99)),
                    c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadGlobal3()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            399,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(),
                    &TestWithIsolate::run_js_context(
                        this as *mut TestWithIsolate,
                        ctx,
                        c"loadProp3(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            400,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &TestWithIsolate::run_js_context(this as *mut TestWithIsolate, ctx, c"loadKeep()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            401,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_on_global_object_reconfigure_and_delete_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CachedAccessorOnGlobalObjectReconfigureAndDelete".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 296)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 296), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 296), UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>, UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>(TestFactoryImpl::<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>::new_accessor_test_cached_accessor_on_global_object_reconfigure_and_delete_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub setup: unsafe fn(
        *mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTestVtable {
        destroy: AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest::destroy,
        delete: |p0| unsafe {
            AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Getter return value should be non-null to trigger lazy property paths.
pub unsafe fn getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ReturnValue::<Value>::set_local::<String>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            c"return value".as_ptr(),
            NewStringType::Normal,
            -1,
        )),
    );
}

pub unsafe fn getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) { getter(rt::same_bytes(p0), p1) }

pub unsafe fn string_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

pub unsafe fn string_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    string_getter(rt::same_bytes(p0), p1)
}

pub static SET_ACCESSOR_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn setter(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    *SET_ACCESSOR_CALL_COUNT.p() = (*SET_ACCESSOR_CALL_COUNT.p()).wrapping_add(1);
}

pub unsafe fn setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn empty_callback(info: *const FunctionCallbackInfo<Value>) {}

/// Re-declaration of non-configurable accessors should throw.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestRedeclareAccessorTest {
    pub base: TestWithContext,
}

impl AccessorTestRedeclareAccessorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            None,
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            DONT_DELETE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Declare function.
        let code = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"function foo() {};".as_ptr());
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            ctx,
        )
        .is_empty();
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
}

pub static ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_redeclare_accessor_test_test_info() {
    *ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RedeclareAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                430,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                430,
            ),
            UniquePtrAccessorTestRedeclareAccessorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<AccessorTestRedeclareAccessorTest>,
                    UniquePtrAccessorTestRedeclareAccessorTest,
                >(
                    TestFactoryImpl::<AccessorTestRedeclareAccessorTest>::new_accessor_test_redeclare_accessor_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestRedeclareAccessorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_VTABLE);
        // Re-declaration of non-configurable accessors should throw.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestRedeclareAccessorTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub delete: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub set_up: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub tear_down: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub test_body: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub setup: unsafe fn(*mut AccessorTestRedeclareAccessorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestRedeclareAccessorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestRedeclareAccessorTestVtable {
        destroy: AccessorTestRedeclareAccessorTest::destroy,
        delete: |p0| unsafe {
            AccessorTestRedeclareAccessorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestRedeclareAccessorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopDelegate {
    pub base: DebugDelegate,
}

impl NoopDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DebugDelegate::new() };
        this.base.vptr = rt::table!(NOOP_DELEGATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugDelegate::destroy(this as *mut DebugDelegate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopDelegateVtable {
    pub destroy: unsafe fn(*mut NoopDelegate),
    pub delete: unsafe fn(*mut NoopDelegate),
    pub script_compiled: unsafe fn(*mut NoopDelegate, usize, bool),
    pub break_program_requested: unsafe fn(*mut NoopDelegate, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut NoopDelegate, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut NoopDelegate, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut NoopDelegate, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut NoopDelegate, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut NoopDelegate, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut NoopDelegate, usize, i32, bool, usize),
}

pub static NOOP_DELEGATE_VTABLE: rt::Const<(rt::VTable<NoopDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoopDelegateVtable {
        destroy: NoopDelegate::destroy,
        delete: |p0| unsafe {
            NoopDelegate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        script_compiled: |p0, p1, p2| unsafe {
            DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            DebugDelegate::break_program_requested(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::exception_thrown(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_be_skipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::breakpoint_condition_evaluated(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

pub unsafe fn check_side_effect_free_accesses(
    isolate: *mut Isolate,
    call_getter: Local<String>,
    call_setter: Local<String>,
) {
    let iterations_count_for_ic_progression: i32 = 20;
    let context = Isolate::get_current_context(isolate);
    let i_isolate = isolate as *mut isolate::Isolate;
    let mut delegate = NoopDelegate::new();
    Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
    let mut func = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        call_getter,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    // Check getter. Run enough number of times to ensure IC creates data handler.
    for _ in 0..iterations_count_for_ic_progression {
        rt::object!(try_catch = TryCatch::construct(isolate));
        check!(evaluate_global(isolate, call_getter, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, true).is_empty(), c"EvaluateGlobal( isolate, call_getter, v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect, true) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        // Ensure that IC state progresses.
        check!(
            !Script::run(Local::<Script>::arrow(&raw const func), context).is_empty(),
            c"!func->Run(context).IsEmpty()"
        );
    }
    func = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        call_setter,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    // Check setter. Run enough number of times to ensure IC creates data handler.
    for _ in 0..iterations_count_for_ic_progression {
        rt::object!(try_catch = TryCatch::construct(isolate));
        check!(evaluate_global(isolate, call_setter, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, true).is_empty(), c"EvaluateGlobal( isolate, call_setter, v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect, true) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        // Ensure that IC state progresses.
        check!(
            !Script::run(Local::<Script>::arrow(&raw const func), context).is_empty(),
            c"!func->Run(context).IsEmpty()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorsWithSideEffectsTest {
    pub base: TestWithContext,
}

impl AccessorTestAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        let templ_with_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(empty_callback),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ_no_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(empty_callback),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        // Install non-native properties with side effects
        Object::set_accessor_property(
            Local::<Object>::arrow(&raw const obj),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"get".as_ptr())),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ_with_sideffect),
                TestWithContext::context(this as *const TestWithContext),
            )),
            Local::<Function>::new(),
            NONE,
        );
        Object::set_accessor_property(
            Local::<Object>::arrow(&raw const obj),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"set".as_ptr())),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ_no_sideffect),
                TestWithContext::context(this as *const TestWithContext),
            )),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ_with_sideffect),
                TestWithContext::context(this as *const TestWithContext),
            )),
            NONE,
        );
        TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callGetter()".as_ptr()),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AccessorsWithSideEffects".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 496)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 496), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 496), UniquePtrAccessorTestAccessorsWithSideEffectsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestAccessorsWithSideEffectsTest>, UniquePtrAccessorTestAccessorsWithSideEffectsTest>(TestFactoryImpl::<AccessorTestAccessorsWithSideEffectsTest>::new_accessor_test_accessors_with_side_effects_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestAccessorsWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorsWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub setup: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorsWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestAccessorsWithSideEffectsTestVtable {
        destroy: AccessorTestAccessorsWithSideEffectsTest::destroy,
        delete: |p0| unsafe {
            AccessorTestAccessorsWithSideEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestAccessorsWithSideEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestTemplateAccessorsWithSideEffectsTest {
    pub base: TestWithContext,
}

impl AccessorTestTemplateAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ_with_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(empty_callback),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ_no_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(empty_callback),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"get".as_ptr())),
            templ_with_sideffect,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"set".as_ptr())),
            templ_no_sideffect,
            templ_with_sideffect,
            NONE,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callGetter()".as_ptr()),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_template_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TemplateAccessorsWithSideEffects".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 537)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 537), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 537), UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestTemplateAccessorsWithSideEffectsTest>, UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest>(TestFactoryImpl::<AccessorTestTemplateAccessorsWithSideEffectsTest>::new_accessor_test_template_accessors_with_side_effects_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestTemplateAccessorsWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestTemplateAccessorsWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub setup: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestTemplateAccessorsWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestTemplateAccessorsWithSideEffectsTestVtable {
        destroy: AccessorTestTemplateAccessorsWithSideEffectsTest::destroy,
        delete: |p0| unsafe {
            AccessorTestTemplateAccessorsWithSideEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestTemplateAccessorsWithSideEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    pub base: TestWithContext,
}

impl AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"get".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"set".as_ptr())),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callGetter()".as_ptr()),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_native_template_accessor_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NativeTemplateAccessorWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                569,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<AccessorTestNativeTemplateAccessorWithSideEffectsTest>,
                    UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest,
                >(TestFactoryImpl::<
                    AccessorTestNativeTemplateAccessorWithSideEffectsTest,
                >::new_accessor_test_native_template_accessor_with_side_effects_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestNativeTemplateAccessorWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub setup:
        unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestNativeTemplateAccessorWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestNativeTemplateAccessorWithSideEffectsTestVtable {
        destroy: AccessorTestNativeTemplateAccessorWithSideEffectsTest::destroy,
        delete: |p0| unsafe {
            AccessorTestNativeTemplateAccessorWithSideEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestNativeTemplateAccessorWithSideEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestNativeAccessorsWithSideEffectsTest {
    pub base: TestWithContext,
}

impl AccessorTestNativeAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Install native data property with side effects.
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"get".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"set".as_ptr())),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callGetter()".as_ptr()),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_native_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NativeAccessorsWithSideEffects".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 595)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 595), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 595), UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestNativeAccessorsWithSideEffectsTest>, UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest>(TestFactoryImpl::<AccessorTestNativeAccessorsWithSideEffectsTest>::new_accessor_test_native_accessors_with_side_effects_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestNativeAccessorsWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestNativeAccessorsWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub setup: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestNativeAccessorsWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestNativeAccessorsWithSideEffectsTestVtable {
        destroy: AccessorTestNativeAccessorsWithSideEffectsTest::destroy,
        delete: |p0| unsafe {
            AccessorTestNativeAccessorsWithSideEffectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestNativeAccessorsWithSideEffectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Accessors can be allowlisted as side-effect-free via set_native_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetHasNoSideEffectTest {
    pub base: TestWithContext,
}

impl AccessorTestAccessorSetHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::Default, false))), TestWithContext::context(this as *const TestWithContext))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
        check_eq!(0, *SET_ACCESSOR_CALL_COUNT.p(), c"0 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AccessorSetHasNoSideEffect".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 621)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 621), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 621), UniquePtrAccessorTestAccessorSetHasNoSideEffectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestAccessorSetHasNoSideEffectTest>, UniquePtrAccessorTestAccessorSetHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestAccessorSetHasNoSideEffectTest>::new_accessor_test_accessor_set_has_no_side_effect_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestAccessorSetHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_VTABLE);
        // Accessors can be allowlisted as side-effect-free via set_native_data_property.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub setup: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorSetHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestAccessorSetHasNoSideEffectTestVtable {
        destroy: AccessorTestAccessorSetHasNoSideEffectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestAccessorSetHasNoSideEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestAccessorSetHasNoSideEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Set accessors can be allowlisted as side-effect-free via
/// set_native_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    pub base: TestWithContext,
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffectToReceiver,
        ));
        check!(Maybe::<bool>::from_just_move(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false))), TestWithContext::context(this as *const TestWithContext), Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"return value".as_ptr())))), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_eq!(0, *SET_ACCESSOR_CALL_COUNT.p(), c"0 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_set_native_data_property_set_side_effect_receiver_check1_test_test_info() {
    *ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetNativeDataPropertySetSideEffectReceiverCheck1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 663)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 663), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 663), UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>, UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>(TestFactoryImpl::<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>::new_accessor_test_set_native_data_property_set_side_effect_receiver_check1_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_VTABLE);
        // Set accessors can be allowlisted as side-effect-free via
        // set_native_data_property.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1TestVtable {
    pub destroy: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub delete: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub set_up: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub tear_down: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub test_body: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub setup: unsafe fn(
        *mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1TestVtable {
        destroy: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test::destroy,
        delete: |p0| unsafe {
            AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn construct_callback(info: *const FunctionCallbackInfo<Value>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    pub base: TestWithContext,
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(construct_callback),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"bar".as_ptr())),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasSideEffectToReceiver,
            SideEffectType::HasSideEffectToReceiver,
        );
        check!(Maybe::<bool>::from_just_move(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(this as *const TestWithContext)))), TestWithContext::context(this as *const TestWithContext), Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"f".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const templ), TestWithContext::context(this as *const TestWithContext)))))), c"context() ->Global() ->Set(context(), NewString(\"f\"), templ->GetFunction(context()).ToLocalChecked()) .FromJust()");
        check!(Maybe::<bool>::from_just_move(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"new f().bar".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false))), TestWithContext::context(this as *const TestWithContext), Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"return value".as_ptr())))), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"new f().bar\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"new f().bar = 1".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        check_eq!(1, *SET_ACCESSOR_CALL_COUNT.p(), c"1 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_set_native_data_property_set_side_effect_receiver_check2_test_test_info() {
    *ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetNativeDataPropertySetSideEffectReceiverCheck2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 696)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 696), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 696), UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>, UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>(TestFactoryImpl::<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>::new_accessor_test_set_native_data_property_set_side_effect_receiver_check2_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2TestVtable {
    pub destroy: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub delete: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub set_up: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub tear_down: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub test_body: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub setup: unsafe fn(
        *mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2TestVtable {
        destroy: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test::destroy,
        delete: |p0| unsafe {
            AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Accessors can be allowlisted as side-effect-free via set_native_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

impl AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::Default, false))), TestWithContext::context(this as *const TestWithContext))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_native_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AccessorSetNativeDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                730,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                730,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                730,
            ),
            UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest>,
                        UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest,
                    >(TestFactoryImpl::<
                        AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest,
                    >::new_accessor_test_accessor_set_native_data_property_has_no_side_effect_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE);
        // Accessors can be allowlisted as side-effect-free via set_native_data_property.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTestVtable {
        destroy: AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Accessors can be allowlisted as side-effect-free via set_lazy_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

impl AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_lazy_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe::<bool>::to_checked(&Object::set_lazy_data_property(
            Local::<Object>::arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::Default, false))), TestWithContext::context(this as *const TestWithContext))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_lazy_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AccessorSetLazyDataPropertyHasNoSideEffect".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 770)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 770), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 770), UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest>, UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest>::new_accessor_test_accessor_set_lazy_data_property_has_no_side_effect_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE);
        // Accessors can be allowlisted as side-effect-free via set_lazy_data_property.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTestVtable {
        destroy: AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

impl AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(string_getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo2".as_ptr())),
            Some(string_getter_plain),
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2 = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2".as_ptr()), EvaluateGlobalMode::Default, false))), TestWithContext::context(this as *const TestWithContext))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_native_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectTemplateSetNativeDataPropertyHasNoSideEffect".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 809)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 809), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 809), UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>, UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_native_data_property_has_no_side_effect_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTestVtable {
        destroy: AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

impl AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo2".as_ptr())),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2 = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2".as_ptr()), EvaluateGlobalMode::Default, false))), TestWithContext::context(this as *const TestWithContext))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_native_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectTemplateSetNativePropertyHasNoSideEffect".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 847)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 847), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 847), UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>, UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_native_property_has_no_side_effect_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTestVtable {
        destroy: AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

impl AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_lazy_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr())),
            Some(getter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_lazy_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo2".as_ptr())),
            Some(getter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj".as_ptr())),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2".as_ptr()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2 = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(TestWithIsolate::isolate(this as *const TestWithIsolate), TestWithIsolate::new_string(this as *mut TestWithIsolate, c"obj.foo2".as_ptr()), EvaluateGlobalMode::Default, false))), TestWithContext::context(this as *const TestWithContext))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_lazy_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ObjectTemplateSetLazyPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                885,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                885,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                885,
            ),
            UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest>,
                        UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest,
                    >(TestFactoryImpl::<
                        AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest,
                    >::new_accessor_test_object_template_set_lazy_property_has_no_side_effect_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTestVtable {
        destroy: AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest::destroy,
        delete: |p0| unsafe {
            AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn function_native_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    function_native_getter(rt::same_bytes(p0), p1)
}

pub unsafe fn function_native_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    Isolate::throw_error_string(
        PropertyCallbackInfo::<Value>::get_isolate(info),
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            c"side effect in getter".as_ptr(),
            NewStringType::Normal,
            -1,
        )),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    pub base: TestWithContext,
}

impl AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::make(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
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
            Template::set_native_data_property(
                Local::<FunctionTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"name".as_ptr())),
                Some(function_native_getter_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                TestWithContext::context(this as *const TestWithContext),
            ));
            check!(
                Maybe::<bool>::from_just_move(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                        this as *const TestWithContext
                    )))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"func".as_ptr()
                    )),
                    Local::<Value>::from_local_function(func)
                )),
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            check!(
                TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"func.bind()".as_ptr()).is_empty(),
                c"TryRunJS(\"func.bind()\").IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::make(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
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
            Template::set_native_data_property(
                Local::<FunctionTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"length".as_ptr(),
                )),
                Some(function_native_getter_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                TestWithContext::context(this as *const TestWithContext),
            ));
            check!(
                Maybe::<bool>::from_just_move(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                        this as *const TestWithContext
                    )))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"func".as_ptr()
                    )),
                    Local::<Value>::from_local_function(func)
                )),
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            check!(
                TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"func.bind()".as_ptr()).is_empty(),
                c"TryRunJS(\"func.bind()\").IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
    }
}

pub static ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_bind_function_template_set_native_data_property_test_test_info() {
    *ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BindFunctionTemplateSetNativeDataProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 932)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 932), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 932), UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestBindFunctionTemplateSetNativeDataPropertyTest>, UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest>(TestFactoryImpl::<AccessorTestBindFunctionTemplateSetNativeDataPropertyTest>::new_accessor_test_bind_function_template_set_native_data_property_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestBindFunctionTemplateSetNativeDataPropertyTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub delete: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub set_up: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub tear_down: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub test_body: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub setup:
        unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestBindFunctionTemplateSetNativeDataPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestBindFunctionTemplateSetNativeDataPropertyTestVtable {
        destroy: AccessorTestBindFunctionTemplateSetNativeDataPropertyTest::destroy,
        delete: |p0| unsafe {
            AccessorTestBindFunctionTemplateSetNativeDataPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestBindFunctionTemplateSetNativeDataPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_host_create_shadow_realm_context_callback(initiator_context: Local<Context>) -> MaybeLocal<Context> {
    let isolate = Isolate::get_current();
    let global_constructor = FunctionTemplate::make(
        isolate,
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
    let global_template =
        FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const global_constructor));
    // Check that getter is called on Function.prototype.bind.
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
        Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"func1".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        Some(|property: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(property);
            let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
            let templ = FunctionTemplate::make(
                isolate,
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
            Template::set_native_data_property(
                Local::<FunctionTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    c"name".as_ptr(),
                    NewStringType::Normal,
                    -1,
                ))),
                Some(function_native_getter_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            ReturnValue::<Value>::set_local::<Function>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                    Local::<FunctionTemplate>::arrow(&raw const templ),
                    Isolate::get_current_context(isolate),
                )),
            );
        }),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    // Check that getter is called on Function.prototype.bind.
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
        Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"func2".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        Some(|property: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(property);
            let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
            let templ = FunctionTemplate::make(
                isolate,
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
            Template::set_native_data_property(
                Local::<FunctionTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    c"length".as_ptr(),
                    NewStringType::Normal,
                    -1,
                ))),
                Some(function_native_getter_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            ReturnValue::<Value>::set_local::<Function>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                    Local::<FunctionTemplate>::arrow(&raw const templ),
                    Isolate::get_current_context(isolate),
                )),
            );
        }),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    MaybeLocal::from_local(Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(global_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    ))
}

pub unsafe fn test_host_create_shadow_realm_context_callback_plain(p0: usize) -> MaybeLocal<Context> {
    test_host_create_shadow_realm_context_callback(rt::same_bytes(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    pub base: TestShadowRealmWithContext,
}

impl AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_3!(V8_FLAGS.harmony_shadow_realm, c"i::v8_flags.harmony_shadow_realm");
        Isolate::set_host_create_shadow_realm_context_callback(
            WithIsolateScopeMixin::<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >::isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >,
            ),
            Some(test_host_create_shadow_realm_context_callback_plain),
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        )));
        // Check that getter is called on WrappedFunctionCreate.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixin::<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >::isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<
                            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    >
                ))
            );
            check!(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >::try_run_js(
                    this as *mut WithIsolateScopeMixin<
                        WithIsolateMixin<
                            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    >,
                    c"new ShadowRealm().evaluate('globalThis.func1')".as_ptr()
                )
                .is_empty(),
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func1')\").IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            rt::scoped!(
                string,
                message = {
                    rt::temp!(t, Utf8Value);
                    Utf8Value::construct(
                        t.p(),
                        WithIsolateScopeMixin::<
                            WithIsolateMixin<
                                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                                { CountersMode::NoCounters as u32 },
                            >,
                        >::isolate(
                            this as *const WithIsolateScopeMixin<
                                WithIsolateMixin<
                                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                                    { CountersMode::NoCounters as u32 },
                                >,
                            >,
                        ),
                        TryCatch::exception(try_catch),
                    );
                    string::with_s(Utf8Value::deref_mut(t.live()), rt::zeroed!(allocator<i8>))
                }
            );
            let _cmp = cmp_eq_impl_string_2(
                &raw const message,
                &rt::scoped(string::with_s(
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            rt::check!(_cmp, v8_fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
        // Check that getter is called on WrappedFunctionCreate.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixin::<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >::isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<
                            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    >
                ))
            );
            check!(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >::try_run_js(
                    this as *mut WithIsolateScopeMixin<
                        WithIsolateMixin<
                            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    >,
                    c"new ShadowRealm().evaluate('globalThis.func2')".as_ptr()
                )
                .is_empty(),
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func2')\").IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            rt::scoped!(
                string,
                message = {
                    rt::temp!(t, Utf8Value);
                    Utf8Value::construct(
                        t.p(),
                        WithIsolateScopeMixin::<
                            WithIsolateMixin<
                                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                                { CountersMode::NoCounters as u32 },
                            >,
                        >::isolate(
                            this as *const WithIsolateScopeMixin<
                                WithIsolateMixin<
                                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                                    { CountersMode::NoCounters as u32 },
                                >,
                            >,
                        ),
                        TryCatch::exception(try_catch),
                    );
                    string::with_s(Utf8Value::deref_mut(t.live()), rt::zeroed!(allocator<i8>))
                }
            );
            let _cmp = cmp_eq_impl_string_2(
                &raw const message,
                &rt::scoped(string::with_s(
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            rt::check!(_cmp, v8_fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
    }
}

pub static ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_with_shadow_realm_wrap_function_template_set_native_data_property_test_test_info() {
    *ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AccessorTestWithShadowRealm".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WrapFunctionTemplateSetNativeDataProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1013)).0, get_type_id_test_shadow_realm_with_context(), SuiteApiResolver::<TestShadowRealmWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 1013), SuiteApiResolver::<TestShadowRealmWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".as_ptr(), 1013), UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>, UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>(TestFactoryImpl::<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>::new_accessor_test_with_shadow_realm_wrap_function_template_set_native_data_property_test())).0) as *mut TestFactoryBase)
    };
}

impl AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestShadowRealmWithContext::construct_test(this as *mut TestShadowRealmWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestShadowRealmWithContext::destroy_test(this as *mut TestShadowRealmWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub delete: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub set_up: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub tear_down: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub test_body: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub setup: unsafe fn(
        *mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTestVtable {
        destroy: AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest::destroy,
        delete: |p0| unsafe {
            AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
