// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/accessor-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value, ReturnValue_Value,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Name, Local_Object,
    Local_ObjectTemplate, Local_Signature, Local_String_, Local_Value, MaybeLocal_Context, MaybeLocal_Function,
    MaybeLocal_Object, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DontDelete, None_, Object, Private, side_effect_type};
use crate::include::v8_primitive::{Integer, String_, String__Utf8Value, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_interface::{
    DebugDelegate, DebugDelegate_ActionAfterInstrumentation, EvaluateGlobal, ExceptionType, evaluate_global_mode,
};
use crate::src::debug::interface_types::Location;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_34bb_712_634bb, __Cr_make_unique_6ee1_712_96ee1, __Cr_make_unique_7251_712_d4faa9a978ed7251,
    __Cr_make_unique_c7be_712_fc7be, __Cr_make_unique_e7bb_712_ce7bb, __Cr_unique_ptr_3ade_c3ade,
    __Cr_unique_ptr_3bd4_23bd4, __Cr_unique_ptr_e65c_3e65c, make_unique_1ff1, make_unique_2ddc, make_unique_3c86,
    make_unique_4680, make_unique_604d, make_unique_74ae, make_unique_7904, make_unique_8c0f, make_unique_aea2,
    make_unique_af8e, make_unique_c92f, make_unique_de06, make_unique_dfb9, make_unique_f182, make_unique_fe5f,
    unique_ptr_032e, unique_ptr_2f12, unique_ptr_37cc, unique_ptr_4103, unique_ptr_546d, unique_ptr_5756,
    unique_ptr_57c6, unique_ptr_586e, unique_ptr_6682, unique_ptr_7c8d, unique_ptr_8276, unique_ptr_88b8,
    unique_ptr_aa12, unique_ptr_c5af, unique_ptr_e659, unique_ptr_e811, unique_ptr_ffa6,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32,
    MakePredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr,
    MakePredicateFormatterFromMatcher_IsUndefinedMatcher, PredicateFormatterFromMatcher_IsInt32MatcherP_i32,
    PredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr, PredicateFormatterFromMatcher_IsUndefinedMatcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestShadowRealmWithContext, GetTypeId_TestWithContext, SuiteApiResolver_TestShadowRealmWithContext,
    SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{
    TestShadowRealmWithContext, TestWithContext, WithIsolateScopeMixin_fde5, v8_TestWithIsolate,
};
use crate::testing::gmock_support::{IsInt32_i32, IsString_const_i8_ptr, IsUndefined};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// The goal is to avoid the callback.
pub unsafe fn UnreachableCallback(info: *const FunctionCallbackInfo_Value) { rt::fatal!(V8_Fatal, c"unreachable code") }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessor_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessor_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_CachedAccessor_Test),
    pub delete: unsafe fn(*mut AccessorTest_CachedAccessor_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_CachedAccessor_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_CachedAccessor_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_CachedAccessor_Test),
    pub Setup: unsafe fn(*mut AccessorTest_CachedAccessor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_CachedAccessor_Test_VTABLE: rt::Const<(rt::VTable<AccessorTest_CachedAccessor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessorTest_CachedAccessor_Test_vtable {
            destroy: AccessorTest_CachedAccessor_Test::dtor,
            delete: |p0| unsafe {
                AccessorTest_CachedAccessor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AccessorTest_CachedAccessor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AccessorTest_CachedAccessor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_CachedAccessor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        let priv_ = Private::ForApi(
            isolate,
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const foo) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::NewWithCache(
                isolate,
                Some(UnreachableCallback),
                priv_,
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                side_effect_type::kHasSideEffect,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        // Create 'obj', instance of 'foo'.
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const foo),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                Isolate::GetCurrentContext(isolate),
                priv_,
                Local_Value::new_Primitive(Undefined(isolate))
            )),
            V8_Fatal,
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsUndefinedMatcher::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsUndefinedMatcher(IsUndefined()),
                c"RunJS(\"obj.draft\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"obj.draft".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                Isolate::GetCurrentContext(isolate),
                priv_,
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"Shhh, I'm private!".as_ptr()
                ))
            )),
            V8_Fatal,
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, NewString(\"Shhh, I'm private!\")) .FromJust()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr(IsString_const_i8_ptr(
                    c"Shhh, I'm private!".as_ptr(),
                )),
                c"RunJS(\"obj.draft\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"obj.draft".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr::call_Local_Value(&raw mut gtest_ar, &MakePredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr(IsString_const_i8_ptr(c"Shhh, I'm private!".as_ptr())), c"RunJS(\"var result = '';\" \"for (var i = 0; i < 10; ++i) { \" \"  result = obj.draft; \" \"} \" \"result; \")".as_ptr(), &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var result = '';for (var i = 0; i < 10; ++i) {   result = obj.draft; } result; ".as_ptr()));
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AccessorTest_CachedAccessor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_CachedAccessor_Test_test_info_() {
    *AccessorTest_CachedAccessor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57c6);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachedAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_57c6::release({
                *t_4.p() = make_unique_8c0f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_CachedAccessor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorTurboFan_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorTurboFan_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_CachedAccessorTurboFan_Test),
    pub delete: unsafe fn(*mut AccessorTest_CachedAccessorTurboFan_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_CachedAccessorTurboFan_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_CachedAccessorTurboFan_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_CachedAccessorTurboFan_Test),
    pub Setup: unsafe fn(*mut AccessorTest_CachedAccessorTurboFan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_CachedAccessorTurboFan_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_CachedAccessorTurboFan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_CachedAccessorTurboFan_Test_vtable {
        destroy: AccessorTest_CachedAccessorTurboFan_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_CachedAccessorTurboFan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_CachedAccessorTurboFan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_CachedAccessorTurboFan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_CachedAccessorTurboFan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        let priv_ = Private::ForApi(
            isolate,
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const foo) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::NewWithCache(
                isolate,
                Some(UnreachableCallback),
                priv_,
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                side_effect_type::kHasSideEffect,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        // Create 'obj', instance of 'foo'.
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const foo),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                Isolate::GetCurrentContext(isolate),
                priv_,
                Local_Value::new_Primitive(Undefined(isolate))
            )),
            V8_Fatal,
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsUndefinedMatcher::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsUndefinedMatcher(IsUndefined()),
                c"RunJS(\"obj.draft\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"obj.draft".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local_Value::new_Integer(Integer::New(isolate, 123))
            )),
            V8_Fatal,
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 123)) .FromJust()"
        );
        // Test ICs.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = obj.draft;  }  return x;};%PrepareFunctionForOptimization(f);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                c"RunJS(\"f()\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"f()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local_Value::new_Integer(Integer::New(isolate, 456))
            )),
            V8_Fatal,
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test TurboFan.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%OptimizeFunctionOnNextCall(f);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(456)),
                c"RunJS(\"f()\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"f()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local_Value::new_Integer(Integer::New(isolate, 456))
            )),
            V8_Fatal,
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test non-global ICs.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function g() {  var x = obj;  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;};%PrepareFunctionForOptimization(g);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(456)),
                c"RunJS(\"g()\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"g()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                TestWithContext::context(this as *const TestWithContext),
                priv_,
                Local_Value::new_Integer(Integer::New(isolate, 789))
            )),
            V8_Fatal,
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 789)) .FromJust()"
        );
        // Test non-global access in TurboFan.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%OptimizeFunctionOnNextCall(g);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(789)),
                c"RunJS(\"g()\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"g()".as_ptr()),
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
                        c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static AccessorTest_CachedAccessorTurboFan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_CachedAccessorTurboFan_Test_test_info_() {
    *AccessorTest_CachedAccessorTurboFan_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e811);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachedAccessorTurboFan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_e811::release({
                *t_4.p() = make_unique_7904();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_CachedAccessorTurboFan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorOnGlobalObject_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorOnGlobalObject_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObject_Test),
    pub delete: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObject_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObject_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObject_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObject_Test),
    pub Setup:
        unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_CachedAccessorOnGlobalObject_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_CachedAccessorOnGlobalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_CachedAccessorOnGlobalObject_Test_vtable {
        destroy: AccessorTest_CachedAccessorOnGlobalObject_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_CachedAccessorOnGlobalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_CachedAccessorOnGlobalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_CachedAccessorOnGlobalObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_CachedAccessorOnGlobalObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let templ = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const templ));
        let priv_ = Private::ForApi(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::NewWithCache(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                Some(UnreachableCallback),
                priv_,
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                side_effect_type::kHasSideEffect,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        let ctx = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(object_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let obj = Context::Global(Local_Context::op_arrow(&raw const ctx));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                Isolate::GetCurrentContext(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)),
                priv_,
                Local_Value::new_Primitive(Undefined(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)))
            )),
            V8_Fatal,
            c"obj->SetPrivate(isolate()->GetCurrentContext(), priv, v8::Undefined(isolate())) .FromJust()"
        );
        {
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, ctx);
            let _context_scope = rt::guard(&raw mut context_scope);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsUndefinedMatcher::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsUndefinedMatcher(IsUndefined()),
                    c"RunJS(\"draft\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"draft".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            188,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            rt::check!(
                Maybe_bool::FromJust(&mut Object::SetPrivate(
                    Local_Object::op_arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local_Value::new_Integer(Integer::New(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        123
                    ))
                )),
                V8_Fatal,
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 123)) .FromJust()"
            );
            // Test ICs.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = draft;  }  return x;}%PrepareFunctionForOptimization(f);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(\"f()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"f()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            rt::check!(
                Maybe_bool::FromJust(&mut Object::SetPrivate(
                    Local_Object::op_arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local_Value::new_Integer(Integer::New(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        456
                    ))
                )),
                V8_Fatal,
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
            );
            // Test TurboFan.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%OptimizeFunctionOnNextCall(f);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(456)),
                    c"RunJS(\"f()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"f()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            214,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            rt::check!(
                Maybe_bool::FromJust(&mut Object::SetPrivate(
                    Local_Object::op_arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local_Value::new_Integer(Integer::New(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        456
                    ))
                )),
                V8_Fatal,
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
            );
            // Test non-global ICs.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var x = this;function g() {  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;}%PrepareFunctionForOptimization(g);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(456)),
                    c"RunJS(\"g()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"g()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            230,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            rt::check!(
                Maybe_bool::FromJust(&mut Object::SetPrivate(
                    Local_Object::op_arrow(&raw const obj),
                    TestWithContext::context(this as *const TestWithContext),
                    priv_,
                    Local_Value::new_Integer(Integer::New(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        789
                    ))
                )),
                V8_Fatal,
                c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 789)) .FromJust()"
            );
            // Test non-global access in TurboFan.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%OptimizeFunctionOnNextCall(g);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(789)),
                    c"RunJS(\"g()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"g()".as_ptr()),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            239,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
    }
}

