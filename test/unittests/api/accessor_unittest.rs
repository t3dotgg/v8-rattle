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
use crate::lib::string::basic_string;
use crate::lib::vector::VectorI32Allocator;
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
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin, WithIsolateScopeMixinVtable,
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
    CodeLocation, SuiteApiResolverTestShadowRealmWithContext, SuiteApiResolverTestWithContext, TestFactoryBase,
    TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// The goal is to avoid the callback.
pub unsafe fn unreachable_callback(info: *const FunctionCallbackInfo<Value>) { unreachable!() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestCachedAccessorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            );
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let priv_ = Private::for_api(isolate, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Foo#draft".as_ptr()));
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const foo) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"draft".as_ptr(),
            )),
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
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        // Install the private property on the instance.
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
                priv_,
                Local::<Value>::from_local_primitive(undefined(isolate))
            )),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Access cached accessor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()), c"RunJS(\"obj.draft\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.draft".as_ptr()));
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
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
                priv_,
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"Shhh, I'm private!".as_ptr()
                ))
            )),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, NewString(\"Shhh, I'm private!\")) .FromJust()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"Shhh, I'm private!".as_ptr())), c"RunJS(\"obj.draft\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.draft".as_ptr()));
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
            PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"Shhh, I'm private!".as_ptr())), c"RunJS(\"var result = '';\" \"for (var i = 0; i < 10; ++i) { \" \"  result = obj.draft; \" \"} \" \"result; \")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result = '';for (var i = 0; i < 10; ++i) {   result = obj.draft; } result; ".as_ptr()));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestCachedAccessorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CachedAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrAccessorTestCachedAccessorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestCachedAccessorTest>>(
                    TestFactoryImplVtable::<AccessorTestCachedAccessorTest>::new_accessor_test_cached_accessor_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestCachedAccessorTest {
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
            &raw const ACCESSOR_TEST_CACHED_ACCESSOR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestCachedAccessorTurboFanTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            );
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        let priv_ = Private::for_api(isolate, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Foo#draft".as_ptr()));
        // Install the private property on the template.
        // foo->set_private(priv, v8::Undefined(isolate));

        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const foo) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"draft".as_ptr(),
            )),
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
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        // Install the private property on the instance.
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
                priv_,
                Local::<Value>::from_local_primitive(undefined(isolate))
            )),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Access surrogate accessor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()), c"RunJS(\"obj.draft\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.draft".as_ptr()));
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
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 123))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 123)) .FromJust()"
        );
        // Test ICs.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = obj.draft;  }  return x;};%PrepareFunctionForOptimization(f);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(\"f()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"f()".as_ptr()));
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
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 456))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test TurboFan.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"%OptimizeFunctionOnNextCall(f);".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)), c"RunJS(\"f()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"f()".as_ptr()));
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
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 456))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test non-global ICs.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function g() {  var x = obj;  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;};%PrepareFunctionForOptimization(g);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)), c"RunJS(\"g()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"g()".as_ptr()));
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
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                priv_,
                Local::<Value>::from_local_integer(Integer::make(isolate, 789))
            )),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 789)) .FromJust()"
        );
        // Test non-global access in TurboFan.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"%OptimizeFunctionOnNextCall(g);".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(789)), c"RunJS(\"g()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"g()".as_ptr()));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestCachedAccessorTurboFanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CachedAccessorTurboFan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrAccessorTestCachedAccessorTurboFanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestCachedAccessorTurboFanTest>>(TestFactoryImplVtable::<AccessorTestCachedAccessorTurboFanTest>::new_accessor_test_cached_accessor_turbo_fan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestCachedAccessorTurboFanTest {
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
            &raw const ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestCachedAccessorOnGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let templ = FunctionTemplate::make(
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        let priv_ = Private::for_api(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Foo#draft".as_ptr()));
        Template::set_accessor_property(Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"draft".as_ptr())), FunctionTemplate::new_with_cache(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(unreachable_callback), priv_, Local::<Data>::from_local_value(Local::<Value>::new()), Local::<Signature>::new(), 0, SideEffectType::HasSideEffect), Local::<FunctionTemplate>::new(), NONE);
        let ctx = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                priv_,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )))
            )),
            c"obj->SetPrivate(isolate()->GetCurrentContext(), priv, v8::Undefined(isolate())) .FromJust()"
        );
        {
            rt::object!(context_scope = ContextScope::construct(ctx));
            // Access surrogate accessor.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()), c"RunJS(\"draft\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"draft".as_ptr()));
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
                Maybe::<bool>::from_just_mut(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    priv_,
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            123
                        )
                    )
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 123)) .FromJust()"
            );
            // Test ICs.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = draft;  }  return x;}%PrepareFunctionForOptimization(f);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(\"f()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"f()".as_ptr()));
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
                Maybe::<bool>::from_just_mut(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    priv_,
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            456
                        )
                    )
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
            );
            // Test TurboFan.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(f);".as_ptr(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)), c"RunJS(\"f()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"f()".as_ptr()));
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
                Maybe::<bool>::from_just_mut(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    priv_,
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            456
                        )
                    )
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
            );
            // Test non-global ICs.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var x = this;function g() {  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;}%PrepareFunctionForOptimization(g);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(456)), c"RunJS(\"g()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"g()".as_ptr()));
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
                Maybe::<bool>::from_just_mut(&mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    priv_,
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            789
                        )
                    )
                )),
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 789)) .FromJust()"
            );
            // Test non-global access in TurboFan.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(g);".as_ptr(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(789)), c"RunJS(\"g()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"g()".as_ptr()));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CachedAccessorOnGlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestCachedAccessorOnGlobalObjectTest>>(TestFactoryImplVtable::<AccessorTestCachedAccessorOnGlobalObjectTest>::new_accessor_test_cached_accessor_on_global_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectTest {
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
            &raw const ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let templ = FunctionTemplate::make(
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        let priv_ = Private::for_api(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Foo#draft".as_ptr()));
        Template::set_accessor_property(Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"draft".as_ptr())), FunctionTemplate::new_with_cache(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(unreachable_callback), priv_, Local::<Data>::from_local_value(Local::<Value>::new()), Local::<Signature>::new(), 0, SideEffectType::HasSideEffect), FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(counting_setter_callback), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0), NONE);
        let ctx = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            Maybe::<bool>::from_just_mut(
                &mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    ctx,
                    priv_,
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            11
                        )
                    )
                )
            ),
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 11)).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_private(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                priv_,
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"str".as_ptr()
                ))
            )),
            c"obj->SetPrivate(ctx, priv, NewString(\"str\")).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_mut(
                &mut Object::set_private(
                    Local::<Object>::arrow(&raw const obj),
                    ctx,
                    priv_,
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            123
                        )
                    )
                )
            ),
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 123)).FromJust()"
        );
        {
            rt::object!(context_scope = ContextScope::construct(ctx));
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"function f(v) { globalThis.draft = v; }%PrepareFunctionForOptimization(f);f(1); f(2);%OptimizeMaglevOnNextCall(f);f(3);%OptimizeFunctionOnNextCall(f);f(4);".as_ptr());
            // The setter must have been invoked for every store, and the private cache
            // value must be untouched by the stores.
            check_eq!(4, *CACHED_ACCESSOR_SETTER_CALL_COUNT.p(), c"4 == cached_accessor_setter_call_count");
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"draft\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"draft".as_ptr()));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CachedAccessorOnGlobalObjectStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                250,
            ),
            UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestCachedAccessorOnGlobalObjectStoreTest>>(TestFactoryImplVtable::<AccessorTestCachedAccessorOnGlobalObjectStoreTest>::new_accessor_test_cached_accessor_on_global_object_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectStoreTest {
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
            &raw const ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let templ = FunctionTemplate::make(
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        let priv_ = Private::for_api(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Foo#draft".as_ptr()));
        let cached_getter = FunctionTemplate::new_with_cache(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(unreachable_callback),
            priv_,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            SideEffectType::HasSideEffect,
        );
        Template::set_private(Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template, priv_, Local::<Data>::from_local_integer(Integer::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 123)), DONT_DELETE);
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"draft".as_ptr(),
            )),
            cached_getter,
            Local::<FunctionTemplate>::new(),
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
                c"draft2".as_ptr(),
            )),
            cached_getter,
            Local::<FunctionTemplate>::new(),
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
                c"draft3".as_ptr(),
            )),
            cached_getter,
            Local::<FunctionTemplate>::new(),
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
                c"keep".as_ptr(),
            )),
            cached_getter,
            Local::<FunctionTemplate>::new(),
            DONT_DELETE,
        );
        let ctx = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"function loadGlobal() { return draft; }function loadProp(o) { return o.draft; }function loadGlobal2() { return draft2; }function loadProp2(o) { return o.draft2; }function loadGlobal3() { return draft3; }function loadProp3(o) { return o.draft3; }function loadKeep() { return keep; }%PrepareFunctionForOptimization(loadGlobal);%PrepareFunctionForOptimization(loadProp);%PrepareFunctionForOptimization(loadGlobal2);%PrepareFunctionForOptimization(loadProp2);%PrepareFunctionForOptimization(loadGlobal3);%PrepareFunctionForOptimization(loadProp3);%PrepareFunctionForOptimization(loadKeep);for (let i = 0; i < 10; i++) {  loadGlobal(); loadProp(globalThis);  loadGlobal2(); loadProp2(globalThis);  loadGlobal3(); loadProp3(globalThis);  loadKeep();}%OptimizeFunctionOnNextCall(loadGlobal);%OptimizeFunctionOnNextCall(loadProp);%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);%OptimizeFunctionOnNextCall(loadKeep);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadGlobal()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadProp(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp(globalThis)".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadGlobal2()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal2()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp2(globalThis)".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal3()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp3(globalThis)".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadKeep()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadKeep()".as_ptr()));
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"Object.defineProperty(globalThis, 'draft', {  value: 42, configurable: true, writable: true});".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(42)), c"RunJS(ctx, \"loadGlobal()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(42)), c"RunJS(ctx, \"loadProp(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp(globalThis)".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadKeep()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadKeep()".as_ptr()));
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal2(); loadProp2(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadGlobal2()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal2()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp2(globalThis)".as_ptr()));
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"delete globalThis.draft2;".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsUndefinedMatcher>::call_2::<Local<Value>, false>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsUndefinedMatcher>(is_undefined()), c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp2(globalThis)".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"undefined".as_ptr())), c"RunJS(ctx, \"typeof draft2\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"typeof draft2".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadKeep()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadKeep()".as_ptr()));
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal3(); loadProp3(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal3()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp3(globalThis)".as_ptr()));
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"let draft3 = 99;".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(99)), c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadGlobal3()".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadProp3(globalThis)".as_ptr()));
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
                PredicateFormatterFromMatcher::<IsInt32MatcherP>::call::<Local<Value>, IsInt32MatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsInt32MatcherP>(is_int32(123)), c"RunJS(ctx, \"loadKeep()\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, ctx, c"loadKeep()".as_ptr()));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CachedAccessorOnGlobalObjectReconfigureAndDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                296,
            ),
            UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>>(TestFactoryImplVtable::<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>::new_accessor_test_cached_accessor_on_global_object_reconfigure_and_delete_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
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
            &raw const ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestRedeclareAccessorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let templ = FunctionTemplate::make(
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
        let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            None,
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            DONT_DELETE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let ctx = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Declare function.
        let code = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function foo() {};".as_ptr());
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestRedeclareAccessorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RedeclareAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                430,
            ),
            UniquePtrAccessorTestRedeclareAccessorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestRedeclareAccessorTest>>(TestFactoryImplVtable::<AccessorTestRedeclareAccessorTest>::new_accessor_test_redeclare_accessor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestRedeclareAccessorTest {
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
            &raw const ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Re-declaration of non-configurable accessors should throw.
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
        this.base.vptr = &raw const NOOP_DELEGATE_VTABLE.0.0.slots as *const rt::Table;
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
    pub break_program_requested: unsafe fn(*mut NoopDelegate, usize, *const VectorI32Allocator, u32),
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
                ExceptionType::exception_type(p5),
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        let templ_with_sideffect = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"get".as_ptr(),
            )),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ_with_sideffect),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
            Local::<Function>::new(),
            NONE,
        );
        Object::set_accessor_property(
            Local::<Object>::arrow(&raw const obj),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"set".as_ptr(),
            )),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ_no_sideffect),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ_with_sideffect),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
            NONE,
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callGetter()".as_ptr()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callSetter()".as_ptr()));
    }
}

