// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-object-unittest.cc

use crate::include::v8_callbacks::AccessType;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{Isolate, Isolate_DisallowJavascriptExecutionScope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DontEnum, None_, Object, PropertyDescriptor, side_effect_type};
use crate::include::v8_primitive::{Name, Null, Primitive, String_, Symbol, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Signature, Template, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_00c9_800c9, __Cr_unique_ptr_30c3_d30c3, __Cr_unique_ptr_b75f_db75f, __Cr_unique_ptr_e316_8e316,
    make_unique_T_712, unique_ptr_10a4, unique_ptr_16b1, unique_ptr_17a2, unique_ptr_2529, unique_ptr_2862,
    unique_ptr_4417, unique_ptr_592b, unique_ptr_763d, unique_ptr_82a9, unique_ptr_82ad, unique_ptr_87ee,
    unique_ptr_a2a3, unique_ptr_b3b8, unique_ptr_ea5a,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, GetTypeId_TryGetWithNoSideEffectsTest, internal_GetTypeId_TestWithIsolate_417_8eb79,
};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn accessor_name_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    accessor_name_getter_callback(rt::same_bytes(p0), p1)
}

pub unsafe fn accessor_name_getter_callback(p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test),
    pub delete: unsafe fn(*mut ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test),
    pub Setup: unsafe fn(
        *mut ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_vtable {
        destroy: ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        let property_name = String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        );
        rt::local!(prop_desc, PropertyDescriptor);
        PropertyDescriptor::ctor(prop_desc);
        let _prop_desc = rt::guard(prop_desc);
        PropertyDescriptor::set_configurable(prop_desc, false);
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::DefineProperty(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Name>::new_T_373::<String_>(property_name),
            prop_desc,
        ));
        let result = Object::SetNativeDataProperty(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Name>::new_T_373::<String_>(property_name),
            Some(accessor_name_getter_callback_plain),
            None,
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.v8_IsJust_const_90e4f()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_const_fc48b(
                    &raw const result,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.FromJust()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
    }
}

pub static ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_test_info_() {
    *ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_10a4);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetAccessorWhenUnconfigurablePropAlreadyDefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_10a4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test>,
                >(TestFactoryImpl::<
                    ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test,
                >::internal_new_b4b2a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_SetAccessorWhenUnconfigurablePropAlreadyDefined_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V_EXTERNAL_POINTER_TAG_COUNT.
pub const kContextTag: u16 = 25;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test),
    pub delete: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test),
    pub SetUp: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test),
    pub TearDown: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test),
    pub TestBody: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test),
    pub Setup: unsafe fn(
        *mut LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_VTABLE: rt::Const<(
    rt::VTable<LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_vtable {
        destroy: LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test::dtor,
        delete: |p0| unsafe {
            LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The receiver object is created in |receiver_context|, but its prototype
        // object is created in |prototype_context|, and the property is accessed
        // from |caller_context|.
        let receiver_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut prototype_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let caller_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        *LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p() = 0;
        let function_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let signature = Signature::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            function_template,
        );
        let property_key = String_::NewFromUtf8Literal_i8_array_ref::<9, 9>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"property".as_ptr() as *const [i8; 9],
            new_string_type::kNormal,
        );
        let get_or_set = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_Lambda::to_fn(
                &LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new_T_373::<External>(External::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut prototype_context as *mut rt::c_void,
                kContextTag,
            )),
            signature,
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const function_template),
            )) as *mut Template,
            Local::<Name>::new_T_373::<String_>(property_key),
            get_or_set,
            get_or_set,
            None_,
        );
        // |object| is created in |receiver_context|, and |prototype| is created
        // in |prototype_context|.  And then, object.__proto__ = prototype.
        let interface_for_receiver = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const function_template),
            receiver_context,
        ));
        let interface_for_prototype = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const function_template),
            prototype_context,
        ));
        let prototype_key = String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"prototype".as_ptr() as *const [i8; 10],
            new_string_type::kNormal,
        );
        let prototype = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Function>::op_arrow(&raw const interface_for_prototype) as *mut Object,
            caller_context,
            Local::<Value>::new_T_373::<String_>(prototype_key),
        ))
        .v8_As_const_432_fa655::<Object>();
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&raw const interface_for_receiver),
            receiver_context,
        ));
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::SetPrototype(
            Local::<Object>::op_arrow(&raw const object),
            caller_context,
            Local::<Value>::new_T_373::<Object>(prototype),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                &raw mut gtest_ar,
                c"receiver_context".as_ptr(),
                c"object->GetCreationContext(isolate()).ToLocalChecked()".as_ptr(),
                &raw const receiver_context,
                &MaybeLocal::<Context>::ToLocalChecked(&mut Object::GetCreationContext_Isolate_ptr(
                    Local::<Object>::op_arrow(&raw const object),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                &raw mut gtest_ar,
                c"prototype_context".as_ptr(),
                c"prototype->GetCreationContext(isolate()).ToLocalChecked()".as_ptr(),
                &raw const prototype_context,
                &MaybeLocal::<Context>::ToLocalChecked(&mut Object::GetCreationContext_Isolate_ptr(
                    Local::<Object>::op_arrow(&raw const prototype),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"call_count".as_ptr(),
                &0,
                LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const object),
            caller_context,
            Local::<Value>::new_T_373::<String_>(property_key),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"call_count".as_ptr(),
                &1,
                LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const object),
            caller_context,
            Local::<Value>::new_T_373::<String_>(property_key),
            Local::<Value>::new_T_373::<Primitive>(Null(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"call_count".as_ptr(),
                &2,
                LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Test with a compiled version.
        let object_key = String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"object".as_ptr() as *const [i8; 7],
            new_string_type::kNormal,
        );
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const caller_context))),
            caller_context,
            Local::<Value>::new_T_373::<String_>(object_key),
            Local::<Value>::new_T_373::<Object>(object),
        ));
        rt::local!(scope, Context_Scope);
        Context_Scope::ctor(scope, caller_context);
        let _scope = rt::guard(scope);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                caller_context,
                String_::NewFromUtf8Literal_i8_array_ref::<138, 138>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_script.p(),
                    new_string_type::kNormal,
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            caller_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"call_count".as_ptr(),
                &8,
                LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_test_info_() {
    *LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_763d);
        string::ctor_0(t_1.p(), c"LapContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CurrentContextInLazyAccessorOnPrototype".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 46);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 46), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 46), unique_ptr_763d::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test>>(TestFactoryImpl::<LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test>::internal_new_85207());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