pub static AccessorTest_CachedAccessorOnGlobalObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_CachedAccessorOnGlobalObject_Test_test_info_() {
    *AccessorTest_CachedAccessorOnGlobalObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c5af);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachedAccessorOnGlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                161,
            ),
            unique_ptr_c5af::release({
                *t_4.p() = make_unique_fe5f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_CachedAccessorOnGlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static cached_accessor_setter_call_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn CountingSetterCallback(info: *const FunctionCallbackInfo_Value) {
    *cached_accessor_setter_call_count.p() = (*cached_accessor_setter_call_count.p()).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorOnGlobalObjectStore_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorOnGlobalObjectStore_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectStore_Test),
    pub delete: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectStore_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectStore_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectStore_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectStore_Test),
    pub Setup:
        unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_CachedAccessorOnGlobalObjectStore_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_CachedAccessorOnGlobalObjectStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_CachedAccessorOnGlobalObjectStore_Test_vtable {
        destroy: AccessorTest_CachedAccessorOnGlobalObjectStore_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_CachedAccessorOnGlobalObjectStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_CachedAccessorOnGlobalObjectStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_CachedAccessorOnGlobalObjectStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_CachedAccessorOnGlobalObjectStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let templ = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const templ));
        let priv_ = Private::ForApi(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft".as_ptr())),
            FunctionTemplate::NewWithCache(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                Some(UnreachableCallback),
                priv_,
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                side_effect_type::kHasSideEffect,
            ),
            FunctionTemplate::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                Some(CountingSetterCallback),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            None_,
        );
        let ctx = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(object_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let obj = Context::Global(Local_Context::op_arrow(&raw const ctx));
        *cached_accessor_setter_call_count.p() = 0;
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                ctx,
                priv_,
                Local_Value::new_Integer(Integer::New(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    11
                ))
            )),
            V8_Fatal,
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 11)).FromJust()"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                ctx,
                priv_,
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"str".as_ptr()
                ))
            )),
            V8_Fatal,
            c"obj->SetPrivate(ctx, priv, NewString(\"str\")).FromJust()"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrivate(
                Local_Object::op_arrow(&raw const obj),
                ctx,
                priv_,
                Local_Value::new_Integer(Integer::New(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    123
                ))
            )),
            V8_Fatal,
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 123)).FromJust()"
        );
        {
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, ctx);
            let _context_scope = rt::guard(&raw mut context_scope);
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(this as *mut v8_TestWithIsolate, ctx, c"function f(v) { globalThis.draft = v; }%PrepareFunctionForOptimization(f);f(1); f(2);%OptimizeMaglevOnNextCall(f);f(3);%OptimizeFunctionOnNextCall(f);f(4);".as_ptr());
            let _cmp = CmpEQImpl_i32_i32(4, *cached_accessor_setter_call_count.p());
            rt::check!(_cmp, V8_Fatal, c"4 == cached_accessor_setter_call_count");
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"draft\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"draft".as_ptr(),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            292,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static AccessorTest_CachedAccessorOnGlobalObjectStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_CachedAccessorOnGlobalObjectStore_Test_test_info_() {
    *AccessorTest_CachedAccessorOnGlobalObjectStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5756);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachedAccessorOnGlobalObjectStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                250,
            ),
            unique_ptr_5756::release({
                *t_4.p() = make_unique_f182();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_CachedAccessorOnGlobalObjectStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test),
    pub delete: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_vtable {
        destroy: AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let templ = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const templ));
        let priv_ = Private::ForApi(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Foo#draft".as_ptr()),
        );
        let cached_getter = FunctionTemplate::NewWithCache(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(UnreachableCallback),
            priv_,
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            0,
            side_effect_type::kHasSideEffect,
        );
        Template::SetPrivate(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            priv_,
            Local_Data::new_Integer(Integer::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), 123)),
            DontDelete,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft".as_ptr())),
            cached_getter,
            Local_FunctionTemplate::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft2".as_ptr())),
            cached_getter,
            Local_FunctionTemplate::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"draft3".as_ptr())),
            cached_getter,
            Local_FunctionTemplate::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"keep".as_ptr())),
            cached_getter,
            Local_FunctionTemplate::new(),
            DontDelete,
        );
        let ctx = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(object_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, ctx);
            let _context_scope = rt::guard(&raw mut context_scope);
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(this as *mut v8_TestWithIsolate, ctx, c"function loadGlobal() { return draft; }function loadProp(o) { return o.draft; }function loadGlobal2() { return draft2; }function loadProp2(o) { return o.draft2; }function loadGlobal3() { return draft3; }function loadProp3(o) { return o.draft3; }function loadKeep() { return keep; }%PrepareFunctionForOptimization(loadGlobal);%PrepareFunctionForOptimization(loadProp);%PrepareFunctionForOptimization(loadGlobal2);%PrepareFunctionForOptimization(loadProp2);%PrepareFunctionForOptimization(loadGlobal3);%PrepareFunctionForOptimization(loadProp3);%PrepareFunctionForOptimization(loadKeep);for (let i = 0; i < 10; i++) {  loadGlobal(); loadProp(globalThis);  loadGlobal2(); loadProp2(globalThis);  loadGlobal3(); loadProp3(globalThis);  loadKeep();}%OptimizeFunctionOnNextCall(loadGlobal);%OptimizeFunctionOnNextCall(loadProp);%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);%OptimizeFunctionOnNextCall(loadKeep);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadGlobal()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal()".as_ptr(),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            352,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadProp(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            353,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadGlobal2()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal2()".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            354,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp2(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            355,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal3()".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            356,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp3(globalThis)".as_ptr(),
                    ),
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
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            357,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadKeep()".as_ptr(),
                    ),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            // Reconfiguring "draft" into a data property must invalidate cached loads
            // of "draft" while keeping "keep" intact.
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                ctx,
                c"Object.defineProperty(globalThis, 'draft', {  value: 42, configurable: true, writable: true});"
                    .as_ptr(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(42)),
                    c"RunJS(ctx, \"loadGlobal()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal()".as_ptr(),
                    ),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            367,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(42)),
                    c"RunJS(ctx, \"loadProp(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp(globalThis)".as_ptr(),
                    ),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadKeep()".as_ptr(),
                    ),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
            // Warm up loadGlobal2 and loadProp2 again after the first invalidation,
            // then delete "draft2".
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(this as *mut v8_TestWithIsolate, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal2(); loadProp2(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadGlobal2()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal2()".as_ptr(),
                    ),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            379,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp2(globalThis)".as_ptr(),
                    ),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            380,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                ctx,
                c"delete globalThis.draft2;".as_ptr(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsUndefinedMatcher::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsUndefinedMatcher(IsUndefined()),
                    c"RunJS(ctx, \"loadProp2(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp2(globalThis)".as_ptr(),
                    ),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            383,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr(IsString_const_i8_ptr(
                        c"undefined".as_ptr(),
                    )),
                    c"RunJS(ctx, \"typeof draft2\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"typeof draft2".as_ptr(),
                    ),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            384,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadKeep()".as_ptr(),
                    ),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            385,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
            // Warm up loadGlobal3 and loadProp3 again, then shadow "draft3" with a
            // top-level lexical declaration.
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(this as *mut v8_TestWithIsolate, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal3(); loadProp3(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);".as_ptr());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal3()".as_ptr(),
                    ),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            395,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp3(globalThis)".as_ptr(),
                    ),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            396,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
            v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                ctx,
                c"let draft3 = 99;".as_ptr(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(99)),
                    c"RunJS(ctx, \"loadGlobal3()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadGlobal3()".as_ptr(),
                    ),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            399,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadProp3(globalThis)\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadProp3(globalThis)".as_ptr(),
                    ),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            400,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(123)),
                    c"RunJS(ctx, \"loadKeep()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                        this as *mut v8_TestWithIsolate,
                        ctx,
                        c"loadKeep()".as_ptr(),
                    ),
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            401,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
        }
    }
}

