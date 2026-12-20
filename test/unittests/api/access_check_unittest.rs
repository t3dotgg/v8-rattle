// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/access-check-unittest.cc

use crate::include::v8_callbacks::AccessType;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Array, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Integer,
    PropertyCallbackInfo_Value, ReturnValue_Array, ReturnValue_Boolean, ReturnValue_Integer, ReturnValue_Value,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Array, Local_Context, Local_Data, Local_External, Local_Function, Local_FunctionTemplate,
    Local_Int32, Local_Name, Local_Object, Local_ObjectTemplate, Local_Signature, Local_String_, Local_Value,
    MaybeLocal_Function, MaybeLocal_Int32, MaybeLocal_Object, MaybeLocal_ObjectTemplate, MaybeLocal_String_,
    MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DontDelete, None_, Object, side_effect_type};
use crate::include::v8_primitive::{Int32, Integer, String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Signature, Template, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::debug::debug::Debug;
use crate::src::handles::handles::{DirectHandle_JSFunction, DirectHandle_String_, handle_SharedFunctionInfo};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::Cast_JSFunction_d281;
use crate::src::objects::heap_object::IsJSFunction_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_760e_712_2760e, __Cr_unique_ptr_9b21_29b21, __Cr_unique_ptr_cfbb_ecfbb, make_unique_0b0e,
    make_unique_3422, make_unique_426d, make_unique_4492, make_unique_6329, make_unique_a1db, make_unique_ec74,
    unique_ptr_1b38, unique_ptr_1d2b, unique_ptr_2c20, unique_ptr_345a, unique_ptr_4476, unique_ptr_faf7,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32,
    MakePredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr, PredicateFormatterFromMatcher_IsInt32MatcherP_i32,
    PredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_AccessCheckTest, GetTypeId_AccessRegressionTest, SuiteApiResolver_AccessCheckTest,
    SuiteApiResolver_AccessRegressionTest,
};
use crate::test_::unittests::test_utils::v8_TestWithIsolate;
use crate::testing::gmock_support::{IsInt32_i32, IsString_const_i8_ptr};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub static g_cross_context_int: rt::Global<i32> = rt::Global::new(0);