/// The number of calls of the accessor callback.
pub static LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p() =
            (*LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_call_count.p()).wrapping_add(1);
        let prototype_context = *(External::Value(
            Local::<External>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<External>(),
            ),
            kContextTag,
        ) as *mut Local<Context>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                &raw mut gtest_ar,
                c"prototype_context".as_ptr(),
                c"info.GetIsolate()->GetCurrentContext()".as_ptr(),
                &raw const prototype_context,
                &Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static LapContextTest_CurrentContextInLazyAccessorOnPrototype_Test_TestBody_script: rt::Const<[i8; 138]> = rt::Const::new(rt::chars(b"function f() { object.property; object.property = 0; } %PrepareFunctionForOptimization(f); f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_vtable {
    pub destroy: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test),
    pub delete: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test),
    pub SetUp: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test),
    pub TearDown: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test),
    pub TestBody: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test),
    pub Setup: unsafe fn(
        *mut LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_VTABLE: rt::Const<(
    rt::VTable<LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_vtable {
        destroy: LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test::dtor,
        delete: |p0| unsafe {
            LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut receiver_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let caller_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        *LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p() = 0;
        let function_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let signature = Signature::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            function_template,
        );
        let property_key = String_::NewFromUtf8Literal_i8_array_ref::<9, 9>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"property".as_ptr() as *const [i8; 9],
            new_string_type::kNormal,
        );
        let get_or_set = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_Lambda::to_fn(
                &LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new_T_373::<External>(External::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut receiver_context as *mut rt::c_void,
                kContextTag,
            )),
            signature,
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
                &raw const function_template,
            ))) as *mut Template,
            Local::<Name>::new_T_373::<String_>(property_key),
            get_or_set,
            get_or_set,
            None_,
        );
        let interface = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const function_template),
            receiver_context,
        ));
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&raw const interface),
            receiver_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"call_count".as_ptr(),
                &0,
                LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const object),
            caller_context,
            Local::<Value>::new_T_373::<String_>(property_key),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"call_count".as_ptr(),
                &1,
                LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const object),
            caller_context,
            Local::<Value>::new_T_373::<String_>(property_key),
            Local::<Value>::new_T_373::<Primitive>(Null(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"call_count".as_ptr(),
                &2,
                LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Test with a compiled version.
        let object_key = String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"object".as_ptr() as *const [i8; 7],
            new_string_type::kNormal,
        );
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const caller_context))),
            caller_context,
            Local::<Value>::new_T_373::<String_>(object_key),
            Local::<Value>::new_T_373::<Object>(object),
        ));
        rt::local!(scope, Context_Scope);
        Context_Scope::ctor(scope, caller_context);
        let _scope = rt::guard(scope);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                caller_context,
                String_::NewFromUtf8Literal_i8_array_ref::<137, 137>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_script.p(),
                    new_string_type::kNormal,
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            caller_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"call_count".as_ptr(),
                &8,
                LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_test_info_() {
    *LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e316_8e316);
        string::ctor_0(t_1.p(), c"LapContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CurrentContextInLazyAccessorOnPlatformObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 117);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 117), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 117), __Cr_unique_ptr_e316_8e316::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test>>(TestFactoryImpl::<LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test>::internal_new_89cf8());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

/// The number of calls of the accessor callback.
pub static LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p() =
            (*LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_call_count.p()).wrapping_add(1);
        let receiver_context = *(External::Value(
            Local::<External>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<External>(),
            ),
            kContextTag,
        ) as *mut Local<Context>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                &raw mut gtest_ar,
                c"receiver_context".as_ptr(),
                c"info.GetIsolate()->GetCurrentContext()".as_ptr(),
                &raw const receiver_context,
                &Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static LapContextTest_CurrentContextInLazyAccessorOnPlatformObject_Test_TestBody_script: rt::Const<[i8; 137]> = rt::Const::new(rt::chars(b"function f() { object.property; object.property = 0; } %PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnInterface_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_vtable {
    pub destroy: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnInterface_Test),
    pub delete: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnInterface_Test),
    pub SetUp: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnInterface_Test),
    pub TearDown: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnInterface_Test),
    pub TestBody: unsafe fn(*mut LapContextTest_CurrentContextInLazyAccessorOnInterface_Test),
    pub Setup: unsafe fn(
        *mut LapContextTest_CurrentContextInLazyAccessorOnInterface_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_VTABLE: rt::Const<(
    rt::VTable<LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_vtable {
        destroy: LapContextTest_CurrentContextInLazyAccessorOnInterface_Test::dtor,
        delete: |p0| unsafe {
            LapContextTest_CurrentContextInLazyAccessorOnInterface_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LapContextTest_CurrentContextInLazyAccessorOnInterface_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LapContextTest_CurrentContextInLazyAccessorOnInterface_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut interface_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let caller_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        *LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p() = 0;
        let function_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let property_key = String_::NewFromUtf8Literal_i8_array_ref::<9, 9>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"property".as_ptr() as *const [i8; 9],
            new_string_type::kNormal,
        );
        let get_or_set = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_Lambda::to_fn(
                &LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new_T_373::<External>(External::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut interface_context as *mut rt::c_void,
                kContextTag,
            )),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::SetAccessorProperty(
            Local::<FunctionTemplate>::op_arrow(&raw const function_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(property_key),
            get_or_set,
            get_or_set,
            None_,
        );
        let interface = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const function_template),
            interface_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"call_count".as_ptr(),
                &0,
                LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Function>::op_arrow(&raw const interface) as *mut Object,
            caller_context,
            Local::<Value>::new_T_373::<String_>(property_key),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"call_count".as_ptr(),
                &1,
                LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Function>::op_arrow(&raw const interface) as *mut Object,
            caller_context,
            Local::<Value>::new_T_373::<String_>(property_key),
            Local::<Value>::new_T_373::<Primitive>(Null(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"call_count".as_ptr(),
                &2,
                LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Test with a compiled version.
        let interface_key = String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"Interface".as_ptr() as *const [i8; 10],
            new_string_type::kNormal,
        );
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const caller_context))),
            caller_context,
            Local::<Value>::new_T_373::<String_>(interface_key),
            Local::<Value>::new_T_373::<Function>(interface),
        ));
        rt::local!(scope, Context_Scope);
        Context_Scope::ctor(scope, caller_context);
        let _scope = rt::guard(scope);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                caller_context,
                String_::NewFromUtf8Literal_i8_array_ref::<143, 143>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_script.p(),
                    new_string_type::kNormal,
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            caller_context,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"call_count".as_ptr(),
                &8,
                LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_test_info_() {
    *LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2a3);
        string::ctor_0(t_1.p(), c"LapContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CurrentContextInLazyAccessorOnInterface".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 169);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 169), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(), 169), unique_ptr_a2a3::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<LapContextTest_CurrentContextInLazyAccessorOnInterface_Test>>(TestFactoryImpl::<LapContextTest_CurrentContextInLazyAccessorOnInterface_Test>::internal_new_8c453());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LapContextTest_CurrentContextInLazyAccessorOnInterface_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