pub static AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_test_info_() {
    *AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3ade_c3ade);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachedAccessorOnGlobalObjectReconfigureAndDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                296,
            ),
            __Cr_unique_ptr_3ade_c3ade::release({
                *t_4.p() = make_unique_af8e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_CachedAccessorOnGlobalObjectReconfigureAndDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

// Getter return value should be non-null to trigger lazy property paths.
pub unsafe fn Getter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
    ReturnValue_Value::Set_String_(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            PropertyCallbackInfo_Value::GetIsolate(info),
            c"return value".as_ptr(),
            new_string_type::kNormal,
            -1,
        )),
    );
}

pub unsafe fn Getter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) { Getter(rt::same_bytes(p0), p1) }

pub unsafe fn StringGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {}

pub unsafe fn StringGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    StringGetter(rt::same_bytes(p0), p1)
}

pub static set_accessor_call_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn Setter(name: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
    *set_accessor_call_count.p() = (*set_accessor_call_count.p()).wrapping_add(1);
}

pub unsafe fn Setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
    Setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn EmptyCallback(info: *const FunctionCallbackInfo_Value) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_RedeclareAccessor_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_RedeclareAccessor_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_RedeclareAccessor_Test),
    pub delete: unsafe fn(*mut AccessorTest_RedeclareAccessor_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_RedeclareAccessor_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_RedeclareAccessor_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_RedeclareAccessor_Test),
    pub Setup: unsafe fn(*mut AccessorTest_RedeclareAccessor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_RedeclareAccessor_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_RedeclareAccessor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_RedeclareAccessor_Test_vtable {
        destroy: AccessorTest_RedeclareAccessor_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_RedeclareAccessor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_RedeclareAccessor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_RedeclareAccessor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_RedeclareAccessor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let templ = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const templ));
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            None,
            Some(Setter_plain),
            Local_Data::new_Value(Local_Value::new()),
            DontDelete,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let ctx = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(object_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Declare function.
        let code = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"function foo() {};".as_ptr());
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        Script::Run(
            v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            ctx,
        )
        .IsEmpty();
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
}