pub static g_expect_interceptor_call: rt::Global<bool> = rt::Global::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest),
    pub delete: unsafe fn(*mut AccessCheckTest),
    pub SetUp: unsafe fn(*mut AccessCheckTest),
    pub TearDown: unsafe fn(*mut AccessCheckTest),
    pub TestBody: unsafe fn(*mut AccessCheckTest),
    pub Setup: unsafe fn(*mut AccessCheckTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_VTABLE: rt::Const<(rt::VTable<AccessCheckTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_vtable {
        destroy: AccessCheckTest::dtor,
        delete: |p0| unsafe {
            AccessCheckTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const AccessCheckTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }

    #[inline]
    pub unsafe fn CheckCanRunScriptInContext(this: *mut Self, context: Local_Context) {
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        *g_expect_interceptor_call.p() = false;
        *g_cross_context_int.p() = 0;
        // Running script in this context should work.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.foo = 42; this[23] = true;".as_ptr());
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.cross_context_int = 23".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(*g_cross_context_int.p(), 23);
        rt::check!(_cmp, V8_Fatal, c"g_cross_context_int == 23");
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(23)),
                c"RunJS(\"this.cross_context_int\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.cross_context_int".as_ptr()),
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn CheckCrossContextAccess(
        this: *mut Self,
        accessing_context: Local_Context,
        accessed_object: Local_Object,
    ) {
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"other".as_ptr())),
            Local_Value::new_Object(accessed_object),
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, accessing_context);
        let _context_scope = rt::guard(&raw mut context_scope);
        *g_expect_interceptor_call.p() = false;
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::check!(Object::SetNativeDataProperty(Local_Object::op_arrow(&raw const accessed_object), accessing_context, Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())), AccessCheckTest_CheckCrossContextAccess_Lambda_53::to_fn(&AccessCheckTest_CheckCrossContextAccess_Lambda_53 { _empty: 0 }), None, Local_Data::new(), None_, side_effect_type::kHasSideEffect, side_effect_type::kHasSideEffect).IsNothing(), V8_Fatal, c"accessed_object ->SetNativeDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_2 = rt::guard(&raw mut try_catch);
            rt::check!(Object::SetLazyDataProperty(Local_Object::op_arrow(&raw const accessed_object), accessing_context, Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())), AccessCheckTest_CheckCrossContextAccess_Lambda_64::to_fn(&AccessCheckTest_CheckCrossContextAccess_Lambda_64 { _empty: 0 }), Local_Data::new(), None_, side_effect_type::kHasSideEffect, side_effect_type::kHasSideEffect).IsNothing(), V8_Fatal, c"accessed_object ->SetLazyDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_3 = rt::guard(&raw mut try_catch);
            rt::check!(Object::CreateDataProperty_Local_Name(Local_Object::op_arrow(&raw const accessed_object), accessing_context, Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())), Local_Value::new_Integer(Integer::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), 42))).IsNothing(), V8_Fatal, c"accessed_object ->CreateDataProperty(accessing_context, NewString(\"foo\"), v8::Integer::New(isolate(), 42)) .IsNothing()");
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        *g_expect_interceptor_call.p() = true;
        *g_cross_context_int.p() = 23;
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_4 = rt::guard(&raw mut try_catch);
            rt::check!(
                v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"this.other.foo".as_ptr()).IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"this.other.foo\").IsEmpty()"
            );
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_5 = rt::guard(&raw mut try_catch);
            rt::check!(
                v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"this.other[23]".as_ptr()).IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"this.other[23]\").IsEmpty()"
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(23)),
                c"RunJS(\"this.other.cross_context_int\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.other.cross_context_int".as_ptr()),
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.other.cross_context_int = 42".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(42)),
                c"RunJS(\"this.other[7]\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.other[7]".as_ptr()),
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr::call_Local_Value(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_IsStringMatcherP_const_i8_ptr(IsString_const_i8_ptr(
                    c"[\"7\",\"cross_context_int\"]".as_ptr(),
                )),
                c"RunJS(\"JSON.stringify(Object.getOwnPropertyNames(this.other))\")".as_ptr(),
                &v8_TestWithIsolate::RunJS(
                    this as *mut v8_TestWithIsolate,
                    c"JSON.stringify(Object.getOwnPropertyNames(this.other))".as_ptr(),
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
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_CheckCrossContextAccess_Lambda_53 {
    pub _empty: u8,
}

impl AccessCheckTest_CheckCrossContextAccess_Lambda_53 {
    #[inline]
    pub unsafe fn __invoke(p1: Local_Name, p2: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), p1, p2);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local_Name, p2: *const PropertyCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                57,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_CheckCrossContextAccess_Lambda_64 {
    pub _empty: u8,
}

impl AccessCheckTest_CheckCrossContextAccess_Lambda_64 {
    #[inline]
    pub unsafe fn __invoke(p1: Local_Name, p2: *const PropertyCallbackInfo_Value) {
        Self::call(std::ptr::null::<Self>(), p1, p2);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local_Name, p2: *const PropertyCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                68,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

impl AccessCheckTest {
    #[inline]
    pub unsafe fn CheckCrossContextAccessWithException(
        this: *mut Self,
        accessing_context: Local_Context,
        accessed_object: Local_Object,
    ) {
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"other".as_ptr())),
            Local_Value::new_Object(accessed_object),
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, accessing_context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"this.other.should_throw".as_ptr());
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe_bool::FromJust(&mut Value::Equals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(&raw const try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_2 = rt::guard(&raw mut try_catch);
            v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"this.other.should_throw = 8".as_ptr());
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe_bool::FromJust(&mut Value::Equals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(&raw const try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_3 = rt::guard(&raw mut try_catch);
            v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"this.other[42]".as_ptr());
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe_bool::FromJust(&mut Value::Equals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(&raw const try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_4 = rt::guard(&raw mut try_catch);
            v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"this.other[42] = 8".as_ptr());
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe_bool::FromJust(&mut Value::Equals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(&raw const try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
    }
}

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_Isolate_ptr(isolate: *mut Isolate, x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

pub unsafe fn AccessCheck(accessing_context: Local_Context, accessed_object: Local_Object, data: Local_Value) -> bool {
    false
}

pub unsafe fn AccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    AccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn CompileRun(isolate: *mut Isolate, source: *const i8) -> MaybeLocal_Value {
    let source_string = v8_str_Isolate_ptr(isolate, source);
    let context = Isolate::GetCurrentContext(isolate);
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_GetOwnPropertyDescriptor_Test {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_GetOwnPropertyDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest_GetOwnPropertyDescriptor_Test),
    pub delete: unsafe fn(*mut AccessCheckTest_GetOwnPropertyDescriptor_Test),
    pub SetUp: unsafe fn(*mut AccessCheckTest_GetOwnPropertyDescriptor_Test),
    pub TearDown: unsafe fn(*mut AccessCheckTest_GetOwnPropertyDescriptor_Test),
    pub TestBody: unsafe fn(*mut AccessCheckTest_GetOwnPropertyDescriptor_Test),
    pub Setup: unsafe fn(*mut AccessCheckTest_GetOwnPropertyDescriptor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_GetOwnPropertyDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTest_GetOwnPropertyDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_GetOwnPropertyDescriptor_Test_vtable {
        destroy: AccessCheckTest_GetOwnPropertyDescriptor_Test::dtor,
        delete: |p0| unsafe {
            AccessCheckTest_GetOwnPropertyDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessCheckTest_GetOwnPropertyDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest_GetOwnPropertyDescriptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessCheckTest_GetOwnPropertyDescriptor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Isolate::SetFailedAccessCheckCallbackFunction(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_179::to_fn(
                &AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_179 { _empty: 0 },
            ),
        );
        let global_template = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        ObjectTemplate::SetAccessCheckCallback(
            Local_ObjectTemplate::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            Local_Value::new(),
        );
        let getter_template = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185::to_fn(
                &AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185 { _empty: 0 },
            ),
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
        FunctionTemplate::SetAcceptAnyReceiver(Local_FunctionTemplate::op_arrow(&raw const getter_template), false);
        let setter_template = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_188::to_fn(
                &AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_188 { _empty: 0 },
            ),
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
        FunctionTemplate::SetAcceptAnyReceiver(Local_FunctionTemplate::op_arrow(&raw const setter_template), false);
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            None_,
        );
        let target_context = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let accessing_context = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"other".as_ptr())),
            Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const target_context))),
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, accessing_context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let no_access_str = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"no access".as_ptr());
        let mut result = Local_Value::new();
        result = MaybeLocal_Value::ToLocalChecked(&mut CompileRun(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .get.call(other);} catch(e) {  m = e.message;};m".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                    Local_String_::op_arrow(&raw const no_access_str) as *const Value,
                    accessing_context,
                    result,
                ))),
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
                        string_view {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        215,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"no_access_str->Equals(accessing_context, result).FromJust()".as_ptr(),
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
        result = MaybeLocal_Value::ToLocalChecked(&mut CompileRun(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .set.call(other, 42);} catch(e) {  m = e.message;};m".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                    Local_String_::op_arrow(&raw const no_access_str) as *const Value,
                    accessing_context,
                    result,
                ))),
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
                        string_view {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        227,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"no_access_str->Equals(accessing_context, result).FromJust()".as_ptr(),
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
}

pub static AccessCheckTest_GetOwnPropertyDescriptor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_GetOwnPropertyDescriptor_Test_test_info_() {
    *AccessCheckTest_GetOwnPropertyDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b38);
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetOwnPropertyDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver_AccessCheckTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver_AccessCheckTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_1b38::release({
                *t_4.p() = make_unique_4492();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTest_GetOwnPropertyDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_179 {
    pub _empty: u8,
}

impl AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_179 {
    #[inline]
    pub unsafe fn __invoke(host: Local_Object, type_: AccessType, data: Local_Value) {
        Self::call(std::ptr::null::<Self>(), host, type_, data);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: AccessType, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, AccessType, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, host: Local_Object, type_: AccessType, data: Local_Value) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185 {
    pub _empty: u8,
}

impl AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                185,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_188 {
    pub _empty: u8,
}

impl AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_188 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                188,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_vtable {
    pub destroy: unsafe fn(*mut AccessRegressionTest),
    pub delete: unsafe fn(*mut AccessRegressionTest),
    pub SetUp: unsafe fn(*mut AccessRegressionTest),
    pub TearDown: unsafe fn(*mut AccessRegressionTest),
    pub TestBody: unsafe fn(*mut AccessRegressionTest),
    pub Setup: unsafe fn(*mut AccessRegressionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessRegressionTest_VTABLE: rt::Const<(rt::VTable<AccessRegressionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessRegressionTest_vtable {
            destroy: AccessRegressionTest::dtor,
            delete: |p0| unsafe {
                AccessRegressionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AccessRegressionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) = &raw const AccessRegressionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }

    #[inline]
    pub unsafe fn RetrieveFunctionFrom(
        this: *mut Self,
        context: Local_Context,
        script: *const i8,
    ) -> DirectHandle_JSFunction {
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let getter = MaybeLocal_Value::ToLocalChecked(&mut CompileRun(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            script,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsFunction(Local_Value::op_arrow(
                    &raw const getter,
                ))),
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
                        string_view {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        236,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"getter->IsFunction()".as_ptr(),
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
        let r =
            Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&Local_Function::Cast_Value(getter)), false);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSFunction_Tagged_HeapObject(r.op_deref().base)),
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
                        string_view {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        240,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(*r)".as_ptr(),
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
        Cast_JSFunction_d281(r, SourceLocation::CurrentIfDebug())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test {
    pub base: AccessRegressionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_vtable {
    pub destroy: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test),
    pub delete: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test),
    pub SetUp: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test),
    pub TearDown: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test),
    pub TestBody: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test),
    pub Setup: unsafe fn(
        *mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_VTABLE: rt::Const<(
    rt::VTable<AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_vtable {
        destroy: AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test::dtor,
        delete: |p0| unsafe {
            AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessRegressionTest::ctor(this as *mut AccessRegressionTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The setup creates two contexts and sets an object created
        // in context 1 on the global of context 2.
        // The object has an accessor pair {property}. Accessing the
        // property descriptor of {property} causes instantiation of the
        // accessor pair. The test checks that the access pair has the
        // correct native context.
        let getter_template = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_254::to_fn(
                &AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_254 {
                    _empty: 0,
                },
            ),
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
        let setter_template = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_256::to_fn(
                &AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_256 {
                    _empty: 0,
                },
            ),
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
        let object_template = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            None_,
        );
        let context1 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context2 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let object = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const object_template),
            context1,
        ));
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context2))),
            context2,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"object_from_context1".as_ptr(),
            )),
            Local_Value::new_Object(object),
        )
        .Check();
        let getter = AccessRegressionTest::RetrieveFunctionFrom(
            this as *mut AccessRegressionTest,
            context2,
            c"Object.getOwnPropertyDescriptor(object_from_context1, 'property').get".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f9aa(
                &raw mut gtest_ar,
                c"getter->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context1)".as_ptr(),
                &JSFunction::native_context(getter.op_arrow().op_arrow().op_arrow()),
                &Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const context1), false).op_deref(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_test_info_() {
    *AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d2b);
        string::ctor_0(t_1.p(), c"AccessRegressionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstantiatedLazyAccessorPairsHaveCorrectNativeContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_AccessRegressionTest(),
            SuiteApiResolver_AccessRegressionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver_AccessRegressionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_1d2b::release({
                *t_4.p() = make_unique_a1db();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessRegressionTest::dtor(this as *mut AccessRegressionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_254 {
    pub _empty: u8,
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_254 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                254,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_256 {
    pub _empty: u8,
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_256 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                256,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test {
    pub base: AccessRegressionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_vtable {
    pub destroy: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test),
    pub delete: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test),
    pub SetUp: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test),
    pub TearDown: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test),
    pub TestBody: unsafe fn(*mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test),
    pub Setup: unsafe fn(
        *mut AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_VTABLE: rt::Const<(
    rt::VTable<AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_vtable {
        destroy: AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test::dtor,
        delete: |p0| unsafe {
            AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessRegressionTest::ctor(this as *mut AccessRegressionTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let getter_template = FunctionTemplate::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_293::to_fn(&AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_293 { _empty: 0 }), Local_Data::new(), Local_Signature::new(), 0, constructor_behavior::kAllow, side_effect_type::kHasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        let setter_template = FunctionTemplate::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_295::to_fn(&AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_295 { _empty: 0 }), Local_Data::new(), Local_Signature::new(), 0, constructor_behavior::kAllow, side_effect_type::kHasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        let break_template = FunctionTemplate::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_297::to_fn(&AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_297 { _empty: 0 }), Local_Data::new(), Local_Signature::new(), 0, constructor_behavior::kAllow, side_effect_type::kHasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        let context1 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context2 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let object_template = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            c"breakfn".as_ptr(),
            Local_Data::new_FunctionTemplate(break_template),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            None_,
        );
        let object1 = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const object_template),
            context1,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context1))),
                        context1,
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"object".as_ptr(),
                        )),
                        Local_Value::new_Object(object1),
                    )
                    .IsJust(),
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
                        string_view {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        310,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->Global()->Set(context1, NewString(\"object\"), object1).IsJust()".as_ptr(),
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
        let object2 = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const object_template),
            context2,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context2))),
                        context2,
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"object".as_ptr(),
                        )),
                        Local_Value::new_Object(object2),
                    )
                    .IsJust(),
                ),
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
                        string_view {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        315,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->Global()->Set(context2, NewString(\"object\"), object2).IsJust()".as_ptr(),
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
        // Force instantiation of the JSFunction for the getter and setter
        // of {object.property} by setting a break point on {object.breakfn}
        {
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, context1);
            let _context_scope = rt::guard(&raw mut context_scope);
            let iso = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
                as *mut crate::src::execution::isolate::Isolate;
            let break_fn = AccessRegressionTest::RetrieveFunctionFrom(
                this as *mut AccessRegressionTest,
                context1,
                c"object.breakfn".as_ptr(),
            );
            let mut id: i32 = 0;
            Debug::SetBreakpointForFunction(
                crate::src::execution::isolate::Isolate::debug(iso),
                handle_SharedFunctionInfo(JSFunction::shared(break_fn.op_arrow().op_arrow().op_arrow()), iso),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    crate::src::execution::isolate::Isolate::factory(iso) as *mut FactoryBase_Factory,
                )),
                &raw mut id,
                Debug::kRegular,
            );
        }
        let getter_c1 = AccessRegressionTest::RetrieveFunctionFrom(
            this as *mut AccessRegressionTest,
            context1,
            c"Object.getOwnPropertyDescriptor(object, 'property').get".as_ptr(),
        );
        let getter_c2 = AccessRegressionTest::RetrieveFunctionFrom(
            this as *mut AccessRegressionTest,
            context2,
            c"Object.getOwnPropertyDescriptor(object, 'property').get".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f9aa(
                &raw mut gtest_ar,
                c"getter_c1->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context1)".as_ptr(),
                &JSFunction::native_context(getter_c1.op_arrow().op_arrow().op_arrow()),
                &Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const context1), false).op_deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f9aa(
                &raw mut gtest_ar,
                c"getter_c2->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context2)".as_ptr(),
                &JSFunction::native_context(getter_c2.op_arrow().op_arrow().op_arrow()),
                &Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const context2), false).op_deref(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
    }
}