pub static ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestAccessorsWithSideEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccessorsWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    496,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrAccessorTestAccessorsWithSideEffectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestAccessorsWithSideEffectsTest>>(TestFactoryImplVtable::<AccessorTestAccessorsWithSideEffectsTest>::new_accessor_test_accessors_with_side_effects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestAccessorsWithSideEffectsTest {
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
            &raw const ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestTemplateAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ_with_sideffect = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"get".as_ptr(),
            )),
            templ_with_sideffect,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"set".as_ptr(),
            )),
            templ_no_sideffect,
            templ_with_sideffect,
            NONE,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callGetter()".as_ptr()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callSetter()".as_ptr()));
    }
}

pub static ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_template_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TemplateAccessorsWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                537,
            ),
            UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestTemplateAccessorsWithSideEffectsTest>>(TestFactoryImplVtable::<AccessorTestTemplateAccessorsWithSideEffectsTest>::new_accessor_test_template_accessors_with_side_effects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestTemplateAccessorsWithSideEffectsTest {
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
            &raw const ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"get".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"set".as_ptr(),
            )),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callGetter()".as_ptr()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callSetter()".as_ptr()));
    }
}

pub static ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_native_template_accessor_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NativeTemplateAccessorWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestNativeTemplateAccessorWithSideEffectsTest>>(TestFactoryImplVtable::<AccessorTestNativeTemplateAccessorWithSideEffectsTest>::new_accessor_test_native_template_accessor_with_side_effects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestNativeTemplateAccessorWithSideEffectsTest {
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
            &raw const ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestNativeAccessorsWithSideEffectsTest {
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
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Install native data property with side effects.
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"get".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"set".as_ptr(),
            )),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        check_side_effect_free_accesses(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callGetter()".as_ptr()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"callSetter()".as_ptr()));
    }
}