pub static AccessorTest_RedeclareAccessor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_RedeclareAccessor_Test_test_info_() {
    *AccessorTest_RedeclareAccessor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa12);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RedeclareAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_aa12::release({
                *t_4.p() = __Cr_make_unique_c7be_712_fc7be();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_RedeclareAccessor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopDelegate {
    pub base: DebugDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopDelegate_vtable {
    pub destroy: unsafe fn(*mut NoopDelegate),
    pub delete: unsafe fn(*mut NoopDelegate),
    pub ScriptCompiled: unsafe fn(*mut NoopDelegate, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut NoopDelegate, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation: unsafe fn(*mut NoopDelegate, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut NoopDelegate, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed: unsafe fn(*mut NoopDelegate, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut NoopDelegate, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut NoopDelegate, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut NoopDelegate, usize, i32, bool, usize),
}

pub static NoopDelegate_VTABLE: rt::Const<(rt::VTable<NoopDelegate_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoopDelegate_vtable {
        destroy: NoopDelegate::dtor,
        delete: |p0| unsafe {
            NoopDelegate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ScriptCompiled: |p0, p1, p2| unsafe {
            DebugDelegate::ScriptCompiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        BreakProgramRequested: |p0, p1, p2, p3| unsafe {
            DebugDelegate::BreakProgramRequested(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        BreakOnInstrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::BreakOnInstrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::ExceptionThrown(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
            )
        },
        IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::IsFunctionBlackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        ShouldBeSkipped: |p0, p1, p2, p3| unsafe {
            DebugDelegate::ShouldBeSkipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
            DebugDelegate::ShouldEnterFunction(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::BreakpointConditionEvaluated(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

impl NoopDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DebugDelegate::new() };
        this.base.vptr = &raw const NoopDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugDelegate::dtor(this as *mut DebugDelegate); }
}

pub unsafe fn CheckSideEffectFreeAccesses(
    isolate: *mut Isolate,
    call_getter: Local_String_,
    call_setter: Local_String_,
) {
    let kIterationsCountForICProgression: i32 = 20;
    let context = Isolate::GetCurrentContext(isolate);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let mut delegate = NoopDelegate::new();
    Debug::SetDebugDelegate(
        crate::src::execution::isolate::Isolate::debug(i_isolate),
        &raw mut delegate as *mut DebugDelegate,
    );
    let mut func = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        call_getter,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    // Check getter. Run enough number of times to ensure IC creates data handler.
    for _ in 0..kIterationsCountForICProgression {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(isolate, call_getter, evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, true).IsEmpty(), V8_Fatal, c"EvaluateGlobal( isolate, call_getter, v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect, true) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(
            !Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const func), context).IsEmpty(),
            V8_Fatal,
            c"!func->Run(context).IsEmpty()"
        );
    }
    func = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        call_setter,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    // Check setter. Run enough number of times to ensure IC creates data handler.
    for _ in 0..kIterationsCountForICProgression {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch_2 = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(isolate, call_setter, evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, true).IsEmpty(), V8_Fatal, c"EvaluateGlobal( isolate, call_setter, v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect, true) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(
            !Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const func), context).IsEmpty(),
            V8_Fatal,
            c"!func->Run(context).IsEmpty()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorsWithSideEffects_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorsWithSideEffects_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_AccessorsWithSideEffects_Test),
    pub delete: unsafe fn(*mut AccessorTest_AccessorsWithSideEffects_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_AccessorsWithSideEffects_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_AccessorsWithSideEffects_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_AccessorsWithSideEffects_Test),
    pub Setup: unsafe fn(*mut AccessorTest_AccessorsWithSideEffects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_AccessorsWithSideEffects_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_AccessorsWithSideEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_AccessorsWithSideEffects_Test_vtable {
        destroy: AccessorTest_AccessorsWithSideEffects_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_AccessorsWithSideEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_AccessorsWithSideEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_AccessorsWithSideEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_AccessorsWithSideEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        let templ_with_sideffect = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(EmptyCallback),
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ_no_sideffect = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(EmptyCallback),
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        // Install non-native properties with side effects
        Object::SetAccessorProperty(
            Local_Object::op_arrow(&raw const obj),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"get".as_ptr())),
            MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ_with_sideffect),
                TestWithContext::context(this as *const TestWithContext),
            )),
            Local_Function::new(),
            None_,
        );
        Object::SetAccessorProperty(
            Local_Object::op_arrow(&raw const obj),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"set".as_ptr())),
            MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ_no_sideffect),
                TestWithContext::context(this as *const TestWithContext),
            )),
            MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ_with_sideffect),
                TestWithContext::context(this as *const TestWithContext),
            )),
            None_,
        );
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        CheckSideEffectFreeAccesses(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callGetter()".as_ptr()),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static AccessorTest_AccessorsWithSideEffects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_AccessorsWithSideEffects_Test_test_info_() {
    *AccessorTest_AccessorsWithSideEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e659);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessorsWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    496,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                496,
            ),
            unique_ptr_e659::release({
                *t_4.p() = make_unique_de06();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_AccessorsWithSideEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_TemplateAccessorsWithSideEffects_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_TemplateAccessorsWithSideEffects_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_TemplateAccessorsWithSideEffects_Test),
    pub delete: unsafe fn(*mut AccessorTest_TemplateAccessorsWithSideEffects_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_TemplateAccessorsWithSideEffects_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_TemplateAccessorsWithSideEffects_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_TemplateAccessorsWithSideEffects_Test),
    pub Setup:
        unsafe fn(*mut AccessorTest_TemplateAccessorsWithSideEffects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_TemplateAccessorsWithSideEffects_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_TemplateAccessorsWithSideEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_TemplateAccessorsWithSideEffects_Test_vtable {
        destroy: AccessorTest_TemplateAccessorsWithSideEffects_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_TemplateAccessorsWithSideEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_TemplateAccessorsWithSideEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_TemplateAccessorsWithSideEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_TemplateAccessorsWithSideEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ_with_sideffect = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(EmptyCallback),
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ_no_sideffect = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(EmptyCallback),
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"get".as_ptr())),
            templ_with_sideffect,
            Local_FunctionTemplate::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"set".as_ptr())),
            templ_no_sideffect,
            templ_with_sideffect,
            None_,
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        CheckSideEffectFreeAccesses(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callGetter()".as_ptr()),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static AccessorTest_TemplateAccessorsWithSideEffects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_TemplateAccessorsWithSideEffects_Test_test_info_() {
    *AccessorTest_TemplateAccessorsWithSideEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_37cc);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TemplateAccessorsWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                537,
            ),
            unique_ptr_37cc::release({
                *t_4.p() = make_unique_604d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_TemplateAccessorsWithSideEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_NativeTemplateAccessorWithSideEffects_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_NativeTemplateAccessorWithSideEffects_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_NativeTemplateAccessorWithSideEffects_Test),
    pub delete: unsafe fn(*mut AccessorTest_NativeTemplateAccessorWithSideEffects_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_NativeTemplateAccessorWithSideEffects_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_NativeTemplateAccessorWithSideEffects_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_NativeTemplateAccessorWithSideEffects_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_NativeTemplateAccessorWithSideEffects_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_NativeTemplateAccessorWithSideEffects_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_NativeTemplateAccessorWithSideEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_NativeTemplateAccessorWithSideEffects_Test_vtable {
        destroy: AccessorTest_NativeTemplateAccessorWithSideEffects_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_NativeTemplateAccessorWithSideEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_NativeTemplateAccessorWithSideEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_NativeTemplateAccessorWithSideEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_NativeTemplateAccessorWithSideEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"get".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"set".as_ptr())),
            Some(Getter_plain),
            Some(Setter_plain),
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        CheckSideEffectFreeAccesses(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callGetter()".as_ptr()),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static AccessorTest_NativeTemplateAccessorWithSideEffects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_NativeTemplateAccessorWithSideEffects_Test_test_info_() {
    *AccessorTest_NativeTemplateAccessorWithSideEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8276);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeTemplateAccessorWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                569,
            ),
            unique_ptr_8276::release({
                *t_4.p() = make_unique_2ddc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_NativeTemplateAccessorWithSideEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_NativeAccessorsWithSideEffects_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_NativeAccessorsWithSideEffects_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_NativeAccessorsWithSideEffects_Test),
    pub delete: unsafe fn(*mut AccessorTest_NativeAccessorsWithSideEffects_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_NativeAccessorsWithSideEffects_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_NativeAccessorsWithSideEffects_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_NativeAccessorsWithSideEffects_Test),
    pub Setup:
        unsafe fn(*mut AccessorTest_NativeAccessorsWithSideEffects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_NativeAccessorsWithSideEffects_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_NativeAccessorsWithSideEffects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_NativeAccessorsWithSideEffects_Test_vtable {
        destroy: AccessorTest_NativeAccessorsWithSideEffects_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_NativeAccessorsWithSideEffects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_NativeAccessorsWithSideEffects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_NativeAccessorsWithSideEffects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_NativeAccessorsWithSideEffects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Install native data property with side effects.
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"get".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"set".as_ptr())),
            Some(Getter_plain),
            Some(Setter_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".as_ptr(),
        );
        CheckSideEffectFreeAccesses(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callGetter()".as_ptr()),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"callSetter()".as_ptr()),
        );
    }
}