/// The number of calls of the accessor callback.
pub static LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p() =
            (*LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_call_count.p()).wrapping_add(1);
        let interface_context = *(External::Value(
            Local::<External>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<External>(),
            ),
            kContextTag,
        ) as *mut Local<Context>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                &raw mut gtest_ar,
                c"interface_context".as_ptr(),
                c"info.GetIsolate()->GetCurrentContext()".as_ptr(),
                &raw const interface_context,
                &Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static LapContextTest_CurrentContextInLazyAccessorOnInterface_Test_TestBody_script: rt::Const<[i8; 143]> = rt::Const::new(rt::chars(b"function f() { Interface.property; Interface.property = 0; } %PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub Setup: unsafe fn(*mut TryGetWithNoSideEffectsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_VTABLE: rt::Const<(rt::VTable<TryGetWithNoSideEffectsTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryGetWithNoSideEffectsTest_vtable {
            destroy: TryGetWithNoSideEffectsTest::dtor,
            delete: |p0| unsafe {
                TryGetWithNoSideEffectsTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TryGetWithNoSideEffectsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const TryGetWithNoSideEffectsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    /// Calls TryGetWithNoSideEffects(), which must neither run script nor throw.
    #[inline]
    pub unsafe fn TryGet_Local_Name(
        this: *mut Self,
        object: Local<Object>,
        key: Local<Name>,
        context: Local<Context>,
    ) -> MaybeLocal<Value> {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        rt::local!(no_script, Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            no_script,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
        );
        let _no_script = rt::guard(no_script);
        let result = Object::TryGetWithNoSideEffects(Local::<Object>::op_arrow(&raw const object), context, key);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        result
    }

    #[inline]
    pub unsafe fn TryGet(this: *mut Self, object: Local<Object>, key: *const i8) -> MaybeLocal<Value> {
        Self::TryGet_Local_Name(
            this,
            object,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                key,
            )),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        )
    }

    /// Expects TryGetWithNoSideEffects() to return the value of the JavaScript
    /// expression `expected`.
    #[inline]
    pub unsafe fn ExpectValue(this: *mut Self, object: Local<Object>, key: *const i8, expected: *const i8) {
        let mut value = Local::<Value>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Self::TryGet(this, object, key),
                    &raw mut value,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_const_i8(t_1.live(), key) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(object, key).ToLocal(&value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const value),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        expected,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = Message::op_shl_const_i8(t_5.live(), key) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value->StrictEquals(RunJS(expected))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ExpectEmpty(this: *mut Self, object: Local<Object>, key: *const i8) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Self::TryGet(this, object, key).IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_const_i8(t_1.live(), key) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        248,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(object, key).IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunJSObject(this: *mut Self, source: *const i8) -> Local<Object> {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        )
        .v8_As_const_432_fa655::<Object>()
    }

    #[inline]
    pub unsafe fn RunJSInt32(this: *mut Self, source: *const i8) -> i32 {
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                source,
            )),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_DataProperties_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_DataProperties_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_DataProperties_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_DataProperties_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_DataProperties_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_DataProperties_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_DataProperties_Test),
    pub Setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTest_DataProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_DataProperties_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_DataProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_DataProperties_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_DataProperties_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_DataProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_DataProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_DataProperties_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let object = TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"\n      var proto = {inherited: 'inherited', shadowed: 'proto'};\n      var object = Object.create(proto);\n      object.own = 'own';\n      object.shadowed = 'own';\n      object.undefined_value = undefined;\n      object[0] = 'element';\n      object[Symbol.for('symbol')] = 'symbol';\n      Object.defineProperty(object, 'non_configurable', {value: 'nc'});\n      object;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"own".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"inherited".as_ptr(),
            c"'inherited'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"shadowed".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"undefined_value".as_ptr(),
            c"undefined".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"0".as_ptr(),
            c"'element'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"non_configurable".as_ptr(),
            c"'nc'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"toString".as_ptr(),
            c"Object.prototype.toString".as_ptr(),
        );
        let mut value = Local::<Value>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &TryGetWithNoSideEffectsTest::TryGet_Local_Name(
                        this as *mut TryGetWithNoSideEffectsTest,
                        object,
                        Local::<Name>::new_T_373::<Symbol>(Symbol::For(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"symbol".as_ptr(),
                            ),
                        )),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                    ),
                    &raw mut value,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        282,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"TryGet(object, Symbol::For(isolate(), NewString(\"symbol\")), context()) .ToLocal(&value)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const value),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"symbol".as_ptr(),
                        ),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        283,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value->StrictEquals(NewString(\"symbol\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Object.freeze({frozen: 'frozen'})".as_ptr(),
            ),
            c"frozen".as_ptr(),
            c"'frozen'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"[1, 2]".as_ptr()),
            c"1".as_ptr(),
            c"2".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"new Uint8Array([1, 2])".as_ptr(),
            ),
            c"1".as_ptr(),
            c"2".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_DataProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_DataProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_DataProperties_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_DataProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b75f_db75f);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DataProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                260,
            ),
            __Cr_unique_ptr_b75f_db75f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_DataProperties_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_DataProperties_Test>::internal_new_57606(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_DataProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_GlobalObject_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_GlobalObject_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_GlobalObject_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_GlobalObject_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_GlobalObject_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_GlobalObject_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_GlobalObject_Test),
    pub Setup: unsafe fn(*mut TryGetWithNoSideEffectsTest_GlobalObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_GlobalObject_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_GlobalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_GlobalObject_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_GlobalObject_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_GlobalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_GlobalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_GlobalObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var global_var = 'var'; globalThis.global_property = 'property';".as_ptr(),
        );
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"global_var".as_ptr(),
            c"'var'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"global_property".as_ptr(),
            c"'property'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            global,
            c"Object".as_ptr(),
            c"Object".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, global, c"missing".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_GlobalObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_GlobalObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_GlobalObject_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_GlobalObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_16b1);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_16b1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_GlobalObject_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_GlobalObject_Test>::internal_new_df9de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_GlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_MissingProperties_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_MissingProperties_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_MissingProperties_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_MissingProperties_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_MissingProperties_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_MissingProperties_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_MissingProperties_Test),
    pub Setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTest_MissingProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_MissingProperties_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_MissingProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_MissingProperties_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_MissingProperties_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_MissingProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_MissingProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_MissingProperties_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"({})".as_ptr()),
            c"missing".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"[]".as_ptr()),
            c"0".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Object.create(null)".as_ptr(),
            ),
            c"toString".as_ptr(),
        );
        // Out-of-bounds typed array elements are not looked up on the prototype
        // chain.
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Uint8Array.prototype[2] = 'proto';new Uint8Array(2)".as_ptr(),
            ),
            c"2".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_MissingProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_MissingProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_MissingProperties_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_MissingProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_30c3_d30c3);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MissingProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                300,
            ),
            __Cr_unique_ptr_30c3_d30c3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_MissingProperties_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_MissingProperties_Test>::internal_new_fbf52(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_MissingProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let object = TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"\n      var calls = 0;\n      function getter() { calls++; return 'getter'; }\n      function setter(value) { calls++; }\n      var proto = Object.defineProperty({}, 'inherited', {get: getter});\n      var object = Object.create(proto);\n      Object.defineProperty(object, 'own', {get: getter, configurable: true});\n      Object.defineProperty(object, 'non_configurable', {get: getter});\n      Object.defineProperty(object, 'setter_only', {set: setter});\n      object;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"own".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"inherited".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"non_configurable".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"setter_only".as_ptr(),
        );
        // Data properties shadowing accessors can be read.
        let shadowing = TryGetWithNoSideEffectsTest::RunJSObject(
            this as *mut TryGetWithNoSideEffectsTest,
            c"Object.defineProperty(Object.create(object), 'own', {value: 'data'})".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            shadowing,
            c"own".as_ptr(),
            c"'data'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            shadowing,
            c"inherited".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"RunJSInt32(\"calls\")".as_ptr(),
                &0,
                &TryGetWithNoSideEffectsTest::RunJSInt32(this as *mut TryGetWithNoSideEffectsTest, c"calls".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_592b);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessorsAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                311,
            ),
            unique_ptr_592b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test>::internal_new_4871c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_AccessorsAreNotCalled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

