// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-object-unittest.cc

use crate::include::v8_callbacks::AccessType;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DONT_ENUM, NONE, Object, PropertyDescriptor, SideEffectType};
use crate::include::v8_primitive::{Name, NewStringType, String, Symbol, null};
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
    UniquePtrLapContextTestCurrentContextInLazyAccessorOnInterfaceTest,
    UniquePtrLapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest,
    UniquePtrLapContextTestCurrentContextInLazyAccessorOnPrototypeTest,
    UniquePtrObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest,
    UniquePtrTryGetWithNoSideEffectsTestAccessChecksTest,
    UniquePtrTryGetWithNoSideEffectsTestAccessorsAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestCrossContextAccessTest, UniquePtrTryGetWithNoSideEffectsTestDataPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestGlobalObjectTest,
    UniquePtrTryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest,
    UniquePtrTryGetWithNoSideEffectsTestMissingPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestProxiesAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_isolate_with_isolate_scope_mixin,
    get_type_id_try_get_with_no_side_effects_test,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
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
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn accessor_name_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    accessor_name_getter_callback(rt::same_bytes(p0), p1)
}

pub unsafe fn accessor_name_getter_callback(p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        let property_name = String::new_from_utf8_literal_with_type::<4, 4>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        );
        rt::object!(prop_desc = PropertyDescriptor::construct());
        PropertyDescriptor::set_configurable(prop_desc, false);
        Maybe::<bool>::to_checked(&Object::define_property(
            Local::<Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(property_name),
            prop_desc,
        ));
        let result = Object::set_native_data_property(
            Local::<Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Name>::from_local(property_name),
            Some(accessor_name_getter_callback_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_just()),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just(&raw const result)),
                    expected_result: false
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.FromJust()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: false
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetAccessorWhenUnconfigurablePropAlreadyDefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest>>(TestFactoryImplVtable::<ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest>::new_object_test_set_accessor_when_unconfigurable_prop_already_defined_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest {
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
            &raw const OBJECT_TEST_SET_ACCESSOR_WHEN_UNCONFIGURABLE_PROP_ALREADY_DEFINED_TEST_VTABLE.0.0.slots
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
pub struct ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub delete: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub set_up: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub tear_down: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub test_body: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub setup: unsafe fn(
        *mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_SET_ACCESSOR_WHEN_UNCONFIGURABLE_PROP_ALREADY_DEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTestVtable {
        destroy: ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest::destroy,
        delete: |p0| unsafe {
            ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This tag value has been picked arbitrarily between 0 and
/// V_EXTERNAL_POINTER_TAG_COUNT.
pub const CONTEXT_TAG: u16 = 25;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPrototypeTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LapContextTestCurrentContextInLazyAccessorOnPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The receiver object is created in |receiver_context|, but its prototype
        // object is created in |prototype_context|, and the property is accessed
        // from |caller_context|.
        let receiver_context = Context::make(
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
        let mut prototype_context = Context::make(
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
        let caller_context = Context::make(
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
        *CALL_COUNT.p() = 0;
        let function_template = FunctionTemplate::make(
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
            function_template,
        );
        let property_key = String::new_from_utf8_literal_with_type::<9, 9>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"property\0"),
            NewStringType::Normal,
        );
        let get_or_set = FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), LapContextTestCurrentContextInLazyAccessorOnPrototypeTestTestBodyClosure::to_fn(&LapContextTestCurrentContextInLazyAccessorOnPrototypeTestTestBodyClosure { _empty: 0 }), Local::<Data>::from_local_external(External::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut prototype_context as *mut rt::c_void, CONTEXT_TAG)), signature, 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const function_template,
            ))) as *mut Template,
            Local::<Name>::from_local(property_key),
            get_or_set,
            get_or_set,
            NONE,
        );
        // |object| is created in |receiver_context|, and |prototype| is created
        // in |prototype_context|.  And then, object.__proto__ = prototype.
        let interface_for_receiver = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const function_template),
            receiver_context,
        ));
        let interface_for_prototype = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const function_template),
            prototype_context,
        ));
        let prototype_key = String::new_from_utf8_literal_with_type::<10, 10>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"prototype\0"),
            NewStringType::Normal,
        );
        let prototype = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Function>::arrow(&raw const interface_for_prototype) as *mut Object,
            caller_context,
            Local::<Value>::from_local(prototype_key),
        ))
        .as_();
        let object = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const interface_for_receiver),
            receiver_context,
        ));
        Maybe::<bool>::to_checked(&Object::set_prototype(
            Local::<Object>::arrow(&raw const object),
            caller_context,
            Local::<Value>::from_local_object(prototype),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Context>, Local<Context>>(&raw mut gtest_ar, c"receiver_context".as_ptr(), c"object->GetCreationContext(isolate()).ToLocalChecked()".as_ptr(), &raw const receiver_context, &MaybeLocal::<Context>::to_local_checked(&mut Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const object), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Context>, Local<Context>>(&raw mut gtest_ar, c"prototype_context".as_ptr(), c"prototype->GetCreationContext(isolate()).ToLocalChecked()".as_ptr(), &raw const prototype_context, &MaybeLocal::<Context>::to_local_checked(&mut Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const prototype), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"call_count".as_ptr(), &0, CALL_COUNT.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const object),
            caller_context,
            Local::<Value>::from_local(property_key),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"call_count".as_ptr(), &1, CALL_COUNT.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&raw const object),
            caller_context,
            Local::<Value>::from_local(property_key),
            Local::<Value>::from_local_primitive(null(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"2".as_ptr(), c"call_count".as_ptr(), &2, CALL_COUNT.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test with a compiled version.
        let object_key = String::new_from_utf8_literal_with_type::<7, 7>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"object\0"),
            NewStringType::Normal,
        );
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const caller_context))),
            caller_context,
            Local::<Value>::from_local(object_key),
            Local::<Value>::from_local_object(object),
        ));
        rt::object!(scope = ContextScope::construct(caller_context));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(
                &MaybeLocal::<Script>::to_local_checked(
                    &mut Script::compile(
                        caller_context,
                        String::new_from_utf8_literal_with_type::<138, 138>(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            TEST_BODY_SCRIPT.p(),
                            NewStringType::Normal,
                        ),
                        std::ptr::null_mut::<ScriptOrigin>(),
                    ),
                ),
            ),
            caller_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"8".as_ptr(), c"call_count".as_ptr(), &8, CALL_COUNT.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lap_context_test_current_context_in_lazy_accessor_on_prototype_test_test_info() {
    *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLapContextTestCurrentContextInLazyAccessorOnPrototypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LapContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CurrentContextInLazyAccessorOnPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 46),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 46),
            UniquePtrLapContextTestCurrentContextInLazyAccessorOnPrototypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LapContextTestCurrentContextInLazyAccessorOnPrototypeTest>,
                >(TestFactoryImplVtable::<
                    LapContextTestCurrentContextInLazyAccessorOnPrototypeTest,
                >::new_lap_context_test_current_context_in_lazy_accessor_on_prototype_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// The number of calls of the accessor callback.
pub static CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPrototypeTestTestBodyClosure {
    pub _empty: u8,
}

impl LapContextTestCurrentContextInLazyAccessorOnPrototypeTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *CALL_COUNT.p() = (*CALL_COUNT.p()).wrapping_add(1);
        let prototype_context = *(External::value(
            Local::<External>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_external()),
            CONTEXT_TAG,
        ) as *mut Local<Context>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Context>, Local<Context>>(
                &raw mut gtest_ar,
                c"prototype_context".as_ptr(),
                c"info.GetIsolate()->GetCurrentContext()".as_ptr(),
                &raw const prototype_context,
                &Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_BODY_SCRIPT: rt::Const<[i8; 138]> = rt::Const::new(rt::chars(b"function f() { object.property; object.property = 0; } %PrepareFunctionForOptimization(f); f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

impl LapContextTestCurrentContextInLazyAccessorOnPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPrototypeTestVtable {
    pub destroy: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub delete: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub set_up: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub tear_down: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub test_body: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub setup:
        unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<LapContextTestCurrentContextInLazyAccessorOnPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LapContextTestCurrentContextInLazyAccessorOnPrototypeTestVtable {
        destroy: LapContextTestCurrentContextInLazyAccessorOnPrototypeTest::destroy,
        delete: |p0| unsafe {
            LapContextTestCurrentContextInLazyAccessorOnPrototypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LapContextTestCurrentContextInLazyAccessorOnPrototypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut receiver_context = Context::make(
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
        let caller_context = Context::make(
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
        *TEST_BODY_CALL_COUNT.p() = 0;
        let function_template = FunctionTemplate::make(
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
            function_template,
        );
        let property_key = String::new_from_utf8_literal_with_type::<9, 9>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"property\0"),
            NewStringType::Normal,
        );
        let get_or_set = FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestTestBodyClosure::to_fn(&LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestTestBodyClosure { _empty: 0 }), Local::<Data>::from_local_external(External::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut receiver_context as *mut rt::c_void, CONTEXT_TAG)), signature, 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const function_template,
            ))) as *mut Template,
            Local::<Name>::from_local(property_key),
            get_or_set,
            get_or_set,
            NONE,
        );
        let interface = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const function_template),
            receiver_context,
        ));
        let object = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const interface),
            receiver_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"call_count".as_ptr(),
                &0,
                TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const object),
            caller_context,
            Local::<Value>::from_local(property_key),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"call_count".as_ptr(),
                &1,
                TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&raw const object),
            caller_context,
            Local::<Value>::from_local(property_key),
            Local::<Value>::from_local_primitive(null(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"call_count".as_ptr(),
                &2,
                TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test with a compiled version.
        let object_key = String::new_from_utf8_literal_with_type::<7, 7>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"object\0"),
            NewStringType::Normal,
        );
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const caller_context))),
            caller_context,
            Local::<Value>::from_local(object_key),
            Local::<Value>::from_local_object(object),
        ));
        rt::object!(scope = ContextScope::construct(caller_context));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(
                &MaybeLocal::<Script>::to_local_checked(
                    &mut Script::compile(
                        caller_context,
                        String::new_from_utf8_literal_with_type::<137, 137>(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_BODY_SCRIPT
                                .p(),
                            NewStringType::Normal,
                        ),
                        std::ptr::null_mut::<ScriptOrigin>(),
                    ),
                ),
            ),
            caller_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"call_count".as_ptr(),
                &8,
                TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_lap_context_test_current_context_in_lazy_accessor_on_platform_object_test_test_info() {
    *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LapContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CurrentContextInLazyAccessorOnPlatformObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 117),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 117),
            UniquePtrLapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest>>(TestFactoryImplVtable::<LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest>::new_lap_context_test_current_context_in_lazy_accessor_on_platform_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// The number of calls of the accessor callback.
pub static TEST_BODY_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestTestBodyClosure {
    pub _empty: u8,
}

impl LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *TEST_BODY_CALL_COUNT.p() = (*TEST_BODY_CALL_COUNT.p()).wrapping_add(1);
        let receiver_context = *(External::value(
            Local::<External>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_external()),
            CONTEXT_TAG,
        ) as *mut Local<Context>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Context>, Local<Context>>(
                &raw mut gtest_ar,
                c"receiver_context".as_ptr(),
                c"info.GetIsolate()->GetCurrentContext()".as_ptr(),
                &raw const receiver_context,
                &Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_BODY_SCRIPT: rt::Const<[i8; 137]> = rt::Const::new(rt::chars(b"function f() { object.property; object.property = 0; } %PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

impl LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestVtable {
    pub destroy: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub delete: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub set_up: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub tear_down: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub test_body: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub setup: unsafe fn(
        *mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestVtable {
        destroy: LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest::destroy,
        delete: |p0| unsafe {
            LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnInterfaceTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LapContextTestCurrentContextInLazyAccessorOnInterfaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut interface_context = Context::make(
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
        let caller_context = Context::make(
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
        *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p() = 0;
        let function_template = FunctionTemplate::make(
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
        let property_key = String::new_from_utf8_literal_with_type::<9, 9>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"property\0"),
            NewStringType::Normal,
        );
        let get_or_set = FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), LapContextTestCurrentContextInLazyAccessorOnInterfaceTestTestBodyClosure::to_fn(&LapContextTestCurrentContextInLazyAccessorOnInterfaceTestTestBodyClosure { _empty: 0 }), Local::<Data>::from_local_external(External::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut interface_context as *mut rt::c_void, CONTEXT_TAG)), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        Template::set_accessor_property(
            Local::<FunctionTemplate>::arrow(&raw const function_template) as *mut Template,
            Local::<Name>::from_local(property_key),
            get_or_set,
            get_or_set,
            NONE,
        );
        let interface = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const function_template),
            interface_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"call_count".as_ptr(),
                &0,
                LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Function>::arrow(&raw const interface) as *mut Object,
            caller_context,
            Local::<Value>::from_local(property_key),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"call_count".as_ptr(),
                &1,
                LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Function>::arrow(&raw const interface) as *mut Object,
            caller_context,
            Local::<Value>::from_local(property_key),
            Local::<Value>::from_local_primitive(null(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"call_count".as_ptr(),
                &2,
                LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test with a compiled version.
        let interface_key = String::new_from_utf8_literal_with_type::<10, 10>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"Interface\0"),
            NewStringType::Normal,
        );
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const caller_context))),
            caller_context,
            Local::<Value>::from_local(interface_key),
            Local::<Value>::from_local_function(interface),
        ));
        rt::object!(scope = ContextScope::construct(caller_context));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(
                &MaybeLocal::<Script>::to_local_checked(
                    &mut Script::compile(
                        caller_context,
                        String::new_from_utf8_literal_with_type::<143, 143>(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_SCRIPT.p(),
                            NewStringType::Normal,
                        ),
                        std::ptr::null_mut::<ScriptOrigin>(),
                    ),
                ),
            ),
            caller_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"call_count".as_ptr(),
                &8,
                LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lap_context_test_current_context_in_lazy_accessor_on_interface_test_test_info() {
    *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLapContextTestCurrentContextInLazyAccessorOnInterfaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LapContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CurrentContextInLazyAccessorOnInterface".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 169),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 169),
            UniquePtrLapContextTestCurrentContextInLazyAccessorOnInterfaceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LapContextTestCurrentContextInLazyAccessorOnInterfaceTest>,
                >(TestFactoryImplVtable::<
                    LapContextTestCurrentContextInLazyAccessorOnInterfaceTest,
                >::new_lap_context_test_current_context_in_lazy_accessor_on_interface_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// The number of calls of the accessor callback.
pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnInterfaceTestTestBodyClosure {
    pub _empty: u8,
}

impl LapContextTestCurrentContextInLazyAccessorOnInterfaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p() =
            (*LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p())
                .wrapping_add(1);
        let interface_context = *(External::value(
            Local::<External>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_external()),
            CONTEXT_TAG,
        ) as *mut Local<Context>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Context>, Local<Context>>(
                &raw mut gtest_ar,
                c"interface_context".as_ptr(),
                c"info.GetIsolate()->GetCurrentContext()".as_ptr(),
                &raw const interface_context,
                &Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_SCRIPT: rt::Const<[i8; 143]> = rt::Const::new(rt::chars(b"function f() { Interface.property; Interface.property = 0; } %PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

impl LapContextTestCurrentContextInLazyAccessorOnInterfaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnInterfaceTestVtable {
    pub destroy: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub delete: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub set_up: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub tear_down: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub test_body: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub setup:
        unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LapContextTestCurrentContextInLazyAccessorOnInterfaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LapContextTestCurrentContextInLazyAccessorOnInterfaceTestVtable {
        destroy: LapContextTestCurrentContextInLazyAccessorOnInterfaceTest::destroy,
        delete: |p0| unsafe {
            LapContextTestCurrentContextInLazyAccessorOnInterfaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LapContextTestCurrentContextInLazyAccessorOnInterfaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl TryGetWithNoSideEffectsTest {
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
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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

    /// Calls try_get_with_no_side_effects(), which must neither run script nor throw.
    #[inline]
    pub unsafe fn try_get_name(
        this: *mut Self,
        object: Local<Object>,
        key: Local<Name>,
        context: Local<Context>,
    ) -> MaybeLocal<Value> {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        rt::object!(no_script = DisallowJavascriptExecutionScope::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), OnFailure::THROW_ON_FAILURE));
        let result = Object::try_get_with_no_side_effects(Local::<Object>::arrow(&raw const object), context, key);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: false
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
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        result
    }

    #[inline]
    pub unsafe fn try_get(this: *mut Self, object: Local<Object>, key: *const i8) -> MaybeLocal<Value> {
        Self::try_get_name(
            this,
            object,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                key,
            )),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        )
    }

    /// Expects try_get_with_no_side_effects() to return the value of the JavaScript
    /// expression `expected`.
    #[inline]
    pub unsafe fn expect_value(this: *mut Self, object: Local<Object>, key: *const i8, expected: *const i8) {
        let mut value = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaybeLocal::<Value>::to_local(
                        &Self::try_get(this, object, key),
                        &raw mut value
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_const(t.live(), key) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(object, key).ToLocal(&value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::strict_equals(
                            Local::<Value>::arrow(&raw const value),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                expected
                            )
                        )),
                        expected_result: true
                    }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_const(t.live(), key) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value->StrictEquals(RunJS(expected))".as_ptr(),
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

    #[inline]
    pub unsafe fn expect_empty(this: *mut Self, object: Local<Object>, key: *const i8) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Self::try_get(this, object, key).is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_const(t.live(), key) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        248,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(object, key).IsEmpty()".as_ptr(),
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

    #[inline]
    pub unsafe fn run_js_object(this: *mut Self, source: *const i8) -> Local<Object> {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        )
        .as_()
    }

    #[inline]
    pub unsafe fn run_js_int32(this: *mut Self, source: *const i8) -> i32 {
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source,
            )),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(rt::VTable<TryGetWithNoSideEffectsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryGetWithNoSideEffectsTestVtable {
            destroy: TryGetWithNoSideEffectsTest::destroy,
            delete: |p0| unsafe {
                TryGetWithNoSideEffectsTest::destroy(p0);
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
pub struct TryGetWithNoSideEffectsTestDataPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestDataPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"\n      var proto = {inherited: 'inherited', shadowed: 'proto'};\n      var object = Object.create(proto);\n      object.own = 'own';\n      object.shadowed = 'own';\n      object.undefined_value = undefined;\n      object[0] = 'element';\n      object[Symbol.for('symbol')] = 'symbol';\n      Object.defineProperty(object, 'non_configurable', {value: 'nc'});\n      object;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"own".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"inherited".as_ptr(),
            c"'inherited'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"shadowed".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"undefined_value".as_ptr(),
            c"undefined".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"0".as_ptr(),
            c"'element'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"non_configurable".as_ptr(),
            c"'nc'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"toString".as_ptr(),
            c"Object.prototype.toString".as_ptr(),
        );
        let mut value = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaybeLocal::<Value>::to_local(
                        &TryGetWithNoSideEffectsTest::try_get_name(
                            this as *mut TryGetWithNoSideEffectsTest,
                            object,
                            Local::<Name>::from_local_symbol(Symbol::for_(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::new_string(
                                    this as *mut WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                    c"symbol".as_ptr()
                                )
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            )
                        ),
                        &raw mut value
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        282,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"TryGet(object, Symbol::For(isolate(), NewString(\"symbol\")), context()) .ToLocal(&value)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::strict_equals(
                        Local::<Value>::arrow(&raw const value),
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"symbol".as_ptr()
                        ))
                    )),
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
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        283,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value->StrictEquals(NewString(\"symbol\"))".as_ptr(),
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
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Object.freeze({frozen: 'frozen'})".as_ptr(),
            ),
            c"frozen".as_ptr(),
            c"'frozen'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"[1, 2]".as_ptr()),
            c"1".as_ptr(),
            c"2".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"new Uint8Array([1, 2])".as_ptr(),
            ),
            c"1".as_ptr(),
            c"2".as_ptr(),
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_data_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestDataPropertiesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DataProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                260,
            ),
            UniquePtrTryGetWithNoSideEffectsTestDataPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestDataPropertiesTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestDataPropertiesTest>::new_try_get_with_no_side_effects_test_data_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestDataPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestDataPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestDataPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestDataPropertiesTestVtable {
        destroy: TryGetWithNoSideEffectsTestDataPropertiesTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestDataPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestDataPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestGlobalObjectTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var global_var = 'var'; globalThis.global_property = 'property';".as_ptr(),
        );
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"global_var".as_ptr(),
            c"'var'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"global_property".as_ptr(),
            c"'property'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"Object".as_ptr(),
            c"Object".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"missing".as_ptr(),
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_global_object_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestGlobalObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrTryGetWithNoSideEffectsTestGlobalObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestGlobalObjectTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestGlobalObjectTest>::new_try_get_with_no_side_effects_test_global_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestGlobalObjectTestVtable {
        destroy: TryGetWithNoSideEffectsTestGlobalObjectTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestGlobalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestGlobalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestMissingPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestMissingPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"({})".as_ptr()),
            c"missing".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"[]".as_ptr()),
            c"0".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Object.create(null)".as_ptr(),
            ),
            c"toString".as_ptr(),
        );
        // Out-of-bounds typed array elements are not looked up on the prototype
        // chain.
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Uint8Array.prototype[2] = 'proto';new Uint8Array(2)".as_ptr(),
            ),
            c"2".as_ptr(),
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_missing_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestMissingPropertiesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"MissingProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                300,
            ),
            UniquePtrTryGetWithNoSideEffectsTestMissingPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestMissingPropertiesTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestMissingPropertiesTest>::new_try_get_with_no_side_effects_test_missing_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestMissingPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestMissingPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestMissingPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestMissingPropertiesTestVtable {
        destroy: TryGetWithNoSideEffectsTestMissingPropertiesTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestMissingPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestMissingPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"\n      var calls = 0;\n      function getter() { calls++; return 'getter'; }\n      function setter(value) { calls++; }\n      var proto = Object.defineProperty({}, 'inherited', {get: getter});\n      var object = Object.create(proto);\n      Object.defineProperty(object, 'own', {get: getter, configurable: true});\n      Object.defineProperty(object, 'non_configurable', {get: getter});\n      Object.defineProperty(object, 'setter_only', {set: setter});\n      object;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"own".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"inherited".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"non_configurable".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"setter_only".as_ptr(),
        );
        // Data properties shadowing accessors can be read.
        let shadowing = TryGetWithNoSideEffectsTest::run_js_object(
            this as *mut TryGetWithNoSideEffectsTest,
            c"Object.defineProperty(Object.create(object), 'own', {value: 'data'})".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            shadowing,
            c"own".as_ptr(),
            c"'data'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            shadowing,
            c"inherited".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"RunJSInt32(\"calls\")".as_ptr(),
                &0,
                &TryGetWithNoSideEffectsTest::run_js_int32(this as *mut TryGetWithNoSideEffectsTest, c"calls".as_ptr()),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_accessors_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestAccessorsAreNotCalledTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AccessorsAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrTryGetWithNoSideEffectsTestAccessorsAreNotCalledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest>::new_try_get_with_no_side_effects_test_accessors_are_not_called_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessorsAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestAccessorsAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestAccessorsAreNotCalledTestVtable {
        destroy: TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Getters are never called, not even native functions declared side-effect
/// free, as script can install any function as a getter on any object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest {
    pub unsafe fn test_body(this: *mut Self) {
        *TEST_BODY_CALLS.p() = 0;
        let getter = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestTestBodyClosure::to_fn(
                &TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestTestBodyClosure { _empty: 0 },
            ),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasNoSideEffect,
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
                c"getter".as_ptr(),
            )),
            getter,
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"object".as_ptr(),
            Local::<Value>::from_local_object(object),
        );
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"getter".as_ptr());
        let array = TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"\n      var array = [1, 2, 3];\n      Object.defineProperty(array, 'getter',\n                            Object.getOwnPropertyDescriptor(object, 'getter'));\n      Object.defineProperty(array, 'pop', {get: Array.prototype.pop});\n      array;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, array, c"getter".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, array, c"pop".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"calls".as_ptr(), &0, TEST_BODY_CALLS.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            array,
            c"length".as_ptr(),
            c"3".as_ptr(),
        );
        // Unlike try_get_with_no_side_effects(), Get() calls the getter.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::get(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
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
                                c"getter".as_ptr()
                            ))
                        )
                        .is_empty()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        369,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->Get(context(), NewString(\"getter\")).IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"calls".as_ptr(), &1, TEST_BODY_CALLS.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_native_getters_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NativeGettersAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    338,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                338,
            ),
            UniquePtrTryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest>::new_try_get_with_no_side_effects_test_native_getters_are_not_called_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_CALLS: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *TEST_BODY_CALLS.p() = (*TEST_BODY_CALLS.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), 42);
    }
}