pub static AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_test_info_() {
    *AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cfbb_ecfbb);
        string::ctor_0(t_1.p(), c"AccessRegressionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            GetTypeId_AccessRegressionTest(),
            SuiteApiResolver_AccessRegressionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver_AccessRegressionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                280,
            ),
            __Cr_unique_ptr_cfbb_ecfbb::release({
                *t_4.p() = make_unique_ec74();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessRegressionTest::dtor(this as *mut AccessRegressionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_293 {
    pub _empty: u8,
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_293 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                293,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_295 {
    pub _empty: u8,
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_295 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                295,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_297 {
    pub _empty: u8,
}

impl AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_297 {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo_Value) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                297,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    NamedGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedGetter(property: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe_bool::FromJust(&mut Value::Equals(
        Local_Name::op_arrow(&raw const property) as *const Value,
        context,
        Local_Value::new_String_(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    ReturnValue_Value::Set_i32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), *g_cross_context_int.p());
    intercepted::kYes
}

pub unsafe fn NamedSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) -> Intercepted {
    NamedSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn NamedSetter(
    property: Local_Name,
    value: Local_Value,
    info: *const PropertyCallbackInfo_Boolean,
) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe_bool::FromJust(&mut Value::Equals(
        Local_Name::op_arrow(&raw const property) as *const Value,
        context,
        Local_Value::new_String_(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    if Value::IsInt32(Local_Value::op_arrow(&raw const value)) {
        *g_cross_context_int.p() = Int32::Value(Local_Int32::op_arrow(&MaybeLocal_Int32::ToLocalChecked(
            &mut Value::ToInt32(Local_Value::op_arrow(&raw const value), context),
        )));
    }
    intercepted::kYes
}

pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
    NamedQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedQuery(property: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Integer::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe_bool::FromJust(&mut Value::Equals(
        Local_Name::op_arrow(&raw const property) as *const Value,
        context,
        Local_Value::new_String_(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    ReturnValue_Integer::Set(&mut PropertyCallbackInfo_Integer::GetReturnValue(info), DontDelete as i32);
    intercepted::kYes
}

pub unsafe fn NamedDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo_Boolean) -> Intercepted {
    NamedDeleter(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedDeleter(property: Local_Name, info: *const PropertyCallbackInfo_Boolean) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe_bool::FromJust(&mut Value::Equals(
        Local_Name::op_arrow(&raw const property) as *const Value,
        context,
        Local_Value::new_String_(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), false);
    intercepted::kYes
}

pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Array::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let names = Array::New(isolate, 1);
    Maybe_bool::FromJust(&mut Object::Set(
        Local_Array::op_arrow(&raw const names) as *mut Object,
        context,
        0,
        Local_Value::new_String_(v8_str(c"cross_context_int".as_ptr())),
    ));
    ReturnValue_Array::Set_Array(&mut PropertyCallbackInfo_Array::GetReturnValue(info), names);
}

pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue_Value::Set_i32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), *g_cross_context_int.p());
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedSetter(index: u32, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
        let context = Isolate::GetCurrentContext(isolate);
        if Value::IsInt32(Local_Value::op_arrow(&raw const value)) {
            *g_cross_context_int.p() = Int32::Value(Local_Int32::op_arrow(&MaybeLocal_Int32::ToLocalChecked(
                &mut Value::ToInt32(Local_Value::op_arrow(&raw const value), context),
            )));
        }
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedSetter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo_Boolean) -> Intercepted {
    IndexedSetter(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue_Integer::Set(&mut PropertyCallbackInfo_Integer::GetReturnValue(info), DontDelete as i32);
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedDeleter(index: u32, info: *const PropertyCallbackInfo_Boolean) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), false);
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Array::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let names = Array::New(isolate, 1);
    Maybe_bool::FromJust(&mut Object::Set(
        Local_Array::op_arrow(&raw const names) as *mut Object,
        context,
        0,
        Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"7".as_ptr())),
    ));
    ReturnValue_Array::Set_Array(&mut PropertyCallbackInfo_Array::GetReturnValue(info), names);
}

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kFunctionTemplateTag: u16 = 24;

pub unsafe fn MethodGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    MethodGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn MethodGetter(property: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let data: Local_External = PropertyCallbackInfo_Value::DataV2(info).As_External();
    let function_template: *mut Local_FunctionTemplate =
        External::Value(Local_External::op_arrow(&raw const data), kFunctionTemplateTag) as *mut Local_FunctionTemplate;
    ReturnValue_Value::Set_Function(
        &mut PropertyCallbackInfo_Value::GetReturnValue(info),
        MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(function_template),
            context,
        )),
    );
    intercepted::kYes
}

pub unsafe fn MethodCallback(info: *const FunctionCallbackInfo_Value) {
    ReturnValue_Value::Set_i32(&mut FunctionCallbackInfo_Value::GetReturnValue(info), 8);
}

pub unsafe fn NamedGetterThrowsException_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    NamedGetterThrowsException(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedGetterThrowsException(property: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    Isolate::ThrowException(isolate, Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())));
    intercepted::kYes
}

pub unsafe fn NamedSetterThrowsException_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo_Boolean,
) -> Intercepted {
    NamedSetterThrowsException(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn NamedSetterThrowsException(
    property: Local_Name,
    value: Local_Value,
    info: *const PropertyCallbackInfo_Boolean,
) -> Intercepted {
    let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
    Isolate::ThrowException(isolate, Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())));
    intercepted::kYes
}

pub unsafe fn IndexedGetterThrowsException(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    Isolate::ThrowException(isolate, Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())));
    intercepted::kYes
}