pub static AccessorTest_NativeAccessorsWithSideEffects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_NativeAccessorsWithSideEffects_Test_test_info_() {
    *AccessorTest_NativeAccessorsWithSideEffects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_032e);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeAccessorsWithSideEffects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    595,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                595,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                595,
            ),
            unique_ptr_032e::release({
                *t_4.p() = make_unique_aea2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_NativeAccessorsWithSideEffects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorSetHasNoSideEffect_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorSetHasNoSideEffect_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_AccessorSetHasNoSideEffect_Test),
    pub delete: unsafe fn(*mut AccessorTest_AccessorSetHasNoSideEffect_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_AccessorSetHasNoSideEffect_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_AccessorSetHasNoSideEffect_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_AccessorSetHasNoSideEffect_Test),
    pub Setup: unsafe fn(*mut AccessorTest_AccessorSetHasNoSideEffect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_AccessorSetHasNoSideEffect_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_AccessorSetHasNoSideEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_AccessorSetHasNoSideEffect_Test_vtable {
        destroy: AccessorTest_AccessorSetHasNoSideEffect_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_AccessorSetHasNoSideEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_AccessorSetHasNoSideEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_AccessorSetHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_AccessorSetHasNoSideEffect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpNEImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()),
                    evaluate_global_mode::kDefault,
                    false,
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
        let _cmp = CmpEQImpl_i32_i32(0, *set_accessor_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"0 == set_accessor_call_count");
    }
}