impl TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Getters are never called, not even native functions declared side-effect
        // free, as script can install any function as a getter on any object.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestVtable {
        destroy: TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Properties like these are implemented as side-effect free native data
/// properties, which behave like data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = TryGetWithNoSideEffectsTest::run_js_object(
            this as *mut TryGetWithNoSideEffectsTest,
            c"function f(a, b) {}; f".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            function,
            c"prototype".as_ptr(),
            c"f.prototype".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            function,
            c"name".as_ptr(),
            c"'f'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            function,
            c"length".as_ptr(),
            c"2".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"[1, 2, 3]".as_ptr()),
            c"length".as_ptr(),
            c"3".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"new String('abc')".as_ptr(),
            ),
            c"length".as_ptr(),
            c"3".as_ptr(),
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_builtin_native_data_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BuiltinNativeDataProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    375,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                375,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                375,
            ),
            UniquePtrTryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest>,
                >(TestFactoryImplVtable::<
                    TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest,
                >::new_try_get_with_no_side_effects_test_builtin_native_data_properties_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Properties like these are implemented as side-effect free native data
        // properties, which behave like data properties.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTestVtable {
        destroy: TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p() = 0;
        let getter = TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestTestBodyClosure::to_fn(
            &TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestTestBodyClosure { _empty: 0 },
        );
        let object = Object::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut Object::set_native_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"native".as_ptr()
                            )),
                            getter,
                            None,
                            Local::<Data>::new(),
                            NONE,
                            SideEffectType::HasSideEffect,
                            SideEffectType::HasSideEffect
                        )
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->SetNativeDataProperty(context(), NewString(\"native\"), getter) .FromJust()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut Object::set_lazy_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"lazy".as_ptr()
                            )),
                            getter,
                            Local::<Data>::new(),
                            NONE,
                            SideEffectType::HasSideEffect,
                            SideEffectType::HasSideEffect
                        )
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        397,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->SetLazyDataProperty(context(), NewString(\"lazy\"), getter) .FromJust()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut Object::set_native_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"side_effect_free_native".as_ptr()
                            )),
                            getter,
                            None,
                            Local::<Data>::from_local_value(Local::<Value>::new()),
                            NONE,
                            SideEffectType::HasNoSideEffect,
                            SideEffectType::HasSideEffect
                        )
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        403,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"object ->SetNativeDataProperty(context(), NewString(\"side_effect_free_native\"), getter, nullptr, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut Object::set_lazy_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"side_effect_free_lazy".as_ptr()
                            )),
                            getter,
                            Local::<Data>::from_local_value(Local::<Value>::new()),
                            NONE,
                            SideEffectType::HasNoSideEffect,
                            SideEffectType::HasSideEffect
                        )
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"object ->SetLazyDataProperty( context(), NewString(\"side_effect_free_lazy\"), getter, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"object".as_ptr(),
            Local::<Value>::from_local_object(object),
        );
        // Getters that may have side effects are not called.
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"native".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"lazy".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"side_effect_free_native".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"calls".as_ptr(),
                &1,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        417,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Object.create(object)".as_ptr(),
            ),
            c"side_effect_free_native".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"calls".as_ptr(),
                &2,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        420,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"side_effect_free_lazy".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"calls".as_ptr(),
                &3,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        422,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The lazy data property has been replaced by a data property.
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"side_effect_free_lazy".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"calls".as_ptr(),
                &3,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        425,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_embedder_native_data_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"EmbedderNativeDataProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    384,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                384,
            ),
            UniquePtrTryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest>::new_try_get_with_no_side_effects_test_embedder_native_data_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p())
                .wrapping_add(1);
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
    }
}