pub unsafe fn IndexedSetterThrowsException(
    index: u32,
    value: Local_Value,
    info: *const PropertyCallbackInfo_Boolean,
) -> Intercepted {
    let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
    Isolate::ThrowException(isolate, Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())));
    intercepted::kYes
}

pub unsafe fn IndexedSetterThrowsException_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo_Boolean,
) -> Intercepted {
    IndexedSetterThrowsException(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn GetCrossContextInt_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
    GetCrossContextInt(rt::same_bytes(p0), p1)
}

pub unsafe fn GetCrossContextInt(property: Local_Name, info: *const PropertyCallbackInfo_Value) {
    rt::check!(!*g_expect_interceptor_call.p(), V8_Fatal, c"!g_expect_interceptor_call");
    ReturnValue_Value::Set_i32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), *g_cross_context_int.p());
}

pub unsafe fn SetCrossContextInt_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
    SetCrossContextInt(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn SetCrossContextInt(property: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
    rt::check!(!*g_expect_interceptor_call.p(), V8_Fatal, c"!g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    if Value::IsInt32(Local_Value::op_arrow(&raw const value)) {
        *g_cross_context_int.p() = Int32::Value(Local_Int32::op_arrow(&MaybeLocal_Int32::ToLocalChecked(
            &mut Value::ToInt32(Local_Value::op_arrow(&raw const value), context),
        )));
    }
}

pub unsafe fn Return42(property: Local_String_, info: *const PropertyCallbackInfo_Value) {
    ReturnValue_Value::Set_i32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), 42);
}