pub static ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_native_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NativeAccessorsWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    595,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                595,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                595,
            ),
            UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestNativeAccessorsWithSideEffectsTest>>(TestFactoryImplVtable::<AccessorTestNativeAccessorsWithSideEffectsTest>::new_accessor_test_native_accessors_with_side_effects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestNativeAccessorsWithSideEffectsTest {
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
            &raw const ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestAccessorSetHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        // Check that setter is not allowlisted.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::Default, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
        check_eq!(0, *SET_ACCESSOR_CALL_COUNT.p(), c"0 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestAccessorSetHasNoSideEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccessorSetHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    621,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                621,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                621,
            ),
            UniquePtrAccessorTestAccessorSetHasNoSideEffectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestAccessorSetHasNoSideEffectTest>>(TestFactoryImplVtable::<AccessorTestAccessorSetHasNoSideEffectTest>::new_accessor_test_accessor_set_has_no_side_effect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestAccessorSetHasNoSideEffectTest {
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
            &raw const ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Accessors can be allowlisted as side-effect-free via set_native_data_property.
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffectToReceiver,
        ));
        check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"return value".as_ptr())))), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_eq!(0, *SET_ACCESSOR_CALL_COUNT.p(), c"0 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_set_native_data_property_set_side_effect_receiver_check1_test_test_info() {
    *ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetNativeDataPropertySetSideEffectReceiverCheck1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                663,
            ),
            UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>>(TestFactoryImplVtable::<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>::new_accessor_test_set_native_data_property_set_side_effect_receiver_check1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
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
            &raw const ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Set accessors can be allowlisted as side-effect-free via
        // set_native_data_property.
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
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
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"bar".as_ptr(),
            )),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasSideEffectToReceiver,
            SideEffectType::HasSideEffectToReceiver,
        );
        check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"f".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const templ), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)))))), c"context() ->Global() ->Set(context(), NewString(\"f\"), templ->GetFunction(context()).ToLocalChecked()) .FromJust()");
        check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"new f().bar".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"return value".as_ptr())))), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"new f().bar\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"new f().bar = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        check_eq!(1, *SET_ACCESSOR_CALL_COUNT.p(), c"1 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_set_native_data_property_set_side_effect_receiver_check2_test_test_info() {
    *ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetNativeDataPropertySetSideEffectReceiverCheck2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    696,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                696,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                696,
            ),
            UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>>(TestFactoryImplVtable::<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>::new_accessor_test_set_native_data_property_set_side_effect_receiver_check2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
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
            &raw const ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe::<bool>::to_checked(&Object::set_native_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        // Check that setter is not allowlisted.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::Default, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_native_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccessorSetNativeDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    730,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                730,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                730,
            ),
            UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest>>(TestFactoryImplVtable::<AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest>::new_accessor_test_accessor_set_native_data_property_has_no_side_effect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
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
            &raw const ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Accessors can be allowlisted as side-effect-free via set_native_data_property.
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe::<bool>::to_checked(&Object::set_lazy_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        ));
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe::<bool>::to_checked(&Object::set_lazy_data_property(
            Local::<Object>::arrow(&raw const obj),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        // Check that setter is not allowlisted.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::Default, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_lazy_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccessorSetLazyDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    770,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                770,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                770,
            ),
            UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest>,
                >(TestFactoryImplVtable::<
                    AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest,
                >::new_accessor_test_accessor_set_lazy_data_property_has_no_side_effect_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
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
            &raw const ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Accessors can be allowlisted as side-effect-free via set_lazy_data_property.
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(string_getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo2".as_ptr(),
            )),
            Some(string_getter_plain),
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        // Check that setter is not allowlisted.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2 = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2".as_ptr()), EvaluateGlobalMode::Default, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_native_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectTemplateSetNativeDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    809,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                809,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                809,
            ),
            UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>>(TestFactoryImplVtable::<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_native_data_property_has_no_side_effect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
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
            &raw const ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo2".as_ptr(),
            )),
            Some(getter_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        // Check that setter is not allowlisted.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2 = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2".as_ptr()), EvaluateGlobalMode::Default, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_native_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectTemplateSetNativePropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    847,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                847,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                847,
            ),
            UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>>(TestFactoryImplVtable::<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_native_property_has_no_side_effect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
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
            &raw const ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let i_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::set_debug_delegate(isolate::Isolate::debug(i_isolate), &raw mut delegate as *mut DebugDelegate);
        let templ = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_lazy_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(getter_plain),
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_lazy_data_property(
            Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo2".as_ptr(),
            )),
            Some(getter_plain),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"obj".as_ptr()
                )),
                Local::<Value>::from_local_object(obj)
            )),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false));
        // Check that setter is not allowlisted.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2 = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check_ne!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"obj.foo2".as_ptr()), EvaluateGlobalMode::Default, false))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_lazy_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectTemplateSetLazyPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    885,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                885,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                885,
            ),
            UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest>>(TestFactoryImplVtable::<AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_lazy_property_has_no_side_effect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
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
            &raw const ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), None, Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
            Template::set_native_data_property(
                Local::<FunctionTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"name".as_ptr(),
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
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            check!(
                Maybe::<bool>::from_just_mut(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    )))),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"func".as_ptr()
                    )),
                    Local::<Value>::from_local_function(func)
                )),
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"func.bind()".as_ptr()).is_empty(), c"TryRunJS(\"func.bind()\").IsEmpty()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), None, Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
            Template::set_native_data_property(
                Local::<FunctionTemplate>::arrow(&raw const templ) as *mut Template,
                Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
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
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            check!(
                Maybe::<bool>::from_just_mut(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    )))),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"func".as_ptr()
                    )),
                    Local::<Value>::from_local_function(func)
                )),
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"func.bind()".as_ptr()).is_empty(), c"TryRunJS(\"func.bind()\").IsEmpty()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
    }
}