/// Getters are never called, not even native functions declared side-effect
/// free, as script can install any function as a getter on any object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        *TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_calls.p() = 0;
        let getter = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_Lambda::to_fn(
                &TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"getter".as_ptr(),
            )),
            getter,
            Local::<FunctionTemplate>::new(),
            None_,
        );
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::SetGlobalProperty::<
            WithDefaultPlatformMixin<Test>,
        >(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            c"object".as_ptr(),
            Local::<Value>::new_T_373::<Object>(object),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"getter".as_ptr());
        let array = TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"\n      var array = [1, 2, 3];\n      Object.defineProperty(array, 'getter',\n                            Object.getOwnPropertyDescriptor(object, 'getter'));\n      Object.defineProperty(array, 'pop', {get: Array.prototype.pop});\n      array;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, array, c"getter".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, array, c"pop".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_calls.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            array,
            c"length".as_ptr(),
            c"3".as_ptr(),
        );
        // Unlike TryGetWithNoSideEffects(), Get() calls the getter.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::Get_Local_Context_Local_Value(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"getter".as_ptr(),
                            ),
                        ),
                    )
                    .IsEmpty(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        369,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->Get(context(), NewString(\"getter\")).IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"calls".as_ptr(),
                &1,
                TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_calls.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_VTABLE.0.0.slots as *const rt::Table;
        // Getters are never called, not even native functions declared side-effect
        // free, as script can install any function as a getter on any object.
    }
}

pub static TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4417);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeGettersAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                338,
            ),
            unique_ptr_4417::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test,
                >::internal_new_1cae7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