pub unsafe fn Ctor(info: *const FunctionCallbackInfo_Value) {
    rt::check!(FunctionCallbackInfo_Value::IsConstructCall(info), V8_Fatal, c"info.IsConstructCall()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_AccessCheckWithInterceptor_Test {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_AccessCheckWithInterceptor_Test_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest_AccessCheckWithInterceptor_Test),
    pub delete: unsafe fn(*mut AccessCheckTest_AccessCheckWithInterceptor_Test),
    pub SetUp: unsafe fn(*mut AccessCheckTest_AccessCheckWithInterceptor_Test),
    pub TearDown: unsafe fn(*mut AccessCheckTest_AccessCheckWithInterceptor_Test),
    pub TestBody: unsafe fn(*mut AccessCheckTest_AccessCheckWithInterceptor_Test),
    pub Setup:
        unsafe fn(*mut AccessCheckTest_AccessCheckWithInterceptor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_AccessCheckWithInterceptor_Test_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTest_AccessCheckWithInterceptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_AccessCheckWithInterceptor_Test_vtable {
        destroy: AccessCheckTest_AccessCheckWithInterceptor_Test::dtor,
        delete: |p0| unsafe {
            AccessCheckTest_AccessCheckWithInterceptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessCheckTest_AccessCheckWithInterceptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest_AccessCheckWithInterceptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessCheckTest_AccessCheckWithInterceptor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let global_template = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local_ObjectTemplate::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                Some(NamedSetter_plain),
                Some(NamedQuery_plain),
                Some(NamedDeleter_plain),
                Some(NamedEnumerator),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetter),
                Some(IndexedSetter_plain),
                Some(IndexedQuery),
                Some(IndexedDeleter),
                Some(IndexedEnumerator),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            Local_Value::new(),
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"cross_context_int".as_ptr(),
            )),
            Some(GetCrossContextInt_plain),
            Some(SetCrossContextInt_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let context0 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCanRunScriptInContext(this as *mut AccessCheckTest, context0);
        // Create another context.
        let context1 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCrossContextAccess(
            this as *mut AccessCheckTest,
            context1,
            Context::Global(Local_Context::op_arrow(&raw const context0)),
        );
    }
}

pub static AccessCheckTest_AccessCheckWithInterceptor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_AccessCheckWithInterceptor_Test_test_info_() {
    *AccessCheckTest_AccessCheckWithInterceptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4476);
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessCheckWithInterceptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver_AccessCheckTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver_AccessCheckTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_4476::release({
                *t_4.p() = make_unique_0b0e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTest_AccessCheckWithInterceptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test),
    pub delete: unsafe fn(*mut AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test),
    pub SetUp: unsafe fn(*mut AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test),
    pub TearDown: unsafe fn(*mut AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test),
    pub TestBody: unsafe fn(*mut AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test),
    pub Setup: unsafe fn(
        *mut AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_vtable {
        destroy: AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test::dtor,
        delete: |p0| unsafe {
            AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let global_template = FunctionTemplate::New(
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
        let signature = Signature::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), global_template);
        let mut function_template = rt::room!(Local_FunctionTemplate);
        function_template = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(MethodCallback),
            Local_Data::new_External(External::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut function_template as *mut rt::c_void,
                kFunctionTemplateTag,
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
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const global_template,
            ))),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(MethodGetter_plain),
                None,
                None,
                None,
                None,
                Local_Data::new_External(External::New(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    &raw mut function_template as *mut rt::c_void,
                    kFunctionTemplateTag,
                )),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            Local_Value::new(),
        );
        let accessed_object = MaybeLocal_Object::ToLocalChecked(&mut Context::NewRemoteContext(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const global_template)),
            MaybeLocal_Value::new(),
        ));
        let accessing_context = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(FunctionTemplate::InstanceTemplate(
                Local_FunctionTemplate::op_arrow(&raw const global_template),
            )),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"other".as_ptr())),
            Local_Value::new_Object(accessed_object),
        ));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, accessing_context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_IsInt32MatcherP_i32::call_Local_Value(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_IsInt32MatcherP_i32(IsInt32_i32(8)),
                    c"RunJS(\"this.other.method()\")".as_ptr(),
                    &v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"this.other.method()".as_ptr()),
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
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            579,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        }
    }
}