impl TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestVtable {
        destroy: TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let getter = TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestTestBodyClosure::to_fn(
            &TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestTestBodyClosure { _empty: 0 },
        );
        let object = Object::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut Object::set_native_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"throws".as_ptr()
                            )),
                            getter,
                            None,
                            Local::<Data>::from_local_value(Local::<Value>::new()),
                            NONE,
                            SideEffectType::HasNoSideEffect,
                            SideEffectType::HasSideEffect
                        )
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"object ->SetNativeDataProperty(context(), NewString(\"throws\"), getter, nullptr, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // The exception doesn't escape, which try_get() checks.
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"throws".as_ptr());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_throwing_native_data_property_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ThrowingNativeDataProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                428,
            ),
            UniquePtrTryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest>,
                >(TestFactoryImplVtable::<
                    TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest,
                >::new_try_get_with_no_side_effects_test_throwing_native_data_property_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Isolate::throw_error::<6, 6>(PropertyCallbackInfo::<Value>::get_isolate(info), rt::literal(b"error\0"));
    }
}

impl TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestVtable {
        destroy: TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Embedders may install interface objects (e.g. `Node` in Blink) as lazy data
/// properties on the global object. Their `prototype` holds the methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p() = 0;
        let getter = TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestTestBodyClosure::to_fn(
            &TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestTestBodyClosure { _empty: 0 },
        );
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut Object::set_lazy_data_property(
                            Local::<Object>::arrow(&raw const global),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"Interface".as_ptr()
                            )),
                            getter,
                            Local::<Data>::from_local_value(Local::<Value>::new()),
                            DONT_ENUM,
                            SideEffectType::HasNoSideEffect,
                            SideEffectType::HasSideEffect
                        )
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        466,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"global ->SetLazyDataProperty(context(), NewString(\"Interface\"), getter, Local<Value>(), DontEnum, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut interface = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaybeLocal::<Value>::to_local(
                        &TryGetWithNoSideEffectsTest::try_get(
                            this as *mut TryGetWithNoSideEffectsTest,
                            global,
                            c"Interface".as_ptr()
                        ),
                        &raw mut interface
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(global, \"Interface\").ToLocal(&interface)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_function(Local::<Value>::arrow(
                        &raw const interface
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        470,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"interface->IsFunction()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut prototype = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaybeLocal::<Value>::to_local(
                        &TryGetWithNoSideEffectsTest::try_get(
                            this as *mut TryGetWithNoSideEffectsTest,
                            interface.as_(),
                            c"prototype".as_ptr()
                        ),
                        &raw mut prototype
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(interface.As<Object>(), \"prototype\").ToLocal(&prototype)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Value>::arrow(
                        &raw const prototype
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        473,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"prototype->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut method = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaybeLocal::<Value>::to_local(
                        &TryGetWithNoSideEffectsTest::try_get(
                            this as *mut TryGetWithNoSideEffectsTest,
                            prototype.as_(),
                            c"method".as_ptr()
                        ),
                        &raw mut method
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(prototype.As<Object>(), \"method\").ToLocal(&method)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::strict_equals(
                            Local::<Value>::arrow(&raw const method),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::run_js(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"Interface.prototype.method".as_ptr()
                            )
                        )),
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
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"method->StrictEquals(RunJS(\"Interface.prototype.method\"))".as_ptr(),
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
                c"1".as_ptr(),
                c"calls".as_ptr(),
                &1,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_interface_object_on_global_object_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InterfaceObjectOnGlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                445,
            ),
            UniquePtrTryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest>::new_try_get_with_no_side_effects_test_interface_object_on_global_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p())
                .wrapping_add(1);
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        let interface_template = FunctionTemplate::make(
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
        FunctionTemplate::read_only_prototype(Local::<FunctionTemplate>::arrow(&raw const interface_template));
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const interface_template,
            ))) as *mut Template,
            isolate,
            c"method".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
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
            )),
            NONE,
        );
        ReturnValue::<Value>::set_local::<Function>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const interface_template),
                Isolate::get_current_context(isolate),
            )),
        );
    }
}