pub static TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_calls: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        *TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_calls.p() =
            (*TryGetWithNoSideEffectsTest_NativeGettersAreNotCalled_Test_TestBody_calls.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
    }
}

/// Properties like these are implemented as side-effect free native data
/// properties, which behave like data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let function = TryGetWithNoSideEffectsTest::RunJSObject(
            this as *mut TryGetWithNoSideEffectsTest,
            c"function f(a, b) {}; f".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            function,
            c"prototype".as_ptr(),
            c"f.prototype".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            function,
            c"name".as_ptr(),
            c"'f'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            function,
            c"length".as_ptr(),
            c"2".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"[1, 2, 3]".as_ptr()),
            c"length".as_ptr(),
            c"3".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"new String('abc')".as_ptr(),
            ),
            c"length".as_ptr(),
            c"3".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Properties like these are implemented as side-effect free native data
        // properties, which behave like data properties.
    }
}

pub static TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea5a);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuiltinNativeDataProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                375,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                375,
            ),
            unique_ptr_ea5a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test,
                >::internal_new_bc0bb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_BuiltinNativeDataProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        *TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p() = 0;
        let getter = TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_Lambda::to_fn(
            &TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_Lambda { _empty: 0 },
        );
        let object = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(
                    &mut Object::SetNativeDataProperty(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"native".as_ptr(),
                            ),
                        ),
                        getter,
                        None,
                        Local::<Data>::new(),
                        None_,
                        side_effect_type::kHasSideEffect,
                        side_effect_type::kHasSideEffect,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->SetNativeDataProperty(context(), NewString(\"native\"), getter) .FromJust()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(
                    &mut Object::SetLazyDataProperty(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"lazy".as_ptr(),
                            ),
                        ),
                        getter,
                        Local::<Data>::new(),
                        None_,
                        side_effect_type::kHasSideEffect,
                        side_effect_type::kHasSideEffect,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        397,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->SetLazyDataProperty(context(), NewString(\"lazy\"), getter) .FromJust()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(
                    &mut Object::SetNativeDataProperty(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"side_effect_free_native".as_ptr(),
                            ),
                        ),
                        getter,
                        None,
                        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                        None_,
                        side_effect_type::kHasNoSideEffect,
                        side_effect_type::kHasSideEffect,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"object ->SetNativeDataProperty(context(), NewString(\"side_effect_free_native\"), getter, nullptr, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(
                    &mut Object::SetLazyDataProperty(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"side_effect_free_lazy".as_ptr(),
                            ),
                        ),
                        getter,
                        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                        None_,
                        side_effect_type::kHasNoSideEffect,
                        side_effect_type::kHasSideEffect,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_16.p(), &raw const gtest_are_.assertion_result, c"object ->SetLazyDataProperty( context(), NewString(\"side_effect_free_lazy\"), getter, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::SetGlobalProperty::<
            WithDefaultPlatformMixin<Test>,
        >(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            c"object".as_ptr(),
            Local::<Value>::new_T_373::<Object>(object),
        );
        // Getters that may have side effects are not called.
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"native".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"lazy".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"side_effect_free_native".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"calls".as_ptr(),
                &1,
                TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        417,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"Object.create(object)".as_ptr(),
            ),
            c"side_effect_free_native".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"calls".as_ptr(),
                &2,
                TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        420,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"side_effect_free_lazy".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"calls".as_ptr(),
                &3,
                TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        422,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        // The lazy data property has been replaced by a data property.
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"side_effect_free_lazy".as_ptr(),
            c"42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"calls".as_ptr(),
                &3,
                TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        425,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17a2);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmbedderNativeDataProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                384,
            ),
            unique_ptr_17a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test,
                >::internal_new_e27e2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