pub static AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_test_info_() {
    *AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_faf7);
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallFunctionWithRemoteContextReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver_AccessCheckTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver_AccessCheckTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_faf7::release({
                *t_4.p() = __Cr_make_unique_760e_712_2760e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test),
    pub delete: unsafe fn(*mut AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test),
    pub SetUp: unsafe fn(*mut AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test),
    pub TearDown: unsafe fn(*mut AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test),
    pub TestBody: unsafe fn(*mut AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test),
    pub Setup: unsafe fn(
        *mut AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_vtable {
        destroy: AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test::dtor,
        delete: |p0| unsafe {
            AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Isolate::SetFailedAccessCheckCallbackFunction(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_TestBody_Lambda::to_fn(
                &AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_TestBody_Lambda { _empty: 0 },
            ),
        );
        let global_template = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local_ObjectTemplate::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetterThrowsException_plain),
                Some(NamedSetterThrowsException_plain),
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetterThrowsException),
                Some(IndexedSetterThrowsException_plain),
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            Local_Value::new(),
        );
        // Create two contexts.
        let context0 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context1 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCrossContextAccessWithException(
            this as *mut AccessCheckTest,
            context1,
            Context::Global(Local_Context::op_arrow(&raw const context0)),
        );
    }
}

pub static AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_test_info_() {
    *AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9b21_29b21);
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessCheckWithExceptionThrowingInterceptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    584,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver_AccessCheckTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                584,
            ),
            SuiteApiResolver_AccessCheckTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                584,
            ),
            __Cr_unique_ptr_9b21_29b21::release({
                *t_4.p() = make_unique_426d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(target: Local_Object, type_: AccessType, data: Local_Value) {
        Self::call(std::ptr::null::<Self>(), target, type_, data);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: AccessType, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, AccessType, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, target: Local_Object, type_: AccessType, data: Local_Value) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_NewRemoteContext_Test {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_NewRemoteContext_Test_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest_NewRemoteContext_Test),
    pub delete: unsafe fn(*mut AccessCheckTest_NewRemoteContext_Test),
    pub SetUp: unsafe fn(*mut AccessCheckTest_NewRemoteContext_Test),
    pub TearDown: unsafe fn(*mut AccessCheckTest_NewRemoteContext_Test),
    pub TestBody: unsafe fn(*mut AccessCheckTest_NewRemoteContext_Test),
    pub Setup: unsafe fn(*mut AccessCheckTest_NewRemoteContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_NewRemoteContext_Test_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTest_NewRemoteContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_NewRemoteContext_Test_vtable {
        destroy: AccessCheckTest_NewRemoteContext_Test::dtor,
        delete: |p0| unsafe {
            AccessCheckTest_NewRemoteContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessCheckTest_NewRemoteContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest_NewRemoteContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessCheckTest_NewRemoteContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let global_template = ObjectTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_FunctionTemplate::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local_ObjectTemplate::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                Some(NamedSetter_plain),
                Some(NamedQuery_plain),
                Some(NamedDeleter_plain),
                Some(NamedEnumerator),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetter),
                Some(IndexedSetter_plain),
                Some(IndexedQuery),
                Some(IndexedDeleter),
                Some(IndexedEnumerator),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            Local_Value::new(),
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const global_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"cross_context_int".as_ptr(),
            )),
            Some(GetCrossContextInt_plain),
            Some(SetCrossContextInt_plain),
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let global0 = MaybeLocal_Object::ToLocalChecked(&mut Context::NewRemoteContext(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            global_template,
            MaybeLocal_Value::new(),
        ));
        // Create a real context.
        {
            let _other_scope =
                rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
            let context1 = Context::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCrossContextAccess(this as *mut AccessCheckTest, context1, global0);
        }
        // Create a context using the detached global.
        {
            let _other_scope_2 =
                rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
            let context2 = Context::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
                MaybeLocal_Value::new_Object(global0),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCanRunScriptInContext(this as *mut AccessCheckTest, context2);
        }
        // Turn a regular context into a remote context.
        {
            let _other_scope_3 =
                rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
            let context3 = Context::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCanRunScriptInContext(this as *mut AccessCheckTest, context3);
            // Turn the global object into a remote context, and try to access it.
            let context3_global = Context::Global(Local_Context::op_arrow(&raw const context3));
            Context::DetachGlobal(Local_Context::op_arrow(&raw const context3));
            let global3 = MaybeLocal_Object::ToLocalChecked(&mut Context::NewRemoteContext(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                global_template,
                MaybeLocal_Value::new_Object(context3_global),
            ));
            let context4 = Context::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCrossContextAccess(this as *mut AccessCheckTest, context4, global3);
            // Turn it back into a regular context.
            let context5 = Context::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
                MaybeLocal_Value::new_Object(global3),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCanRunScriptInContext(this as *mut AccessCheckTest, context5);
        }
    }
}