pub static AccessorTest_AccessorSetHasNoSideEffect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessorTest_AccessorSetHasNoSideEffect_Test_test_info_() {
    *AccessorTest_AccessorSetHasNoSideEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6682);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessorSetHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    621,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                621,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                621,
            ),
            unique_ptr_6682::release({
                *t_4.p() = make_unique_1ff1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_AccessorSetHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test),
    pub delete: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_vtable {
        destroy: AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            Some(Setter_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffectToReceiver,
        ));
        rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false))), TestWithContext::context(this as *const TestWithContext), Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"return value".as_ptr())))), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpEQImpl_i32_i32(0, *set_accessor_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"0 == set_accessor_call_count");
    }
}

pub static AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_test_info_() {
    *AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e65c_3e65c);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetNativeDataPropertySetSideEffectReceiverCheck1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                663,
            ),
            __Cr_unique_ptr_e65c_3e65c::release({
                *t_4.p() = __Cr_make_unique_6ee1_712_96ee1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn ConstructCallback(info: *const FunctionCallbackInfo_Value) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test),
    pub delete: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_vtable {
        destroy: AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(ConstructCallback),
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasNoSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"bar".as_ptr())),
            Some(Getter_plain),
            Some(Setter_plain),
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasSideEffectToReceiver,
            side_effect_type::kHasSideEffectToReceiver,
        );
        rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)))), TestWithContext::context(this as *const TestWithContext), Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"f".as_ptr())), Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const templ), TestWithContext::context(this as *const TestWithContext)))))), V8_Fatal, c"context() ->Global() ->Set(context(), NewString(\"f\"), templ->GetFunction(context()).ToLocalChecked()) .FromJust()");
        rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"new f().bar".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false))), TestWithContext::context(this as *const TestWithContext), Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"return value".as_ptr())))), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"new f().bar\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"new f().bar = 1".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        let _cmp = CmpEQImpl_i32_i32(1, *set_accessor_call_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == set_accessor_call_count");
    }
}