pub static TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_Lambda {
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
        *TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p() =
            (*TryGetWithNoSideEffectsTest_EmbedderNativeDataProperties_Test_TestBody_calls.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let getter = TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_TestBody_Lambda::to_fn(
            &TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_TestBody_Lambda { _empty: 0 },
        );
        let object = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(
                    &mut Object::SetNativeDataProperty(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"throws".as_ptr(),
                            ),
                        ),
                        getter,
                        None,
                        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                        None_,
                        side_effect_type::kHasNoSideEffect,
                        side_effect_type::kHasSideEffect,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"object ->SetNativeDataProperty(context(), NewString(\"throws\"), getter, nullptr, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // The exception doesn't escape, which TryGet() checks.
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"throws".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_87ee);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThrowingNativeDataProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                428,
            ),
            unique_ptr_87ee::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test,
                >::internal_new_e757b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_ThrowingNativeDataProperty_Test_TestBody_Lambda {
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
        Isolate::ThrowError_i8_array_ref::<6, 6>(
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"error".as_ptr() as *const [i8; 6],
        );
    }
}

/// Embedders may install interface objects (e.g. `Node` in Blink) as lazy data
/// properties on the global object. Their `prototype` holds the methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        *TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_calls.p() = 0;
        let getter = TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_Lambda::to_fn(
            &TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_Lambda { _empty: 0 },
        );
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(
                    &mut Object::SetLazyDataProperty(
                        Local::<Object>::op_arrow(&raw const global),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"Interface".as_ptr(),
                            ),
                        ),
                        getter,
                        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                        DontEnum,
                        side_effect_type::kHasNoSideEffect,
                        side_effect_type::kHasSideEffect,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        466,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"global ->SetLazyDataProperty(context(), NewString(\"Interface\"), getter, Local<Value>(), DontEnum, SideEffectType::kHasNoSideEffect) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut interface = Local::<Value>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &TryGetWithNoSideEffectsTest::TryGet(
                        this as *mut TryGetWithNoSideEffectsTest,
                        global,
                        c"Interface".as_ptr(),
                    ),
                    &raw mut interface,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(global, \"Interface\").ToLocal(&interface)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsFunction(Local::<Value>::op_arrow(
                    &raw const interface,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        470,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"interface->IsFunction()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        let mut prototype = Local::<Value>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &TryGetWithNoSideEffectsTest::TryGet(
                        this as *mut TryGetWithNoSideEffectsTest,
                        interface.v8_As_const_432_fa655::<Object>(),
                        c"prototype".as_ptr(),
                    ),
                    &raw mut prototype,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(interface.As<Object>(), \"prototype\").ToLocal(&prototype)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Value>::op_arrow(
                    &raw const prototype,
                ))),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        473,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"prototype->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        let mut method = Local::<Value>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &TryGetWithNoSideEffectsTest::TryGet(
                        this as *mut TryGetWithNoSideEffectsTest,
                        prototype.v8_As_const_432_fa655::<Object>(),
                        c"method".as_ptr(),
                    ),
                    &raw mut method,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(prototype.As<Object>(), \"method\").ToLocal(&method)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const method),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Interface.prototype.method".as_ptr(),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"method->StrictEquals(RunJS(\"Interface.prototype.method\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"calls".as_ptr(),
                &1,
                TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_calls.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Embedders may install interface objects (e.g. `Node` in Blink) as lazy data
        // properties on the global object. Their `prototype` holds the methods.
    }
}

pub static TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82a9);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterfaceObjectOnGlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                445,
            ),
            unique_ptr_82a9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test,
                >::internal_new_d8e55());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