pub static ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_bind_function_template_set_native_data_property_test_test_info() {
    *ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BindFunctionTemplateSetNativeDataProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    932,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                932,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                932,
            ),
            UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<AccessorTestBindFunctionTemplateSetNativeDataPropertyTest>,
                >(TestFactoryImplVtable::<
                    AccessorTestBindFunctionTemplateSetNativeDataPropertyTest,
                >::new_accessor_test_bind_function_template_set_native_data_property_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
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
            &raw const ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        TestHostCreateShadowRealmContextCallbackClosure::to_fn(&TestHostCreateShadowRealmContextCallbackClosure {
            _empty: 0,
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
        TestHostCreateShadowRealmContextCallbackClosure_2::to_fn(&TestHostCreateShadowRealmContextCallbackClosure_2 {
            _empty: 0,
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

impl TestHostCreateShadowRealmContextCallbackClosure {
    #[inline]
    pub unsafe fn __invoke(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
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
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHostCreateShadowRealmContextCallbackClosure {
    pub _empty: u8,
}

impl TestHostCreateShadowRealmContextCallbackClosure_2 {
    #[inline]
    pub unsafe fn __invoke(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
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
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHostCreateShadowRealmContextCallbackClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
    >,
}

impl AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_3!((*V8_FLAGS.p()).harmony_shadow_realm, c"i::v8_flags.harmony_shadow_realm");
        Isolate::set_host_create_shadow_realm_context_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>), Some(test_host_create_shadow_realm_context_callback_plain));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
        )));
        // Check that getter is called on WrappedFunctionCreate.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >
                ))
            );
            check!(
                WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >::try_run_js(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >,
                    c"new ShadowRealm().evaluate('globalThis.func1')".as_ptr()
                )
                .is_empty(),
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func1')\").IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            rt::local!(message, basic_string<i8>);
            {
                rt::temp!(t, Utf8Value);
                Utf8Value::construct(
                    t.p(),
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    TryCatch::exception(try_catch),
                );
                <basic_string<i8>>::construct_with_s(message, Utf8Value::deref(t.live()), rt::zeroed!(allocator<i8>));
            }
            let _message = rt::guard(message);
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                cmp_eq_impl_string_2(message, t.live())
            };
            rt::check!(_cmp, v8_fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
        // Check that getter is called on WrappedFunctionCreate.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >
                ))
            );
            check!(
                WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >::try_run_js(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >,
                    c"new ShadowRealm().evaluate('globalThis.func2')".as_ptr()
                )
                .is_empty(),
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func2')\").IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            rt::local!(message, basic_string<i8>);
            {
                rt::temp!(t, Utf8Value);
                Utf8Value::construct(
                    t.p(),
                    WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                        >,
                    ),
                    TryCatch::exception(try_catch),
                );
                <basic_string<i8>>::construct_with_s(message, Utf8Value::deref(t.live()), rt::zeroed!(allocator<i8>));
            }
            let _message = rt::guard(message);
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                cmp_eq_impl_string_2(message, t.live())
            };
            rt::check!(_cmp, v8_fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
    }
}

pub static ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_with_shadow_realm_wrap_function_template_set_native_data_property_test_test_info() {
    *ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AccessorTestWithShadowRealm".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WrapFunctionTemplateSetNativeDataProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1013,
                );
                t_2.live()
            },
            get_type_id_test_shadow_realm_with_context(),
            SuiteApiResolverTestShadowRealmWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                1013,
            ),
            SuiteApiResolverTestShadowRealmWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                1013,
            ),
            UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>>(TestFactoryImplVtable::<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>::new_accessor_test_with_shadow_realm_wrap_function_template_set_native_data_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            >,
        );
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