pub static AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_test_info_() {
    *AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f12);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetNativeDataPropertySetSideEffectReceiverCheck2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    696,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                696,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                696,
            ),
            unique_ptr_2f12::release({
                *t_4.p() = make_unique_3c86();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_SetNativeDataPropertySetSideEffectReceiverCheck2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test),
    pub delete: unsafe fn(*mut AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_vtable {
        destroy: AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe_bool::ToChecked(&Object::SetNativeDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpNEImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()),
                    evaluate_global_mode::kDefault,
                    false,
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_test_info_() {
    *AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_586e);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessorSetNativeDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    730,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                730,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                730,
            ),
            unique_ptr_586e::release({
                *t_4.p() = __Cr_make_unique_e7bb_712_ce7bb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_AccessorSetNativeDataPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test),
    pub delete: unsafe fn(*mut AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_vtable {
        destroy: AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        Maybe_bool::ToChecked(&Object::SetLazyDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Maybe_bool::ToChecked(&Object::SetLazyDataProperty(
            Local_Object::op_arrow(&raw const obj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        ));
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpNEImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()),
                    evaluate_global_mode::kDefault,
                    false,
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_test_info_() {
    *AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3bd4_23bd4);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessorSetLazyDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    770,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                770,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                770,
            ),
            __Cr_unique_ptr_3bd4_23bd4::release({
                *t_4.p() = __Cr_make_unique_7251_712_d4faa9a978ed7251();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_AccessorSetLazyDataPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test),
    pub delete: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_vtable {
        destroy: AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(StringGetter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo2".as_ptr())),
            Some(StringGetter_plain),
            None,
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2 = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpNEImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2".as_ptr()),
                    evaluate_global_mode::kDefault,
                    false,
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_test_info_() {
    *AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c8d);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectTemplateSetNativeDataPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    809,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                809,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                809,
            ),
            unique_ptr_7c8d::release({
                *t_4.p() = make_unique_dfb9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_ObjectTemplateSetNativeDataPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test),
    pub delete: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_vtable {
        destroy: AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo2".as_ptr())),
            Some(Getter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2 = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpNEImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2".as_ptr()),
                    evaluate_global_mode::kDefault,
                    false,
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_test_info_() {
    *AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_546d);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectTemplateSetNativePropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    847,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                847,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                847,
            ),
            unique_ptr_546d::release({
                *t_4.p() = make_unique_4680();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_ObjectTemplateSetNativePropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test),
    pub delete: unsafe fn(*mut AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_vtable {
        destroy: AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let i_isolate = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
            as *mut crate::src::execution::isolate::Isolate;
        let mut delegate = NoopDelegate::new();
        Debug::SetDebugDelegate(
            crate::src::execution::isolate::Isolate::debug(i_isolate),
            &raw mut delegate as *mut DebugDelegate,
        );
        let templ = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::SetLazyDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(Getter_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetLazyDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo2".as_ptr())),
            Some(Getter_plain),
            Local_Data::new_Value(Local_Value::new()),
            None_,
            side_effect_type::kHasNoSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"obj".as_ptr()
                )),
                Local_Value::new_Object(obj)
            )),
            V8_Fatal,
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2".as_ptr()),
            evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect,
            false,
        ));
        // Check that setter is not allowlisted.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(EvaluateGlobal(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2 = 1".as_ptr()), evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect, false).IsEmpty(), V8_Fatal, c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        let _cmp = CmpNEImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut EvaluateGlobal(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"obj.foo2".as_ptr()),
                    evaluate_global_mode::kDefault,
                    false,
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_test_info_() {
    *AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffa6);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectTemplateSetLazyPropertyHasNoSideEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    885,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                885,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                885,
            ),
            unique_ptr_ffa6::release({
                *t_4.p() = __Cr_make_unique_34bb_712_634bb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_ObjectTemplateSetLazyPropertyHasNoSideEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn FunctionNativeGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    FunctionNativeGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn FunctionNativeGetter(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
    Isolate::ThrowError(
        PropertyCallbackInfo_Value::GetIsolate(info),
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            PropertyCallbackInfo_Value::GetIsolate(info),
            c"side effect in getter".as_ptr(),
            new_string_type::kNormal,
            -1,
        )),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test),
    pub delete: unsafe fn(*mut AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test),
    pub SetUp: unsafe fn(*mut AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test),
    pub TearDown: unsafe fn(*mut AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test),
    pub TestBody: unsafe fn(*mut AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test),
    pub Setup: unsafe fn(
        *mut AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_vtable {
        destroy: AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test::dtor,
        delete: |p0| unsafe {
            AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                None,
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
            Template::SetNativeDataProperty(
                Local_FunctionTemplate::op_arrow(&raw const templ) as *mut Template,
                Local_Name::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"name".as_ptr(),
                )),
                Some(FunctionNativeGetter_plain),
                None,
                Local_Data::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
            let func = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ),
                TestWithContext::context(this as *const TestWithContext),
            ));
            rt::check!(
                Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                        this as *const TestWithContext
                    )))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"func".as_ptr()
                    )),
                    Local_Value::new_Function(func)
                )),
                V8_Fatal,
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::check!(
                v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"func.bind()".as_ptr()).IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"func.bind()\").IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                None,
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
            Template::SetNativeDataProperty(
                Local_FunctionTemplate::op_arrow(&raw const templ) as *mut Template,
                Local_Name::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"length".as_ptr(),
                )),
                Some(FunctionNativeGetter_plain),
                None,
                Local_Data::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
            let func = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ),
                TestWithContext::context(this as *const TestWithContext),
            ));
            rt::check!(
                Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                        this as *const TestWithContext
                    )))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"func".as_ptr()
                    )),
                    Local_Value::new_Function(func)
                )),
                V8_Fatal,
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_2 = rt::guard(&raw mut try_catch);
            rt::check!(
                v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"func.bind()".as_ptr()).IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"func.bind()\").IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
    }
}