impl TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Embedders may install interface objects (e.g. `Node` in Blink) as lazy data
        // properties on the global object. Their `prototype` holds the methods.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestVtable {
        destroy: TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            &NamedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure::to_fn(
                    &TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure { _empty: 0 },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            &IndexedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2::to_fn(
                    &TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2 { _empty: 0 },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"own".as_ptr(),
            Local::<Data>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"own".as_ptr(),
            )),
            NONE,
        );
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"object".as_ptr(),
            Local::<Value>::from_local_object(object),
        );
        let derived = TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"\n      var derived = Object.create(object);\n      Object.defineProperty(derived, 'own', {value: 'derived'});\n      derived;\n  ".as_ptr());
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p() = 0;
        // Interceptors are consulted before the object's own properties.
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"own".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"missing".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"0".as_ptr());
        // Properties found before reaching the interceptor can be read.
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            derived,
            c"own".as_ptr(),
            c"'derived'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            derived,
            c"missing".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        513,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_interceptors_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InterceptorsAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                480,
            ),
            UniquePtrTryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest>::new_try_get_with_no_side_effects_test_interceptors_are_not_called_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, info)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
        Intercepted::Yes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, info)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p()).wrapping_add(1);
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
        Intercepted::Yes
    }
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestVtable {
        destroy: TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            &NamedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure::to_fn(
                    &TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure { _empty: 0 },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::from_local_value(Local::<Value>::new()),
                property_handler_flags::NON_MASKING,
            ),
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"own".as_ptr(),
            Local::<Data>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"own".as_ptr(),
            )),
            NONE,
        );
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p() = 0;
        // Non-masking interceptors are only consulted for properties that are not
        // found on the prototype chain.
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"own".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"toString".as_ptr(),
            c"Object.prototype.toString".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"missing".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_non_masking_interceptors_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NonMaskingInterceptorsAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrTryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest>::new_try_get_with_no_side_effects_test_non_masking_interceptors_are_not_called_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS: rt::Global<
    i32,
> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, info)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p())
                .wrapping_add(1);
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
        Intercepted::Yes
    }
}

impl TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestVtable {
        destroy: TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestProxiesAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestProxiesAreNotCalledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let proxy = TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"\n      var trap_lookups = 0;\n      var handler = new Proxy({}, {\n        get() {\n          trap_lookups++;\n          return undefined;\n        }\n      });\n      var proxy = new Proxy({data: 'data'}, handler);\n      var derived = Object.defineProperty(Object.create(proxy), 'own',\n                                          {value: 'own'});\n      proxy;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, proxy, c"data".as_ptr());
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, proxy, c"missing".as_ptr());
        // Properties found before reaching the proxy can be read.
        let derived =
            TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"derived".as_ptr());
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            derived,
            c"own".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, derived, c"data".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"RunJSInt32(\"trap_lookups\")".as_ptr(),
                &0,
                &TryGetWithNoSideEffectsTest::run_js_int32(
                    this as *mut TryGetWithNoSideEffectsTest,
                    c"trap_lookups".as_ptr(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        560,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Proxies are not looked through, even if they have no traps.
        TryGetWithNoSideEffectsTest::expect_empty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::run_js_object(
                this as *mut TryGetWithNoSideEffectsTest,
                c"new Proxy({data: 'data'}, {})".as_ptr(),
            ),
            c"data".as_ptr(),
        );
        // Unlike Get(), this doesn't throw for revoked proxies.
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, TryGetWithNoSideEffectsTest::run_js_object(this as *mut TryGetWithNoSideEffectsTest, c"\n      var {proxy: revoked, revoke} = Proxy.revocable({data: 'data'}, {});\n      revoke();\n      revoked;\n  ".as_ptr()), c"data".as_ptr());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_proxies_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestProxiesAreNotCalledTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ProxiesAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                540,
            ),
            UniquePtrTryGetWithNoSideEffectsTestProxiesAreNotCalledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestProxiesAreNotCalledTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestProxiesAreNotCalledTest>::new_try_get_with_no_side_effects_test_proxies_are_not_called_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestProxiesAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestProxiesAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestProxiesAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestProxiesAreNotCalledTestVtable {
        destroy: TryGetWithNoSideEffectsTestProxiesAreNotCalledTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestProxiesAreNotCalledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestProxiesAreNotCalledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessChecksTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestAccessChecksTest {
    pub unsafe fn test_body(this: *mut Self) {
        Isolate::set_failed_access_check_callback_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure::to_fn(
                &TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure { _empty: 0 },
            ),
        );
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure_2::to_fn(
                &TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure_2 { _empty: 0 },
            ),
            Local::<Value>::new(),
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"data".as_ptr(),
            Local::<Data>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"data".as_ptr(),
            )),
            NONE,
        );
        *ALLOW_ACCESS.p() = true;
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        *FAILED_ACCESS_CHECKS.p() = 0;
        *ACCESS_CHECKS.p() = 0;
        TryGetWithNoSideEffectsTest::expect_value(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"data".as_ptr(),
            c"'data'".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(&raw mut gtest_ar, c"0".as_ptr(), c"access_checks".as_ptr(), &0, ACCESS_CHECKS.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *ACCESS_CHECKS.p() = 0;
        *ALLOW_ACCESS.p() = false;
        TryGetWithNoSideEffectsTest::expect_empty(this as *mut TryGetWithNoSideEffectsTest, object, c"data".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(&raw mut gtest_ar, c"0".as_ptr(), c"access_checks".as_ptr(), &0, ACCESS_CHECKS.p());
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        598,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"failed_access_checks".as_ptr(),
                &0,
                FAILED_ACCESS_CHECKS.p(),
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
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_access_checks_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestAccessChecksTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AccessChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    573,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                573,
            ),
            UniquePtrTryGetWithNoSideEffectsTestAccessChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestAccessChecksTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestAccessChecksTest>::new_try_get_with_no_side_effects_test_access_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static ALLOW_ACCESS: rt::Global<bool> = rt::Global::zeroed();

pub static ACCESS_CHECKS: rt::Global<i32> = rt::Global::zeroed();

pub static FAILED_ACCESS_CHECKS: rt::Global<i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Object>, p2: AccessType, p3: Local<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, p2, p3);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: u32, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), AccessType::access_type(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, u32, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Object>, p2: AccessType, p3: Local<Value>) {
        *FAILED_ACCESS_CHECKS.p() = (*FAILED_ACCESS_CHECKS.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestAccessChecksTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>, p2: Local<Object>, p3: Local<Value>) -> bool {
        Self::call(std::ptr::null::<Self>(), p1, p2, p3)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize) -> bool {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize) -> bool> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>, p2: Local<Object>, p3: Local<Value>) -> bool {
        *ACCESS_CHECKS.p() = (*ACCESS_CHECKS.p()).wrapping_add(1);
        *ALLOW_ACCESS.p()
    }
}