pub static TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_calls: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_Lambda {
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
        *TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_calls.p() =
            (*TryGetWithNoSideEffectsTest_InterfaceObjectOnGlobalObject_Test_TestBody_calls.p()).wrapping_add(1);
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let interface_template = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::ReadOnlyPrototype(Local::<FunctionTemplate>::op_arrow(&raw const interface_template));
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const interface_template),
            )) as *mut Template,
            isolate,
            c"method".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                None,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        ReturnValue::<Value>::Set_T::<Function>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const interface_template),
                Isolate::GetCurrentContext(isolate),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            &NamedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_484::to_fn(
                    &TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_484 { _empty: 0 },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            &IndexedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_490::to_fn(
                    &TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_490 { _empty: 0 },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"own".as_ptr(),
            Local::<Data>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"own".as_ptr(),
            )),
            None_,
        );
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::SetGlobalProperty::<
            WithDefaultPlatformMixin<Test>,
        >(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            c"object".as_ptr(),
            Local::<Value>::new_T_373::<Object>(object),
        );
        let derived = TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"\n      var derived = Object.create(object);\n      Object.defineProperty(derived, 'own', {value: 'derived'});\n      derived;\n  ".as_ptr());
        *TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls.p() = 0;
        // Interceptors are consulted before the object's own properties.
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"own".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"missing".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"0".as_ptr());
        // Properties found before reaching the interceptor can be read.
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            derived,
            c"own".as_ptr(),
            c"'derived'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            derived,
            c"missing".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        513,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_00c9_800c9);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InterceptorsAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                480,
            ),
            __Cr_unique_ptr_00c9_800c9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test,
                >::internal_new_a43a7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

pub static TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_484 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_484 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, info)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        *TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls.p() =
            (*TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
        intercepted::kYes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_490 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_Lambda_490 {
    #[inline]
    pub unsafe fn __invoke(p1: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, info)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        *TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls.p() =
            (*TryGetWithNoSideEffectsTest_InterceptorsAreNotCalled_Test_TestBody_calls.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
        intercepted::kYes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test),
    pub Setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            &NamedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_Lambda::to_fn(
                    &TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_Lambda { _empty: 0 },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                property_handler_flags::kNonMasking,
            ),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"own".as_ptr(),
            Local::<Data>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"own".as_ptr(),
            )),
            None_,
        );
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        *TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_calls.p() = 0;
        // Non-masking interceptors are only consulted for properties that are not
        // found on the prototype chain.
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"own".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"toString".as_ptr(),
            c"Object.prototype.toString".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"missing".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"calls".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_calls.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2529);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonMaskingInterceptorsAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                516,
            ),
            unique_ptr_2529::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test>,
                >(TestFactoryImpl::<
                    TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test,
                >::internal_new_45713());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

pub static TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_calls: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, info)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        *TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_calls.p() =
            (*TryGetWithNoSideEffectsTest_NonMaskingInterceptorsAreNotCalled_Test_TestBody_calls.p()).wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            42,
        );
        intercepted::kYes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test),
    pub Setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let proxy = TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"\n      var trap_lookups = 0;\n      var handler = new Proxy({}, {\n        get() {\n          trap_lookups++;\n          return undefined;\n        }\n      });\n      var proxy = new Proxy({data: 'data'}, handler);\n      var derived = Object.defineProperty(Object.create(proxy), 'own',\n                                          {value: 'own'});\n      proxy;\n  ".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, proxy, c"data".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, proxy, c"missing".as_ptr());
        // Properties found before reaching the proxy can be read.
        let derived =
            TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"derived".as_ptr());
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            derived,
            c"own".as_ptr(),
            c"'own'".as_ptr(),
        );
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, derived, c"data".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"RunJSInt32(\"trap_lookups\")".as_ptr(),
                &0,
                &TryGetWithNoSideEffectsTest::RunJSInt32(
                    this as *mut TryGetWithNoSideEffectsTest,
                    c"trap_lookups".as_ptr(),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        560,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Proxies are not looked through, even if they have no traps.
        TryGetWithNoSideEffectsTest::ExpectEmpty(
            this as *mut TryGetWithNoSideEffectsTest,
            TryGetWithNoSideEffectsTest::RunJSObject(
                this as *mut TryGetWithNoSideEffectsTest,
                c"new Proxy({data: 'data'}, {})".as_ptr(),
            ),
            c"data".as_ptr(),
        );
        // Unlike Get(), this doesn't throw for revoked proxies.
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, TryGetWithNoSideEffectsTest::RunJSObject(this as *mut TryGetWithNoSideEffectsTest, c"\n      var {proxy: revoked, revoke} = Proxy.revocable({data: 'data'}, {});\n      revoke();\n      revoked;\n  ".as_ptr()), c"data".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82ad);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProxiesAreNotCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_82ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test>::internal_new_1ba44(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_ProxiesAreNotCalled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_AccessChecks_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_AccessChecks_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessChecks_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessChecks_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessChecks_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessChecks_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessChecks_Test),
    pub Setup: unsafe fn(*mut TryGetWithNoSideEffectsTest_AccessChecks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_AccessChecks_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_AccessChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_AccessChecks_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_AccessChecks_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_AccessChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_AccessChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_AccessChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        Isolate::SetFailedAccessCheckCallbackFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_578::to_fn(
                &TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_578 { _empty: 0 },
            ),
        );
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallback(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_581::to_fn(
                &TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_581 { _empty: 0 },
            ),
            Local::<Value>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"data".as_ptr(),
            Local::<Data>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"data".as_ptr(),
            )),
            None_,
        );
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_allow_access.p() = true;
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_failed_access_checks.p() = 0;
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks.p() = 0;
        TryGetWithNoSideEffectsTest::ExpectValue(
            this as *mut TryGetWithNoSideEffectsTest,
            object,
            c"data".as_ptr(),
            c"'data'".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"access_checks".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks.p() = 0;
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_allow_access.p() = false;
        TryGetWithNoSideEffectsTest::ExpectEmpty(this as *mut TryGetWithNoSideEffectsTest, object, c"data".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"access_checks".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        598,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"failed_access_checks".as_ptr(),
                &0,
                TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_failed_access_checks.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_AccessChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_AccessChecks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_AccessChecks_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_AccessChecks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b3b8);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                573,
            ),
            unique_ptr_b3b8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_AccessChecks_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_AccessChecks_Test>::internal_new_9a7e0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_AccessChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}