pub static AccessCheckTest_NewRemoteContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_NewRemoteContext_Test_test_info_() {
    *AccessCheckTest_NewRemoteContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_345a);
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewRemoteContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    605,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver_AccessCheckTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                605,
            ),
            SuiteApiResolver_AccessCheckTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                605,
            ),
            unique_ptr_345a::release({
                *t_4.p() = make_unique_6329();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTest_NewRemoteContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_NewRemoteInstance_Test {
    pub base: AccessCheckTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_NewRemoteInstance_Test_vtable {
    pub destroy: unsafe fn(*mut AccessCheckTest_NewRemoteInstance_Test),
    pub delete: unsafe fn(*mut AccessCheckTest_NewRemoteInstance_Test),
    pub SetUp: unsafe fn(*mut AccessCheckTest_NewRemoteInstance_Test),
    pub TearDown: unsafe fn(*mut AccessCheckTest_NewRemoteInstance_Test),
    pub TestBody: unsafe fn(*mut AccessCheckTest_NewRemoteInstance_Test),
    pub Setup: unsafe fn(*mut AccessCheckTest_NewRemoteInstance_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AccessCheckTest_NewRemoteInstance_Test_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTest_NewRemoteInstance_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AccessCheckTest_NewRemoteInstance_Test_vtable {
        destroy: AccessCheckTest_NewRemoteInstance_Test::dtor,
        delete: |p0| unsafe {
            AccessCheckTest_NewRemoteInstance_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AccessCheckTest_NewRemoteInstance_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AccessCheckTest_NewRemoteInstance_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccessCheckTest::ctor(this as *mut AccessCheckTest);
        *(this as *mut *const rt::Table) =
            &raw const AccessCheckTest_NewRemoteInstance_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let tmpl = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(Ctor),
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
        let instance = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const tmpl));
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local_ObjectTemplate::op_arrow(&raw const instance),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                Some(NamedSetter_plain),
                Some(NamedQuery_plain),
                Some(NamedDeleter_plain),
                Some(NamedEnumerator),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetter),
                Some(IndexedSetter_plain),
                Some(IndexedQuery),
                Some(IndexedDeleter),
                Some(IndexedEnumerator),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            Local_Value::new(),
        );
        let obj = MaybeLocal_Object::ToLocalChecked(&mut FunctionTemplate::NewRemoteInstance(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
        ));
        let context = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCrossContextAccess(this as *mut AccessCheckTest, context, obj);
    }
}

pub static AccessCheckTest_NewRemoteInstance_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_NewRemoteInstance_Test_test_info_() {
    *AccessCheckTest_NewRemoteInstance_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c20);
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewRemoteInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    662,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver_AccessCheckTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                662,
            ),
            SuiteApiResolver_AccessCheckTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                662,
            ),
            unique_ptr_2c20::release({
                *t_4.p() = make_unique_3422();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AccessCheckTest_NewRemoteInstance_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}