impl TryGetWithNoSideEffectsTestAccessChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessChecksTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestAccessChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestAccessChecksTestVtable {
        destroy: TryGetWithNoSideEffectsTestAccessChecksTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestAccessChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestAccessChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestCrossContextAccessTest {
    pub base: TryGetWithNoSideEffectsTest,
}

impl TryGetWithNoSideEffectsTestCrossContextAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var data = 'data';".as_ptr(),
        );
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        let key = Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"data".as_ptr(),
        ));
        let other_context = Context::make(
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        TryGetWithNoSideEffectsTest::try_get_name(
                            this as *mut TryGetWithNoSideEffectsTest,
                            global,
                            key,
                            other_context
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
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        607,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(global, key, other_context).IsEmpty()".as_ptr(),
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
        let token = Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"token".as_ptr(),
        ));
        Context::set_security_token(
            Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            token,
        );
        Context::set_security_token(Local::<Context>::arrow(&raw const other_context), token);
        let mut value = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaybeLocal::<Value>::to_local(
                        &TryGetWithNoSideEffectsTest::try_get_name(
                            this as *mut TryGetWithNoSideEffectsTest,
                            global,
                            key,
                            other_context
                        ),
                        &raw mut value
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        613,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(global, key, other_context).ToLocal(&value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::strict_equals(
                        Local::<Value>::arrow(&raw const value),
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"data".as_ptr()
                        ))
                    )),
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
                            __data: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value->StrictEquals(NewString(\"data\"))".as_ptr(),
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

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_cross_context_access_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTryGetWithNoSideEffectsTestCrossContextAccessTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TryGetWithNoSideEffectsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CrossContextAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            get_type_id_try_get_with_no_side_effects_test(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                602,
            ),
            UniquePtrTryGetWithNoSideEffectsTestCrossContextAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TryGetWithNoSideEffectsTestCrossContextAccessTest>>(TestFactoryImplVtable::<TryGetWithNoSideEffectsTestCrossContextAccessTest>::new_try_get_with_no_side_effects_test_cross_context_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTestCrossContextAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TryGetWithNoSideEffectsTest::construct(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryGetWithNoSideEffectsTest::destroy(this as *mut TryGetWithNoSideEffectsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestCrossContextAccessTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestCrossContextAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTestCrossContextAccessTestVtable {
        destroy: TryGetWithNoSideEffectsTestCrossContextAccessTest::destroy,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTestCrossContextAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TryGetWithNoSideEffectsTestCrossContextAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