pub static AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_test_info_() {
    *AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_88b8);
        string::ctor_0(t_1.p(), c"AccessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BindFunctionTemplateSetNativeDataProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    932,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                932,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                932,
            ),
            unique_ptr_88b8::release({
                *t_4.p() = make_unique_74ae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTest_BindFunctionTemplateSetNativeDataProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn TestHostCreateShadowRealmContextCallback(initiator_context: Local_Context) -> MaybeLocal_Context {
    let isolate = Isolate::GetCurrent();
    let global_constructor = FunctionTemplate::New(
        isolate,
        None,
        Local_Data::new(),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let global_template =
        FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const global_constructor));
    // Check that getter is called on Function.prototype.bind.
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
        Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"func1".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        TestHostCreateShadowRealmContextCallback_Lambda_982::to_fn(
            &TestHostCreateShadowRealmContextCallback_Lambda_982 { _empty: 0 },
        ),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    // Check that getter is called on Function.prototype.bind.
    Template::SetNativeDataProperty(
        Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
        Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"func2".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        TestHostCreateShadowRealmContextCallback_Lambda_997::to_fn(
            &TestHostCreateShadowRealmContextCallback_Lambda_997 { _empty: 0 },
        ),
        None,
        Local_Data::new(),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    MaybeLocal_Context::new_Context(Context::New(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
        MaybeLocal_Value::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    ))
}

pub unsafe fn TestHostCreateShadowRealmContextCallback_plain(p0: usize) -> MaybeLocal_Context {
    TestHostCreateShadowRealmContextCallback(rt::same_bytes(p0))
}

impl TestHostCreateShadowRealmContextCallback_Lambda_982 {
    #[inline]
    pub unsafe fn __invoke(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::SetNativeDataProperty(
            Local_FunctionTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"name".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Some(FunctionNativeGetter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        ReturnValue_Value::Set_Function(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(isolate),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHostCreateShadowRealmContextCallback_Lambda_982 {
    pub _empty: u8,
}

impl TestHostCreateShadowRealmContextCallback_Lambda_997 {
    #[inline]
    pub unsafe fn __invoke(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), property, info);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, property: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::SetNativeDataProperty(
            Local_FunctionTemplate::op_arrow(&raw const templ) as *mut Template,
            Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"length".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Some(FunctionNativeGetter_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        ReturnValue_Value::Set_Function(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const templ),
                Isolate::GetCurrentContext(isolate),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHostCreateShadowRealmContextCallback_Lambda_997 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test {
    pub base: TestShadowRealmWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_vtable {
    pub destroy: unsafe fn(*mut AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test),
    pub delete: unsafe fn(*mut AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test),
    pub SetUp: unsafe fn(*mut AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test),
    pub TearDown: unsafe fn(*mut AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test),
    pub TestBody: unsafe fn(*mut AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test),
    pub Setup: unsafe fn(
        *mut AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_VTABLE: rt::Const<(
    rt::VTable<AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_vtable {
        destroy: AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test::dtor,
        delete: |p0| unsafe {
            AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestShadowRealmWithContext::ctor(this as *mut TestShadowRealmWithContext);
        *(this as *mut *const rt::Table) =
            &raw const AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!((*v8_flags.p()).harmony_shadow_realm.to_bool(), V8_Fatal, c"i::v8_flags.harmony_shadow_realm");
        Isolate::SetHostCreateShadowRealmContextCallback(
            WithIsolateScopeMixin_fde5::isolate(this as *const WithIsolateScopeMixin_fde5),
            Some(TestHostCreateShadowRealmContextCallback_plain),
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_fde5::isolate(
            this as *const WithIsolateScopeMixin_fde5,
        )));
        // Check that getter is called on WrappedFunctionCreate.
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(
                &raw mut try_catch,
                WithIsolateScopeMixin_fde5::isolate(this as *const WithIsolateScopeMixin_fde5),
            );
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::check!(
                WithIsolateScopeMixin_fde5::TryRunJS(
                    this as *mut WithIsolateScopeMixin_fde5,
                    c"new ShadowRealm().evaluate('globalThis.func1')".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func1')\").IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            let mut message = rt::room!(string);
            {
                rt::temp!(t_1, String__Utf8Value);
                String__Utf8Value::ctor(
                    t_1.p(),
                    WithIsolateScopeMixin_fde5::isolate(this as *const WithIsolateScopeMixin_fde5),
                    TryCatch::Exception(&raw const try_catch),
                );
                string::ctor_0(&raw mut message, String__Utf8Value::op_deref(t_1.live()), rt::zeroed!(allocator_i8));
            }
            let _message = rt::guard(&raw mut message);
            let _cmp: bool = {
                rt::temp!(t_2, string);
                string::ctor_0(
                    t_2.p(),
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                CmpEQImpl_string_ref_string_ref(&raw const message, t_2.live())
            };
            rt::check!(_cmp, V8_Fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
        // Check that getter is called on WrappedFunctionCreate.
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(
                &raw mut try_catch,
                WithIsolateScopeMixin_fde5::isolate(this as *const WithIsolateScopeMixin_fde5),
            );
            let _try_catch_2 = rt::guard(&raw mut try_catch);
            rt::check!(
                WithIsolateScopeMixin_fde5::TryRunJS(
                    this as *mut WithIsolateScopeMixin_fde5,
                    c"new ShadowRealm().evaluate('globalThis.func2')".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func2')\").IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            let mut message = rt::room!(string);
            {
                rt::temp!(t_3, String__Utf8Value);
                String__Utf8Value::ctor(
                    t_3.p(),
                    WithIsolateScopeMixin_fde5::isolate(this as *const WithIsolateScopeMixin_fde5),
                    TryCatch::Exception(&raw const try_catch),
                );
                string::ctor_0(&raw mut message, String__Utf8Value::op_deref(t_3.live()), rt::zeroed!(allocator_i8));
            }
            let _message_2 = rt::guard(&raw mut message);
            let _cmp: bool = {
                rt::temp!(t_4, string);
                string::ctor_0(
                    t_4.p(),
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                CmpEQImpl_string_ref_string_ref(&raw const message, t_4.live())
            };
            rt::check!(_cmp, V8_Fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
    }
}

pub static AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_test_info_() {
    *AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4103);
        string::ctor_0(t_1.p(), c"AccessorTestWithShadowRealm".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapFunctionTemplateSetNativeDataProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1013,
                );
                t_2.live()
            },
            GetTypeId_TestShadowRealmWithContext(),
            SuiteApiResolver_TestShadowRealmWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                1013,
            ),
            SuiteApiResolver_TestShadowRealmWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/accessor-unittest.cc".as_ptr(),
                1013,
            ),
            unique_ptr_4103::release({
                *t_4.p() = make_unique_c92f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessorTestWithShadowRealm_WrapFunctionTemplateSetNativeDataProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestShadowRealmWithContext::dtor(this as *mut TestShadowRealmWithContext); }
}