pub static TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_allow_access: rt::Global<bool> = rt::Global::zeroed();

pub static TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks: rt::Global<i32> = rt::Global::zeroed();

pub static TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_failed_access_checks: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_578 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_578 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Object>, p2: AccessType, p3: Local<Value>) {
        Self::call(std::ptr::null::<Self>(), p1, p2, p3);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: AccessType, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, AccessType, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Object>, p2: AccessType, p3: Local<Value>) {
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_failed_access_checks.p() =
            (*TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_failed_access_checks.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_581 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_Lambda_581 {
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
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks.p() =
            (*TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_access_checks.p()).wrapping_add(1);
        *TryGetWithNoSideEffectsTest_AccessChecks_Test_TestBody_allow_access.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_CrossContextAccess_Test {
    pub base: TryGetWithNoSideEffectsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTest_CrossContextAccess_Test_vtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest_CrossContextAccess_Test),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest_CrossContextAccess_Test),
    pub SetUp: unsafe fn(*mut TryGetWithNoSideEffectsTest_CrossContextAccess_Test),
    pub TearDown: unsafe fn(*mut TryGetWithNoSideEffectsTest_CrossContextAccess_Test),
    pub TestBody: unsafe fn(*mut TryGetWithNoSideEffectsTest_CrossContextAccess_Test),
    pub Setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTest_CrossContextAccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryGetWithNoSideEffectsTest_CrossContextAccess_Test_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTest_CrossContextAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryGetWithNoSideEffectsTest_CrossContextAccess_Test_vtable {
        destroy: TryGetWithNoSideEffectsTest_CrossContextAccess_Test::dtor,
        delete: |p0| unsafe {
            TryGetWithNoSideEffectsTest_CrossContextAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryGetWithNoSideEffectsTest_CrossContextAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryGetWithNoSideEffectsTest_CrossContextAccess_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var data = 'data';".as_ptr(),
        );
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        let key =
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"data".as_ptr(),
            ));
        let other_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TryGetWithNoSideEffectsTest::TryGet_Local_Name(
                        this as *mut TryGetWithNoSideEffectsTest,
                        global,
                        key,
                        other_context,
                    )
                    .IsEmpty(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        607,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(global, key, other_context).IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let token = Local::<Value>::new_T_373::<String_>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"token".as_ptr(),
            ),
        );
        Context::SetSecurityToken(
            Local::<Context>::op_arrow(
                &WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            token,
        );
        Context::SetSecurityToken(Local::<Context>::op_arrow(&raw const other_context), token);
        let mut value = Local::<Value>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &TryGetWithNoSideEffectsTest::TryGet_Local_Name(
                        this as *mut TryGetWithNoSideEffectsTest,
                        global,
                        key,
                        other_context,
                    ),
                    &raw mut value,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        613,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"TryGet(global, key, other_context).ToLocal(&value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const value),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"data".as_ptr(),
                        ),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value->StrictEquals(NewString(\"data\"))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryGetWithNoSideEffectsTest::ctor(this as *mut TryGetWithNoSideEffectsTest);
        *(this as *mut *const rt::Table) =
            &raw const TryGetWithNoSideEffectsTest_CrossContextAccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryGetWithNoSideEffectsTest_CrossContextAccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TryGetWithNoSideEffectsTest_CrossContextAccess_Test_test_info_() {
    *TryGetWithNoSideEffectsTest_CrossContextAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2862);
        string::ctor_0(t_1.p(), c"TryGetWithNoSideEffectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CrossContextAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TryGetWithNoSideEffectsTest(),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver::<TryGetWithNoSideEffectsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-object-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_2862::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryGetWithNoSideEffectsTest_CrossContextAccess_Test>>(
                    TestFactoryImpl::<TryGetWithNoSideEffectsTest_CrossContextAccess_Test>::internal_new_1b9c3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TryGetWithNoSideEffectsTest_CrossContextAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryGetWithNoSideEffectsTest::dtor(this as *mut TryGetWithNoSideEffectsTest); }
}
