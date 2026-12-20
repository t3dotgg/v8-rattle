// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/access-check-unittest.cc

use crate::include::v8_callbacks::AccessType;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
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
use crate::include::v8_object::{DontDelete, None_, Object, side_effect_type};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, String_, new_string_type};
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
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9b21_29b21, __Cr_unique_ptr_cfbb_ecfbb, make_unique_T_712, unique_ptr_1b38, unique_ptr_1d2b,
    unique_ptr_2c20, unique_ptr_345a, unique_ptr_4476, unique_ptr_faf7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::debug::debug::Debug;
use crate::src::handles::handles::{DirectHandle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::IsJSFunction_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_AccessCheckTest, GetTypeId_AccessRegressionTest,
};
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::testing::gmock_support::{
    IsInt32MatcherP_i32, IsInt32_i32, IsStringMatcherP_const_i8_ptr, IsString_const_i8_ptr,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub static g_cross_context_int: rt::Global<i32> = rt::Global::new(0);

pub static g_expect_interceptor_call: rt::Global<bool> = rt::Global::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const AccessCheckTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn CheckCanRunScriptInContext(this: *mut Self, context: Local<Context>) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        *g_expect_interceptor_call.p() = false;
        *g_cross_context_int.p() = 0;
        // Running script in this context should work.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"this.foo = 42; this[23] = true;".as_ptr(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"this.cross_context_int = 23".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(*g_cross_context_int.p(), 23);
        rt::check!(_cmp, V8_Fatal, c"g_cross_context_int == 23");
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP_i32>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_35c2a(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsInt32MatcherP_i32>(IsInt32_i32(23)), c"RunJS(\"this.cross_context_int\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"this.cross_context_int".as_ptr()));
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
        accessing_context: Local<Context>,
        accessed_object: Local<Object>,
    ) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"other".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(accessed_object),
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, accessing_context);
        let _context_scope = rt::guard(context_scope);
        *g_expect_interceptor_call.p() = false;
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            rt::check!(Object::SetNativeDataProperty(Local::<Object>::op_arrow(&raw const accessed_object), accessing_context, Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"foo".as_ptr())), AccessCheckTest_CheckCrossContextAccess_Lambda_53::to_fn(&AccessCheckTest_CheckCrossContextAccess_Lambda_53 { _empty: 0 }), None, Local::<Data>::new(), None_, side_effect_type::kHasSideEffect, side_effect_type::kHasSideEffect).v8_IsNothing_const_179c1(), V8_Fatal, c"accessed_object ->SetNativeDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_2 = rt::guard(try_catch);
            rt::check!(Object::SetLazyDataProperty(Local::<Object>::op_arrow(&raw const accessed_object), accessing_context, Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"foo".as_ptr())), AccessCheckTest_CheckCrossContextAccess_Lambda_64::to_fn(&AccessCheckTest_CheckCrossContextAccess_Lambda_64 { _empty: 0 }), Local::<Data>::new(), None_, side_effect_type::kHasSideEffect, side_effect_type::kHasSideEffect).v8_IsNothing_const_179c1(), V8_Fatal, c"accessed_object ->SetLazyDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_3 = rt::guard(try_catch);
            rt::check!(Object::CreateDataProperty_Local_Name(Local::<Object>::op_arrow(&raw const accessed_object), accessing_context, Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"foo".as_ptr())), Local::<Value>::new_T_373::<Integer>(Integer::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 42))).v8_IsNothing_const_179c1(), V8_Fatal, c"accessed_object ->CreateDataProperty(accessing_context, NewString(\"foo\"), v8::Integer::New(isolate(), 42)) .IsNothing()");
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        *g_expect_interceptor_call.p() = true;
        *g_cross_context_int.p() = 23;
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_4 = rt::guard(try_catch);
            rt::check!(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"this.other.foo".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"this.other.foo\").IsEmpty()"
            );
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_5 = rt::guard(try_catch);
            rt::check!(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"this.other[23]".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"this.other[23]\").IsEmpty()"
            );
        }
        // Intercepted properties are accessible, however.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP_i32>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_35c2a(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsInt32MatcherP_i32>(IsInt32_i32(23)), c"RunJS(\"this.other.cross_context_int\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"this.other.cross_context_int".as_ptr()));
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
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"this.other.cross_context_int = 42".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsInt32MatcherP_i32>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_35c2a(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsInt32MatcherP_i32>(IsInt32_i32(42)), c"RunJS(\"this.other[7]\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"this.other[7]".as_ptr()));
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
            PredicateFormatterFromMatcher::<IsStringMatcherP_const_i8_ptr>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_f5b12(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsStringMatcherP_const_i8_ptr>(IsString_const_i8_ptr(c"[\"7\",\"cross_context_int\"]".as_ptr())), c"RunJS(\"JSON.stringify(Object.getOwnPropertyNames(this.other))\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"JSON.stringify(Object.getOwnPropertyNames(this.other))".as_ptr()));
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
        accessing_context: Local<Context>,
        accessed_object: Local<Object>,
    ) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"other".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(accessed_object),
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, accessing_context);
        let _context_scope = rt::guard(context_scope);
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"this.other.should_throw".as_ptr(),
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_2 = rt::guard(try_catch);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"this.other.should_throw = 8".as_ptr(),
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_3 = rt::guard(try_catch);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"this.other[42]".as_ptr(),
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_4 = rt::guard(try_catch);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"this.other[42] = 8".as_ptr(),
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                Value::IsString(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
                V8_Fatal,
                c"try_catch.Exception()->IsString()"
            );
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"exception".as_ptr()
                    )) as *const Value,
                    accessing_context,
                    TryCatch::Exception(try_catch)
                )),
                V8_Fatal,
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
    }
}

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_Isolate_ptr(isolate: *mut Isolate, x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

pub unsafe fn AccessCheck(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn AccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    AccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn CompileRun(isolate: *mut Isolate, source: *const i8) -> MaybeLocal<Value> {
    let source_string = v8_str_Isolate_ptr(isolate, source);
    let context = Isolate::GetCurrentContext(isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    Script::Run(Local::<Script>::op_arrow(&raw const script), context)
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_179::to_fn(
                &AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_179 { _empty: 0 },
            ),
        );
        let global_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallback(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            Local::<Value>::new(),
        );
        let getter_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185::to_fn(
                &AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185 { _empty: 0 },
            ),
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
        FunctionTemplate::SetAcceptAnyReceiver(Local::<FunctionTemplate>::op_arrow(&raw const getter_template), false);
        let setter_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_188::to_fn(
                &AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_188 { _empty: 0 },
            ),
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
        FunctionTemplate::SetAcceptAnyReceiver(Local::<FunctionTemplate>::op_arrow(&raw const setter_template), false);
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            None_,
        );
        let target_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let accessing_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"other".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const target_context))),
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, accessing_context);
        let _context_scope = rt::guard(context_scope);
        let no_access_str = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"no access".as_ptr(),
        );
        let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .get.call(other);} catch(e) {  m = e.message;};m".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<String_>::op_arrow(&raw const no_access_str) as *const Value,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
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
        result = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .set.call(other, 42);} catch(e) {  m = e.message;};m".as_ptr()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<String_>::op_arrow(&raw const no_access_str) as *const Value,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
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
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver::<AccessCheckTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<AccessCheckTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_1b38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AccessCheckTest_GetOwnPropertyDescriptor_Test>>(
                    TestFactoryImpl::<AccessCheckTest_GetOwnPropertyDescriptor_Test>::internal_new_3508c(),
                );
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
    pub unsafe fn __invoke(host: Local<Object>, type_: AccessType, data: Local<Value>) {
        Self::call(std::ptr::null::<Self>(), host, type_, data);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: AccessType, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, AccessType, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, host: Local<Object>, type_: AccessType, data: Local<Value>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185 {
    pub _empty: u8,
}

impl AccessCheckTest_GetOwnPropertyDescriptor_Test_TestBody_Lambda_185 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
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
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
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
        context: Local<Context>,
        script: *const i8,
    ) -> DirectHandle<JSFunction> {
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let getter = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            script,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsFunction(Local::<Value>::op_arrow(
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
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
        let r = Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(getter)),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSFunction_Tagged_HeapObject(
                    r.internal_op_deref_const_6bcd5().base,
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
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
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
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(r, SourceLocation::CurrentIfDebug())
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_254::to_fn(
                &AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_254 {
                    _empty: 0,
                },
            ),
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
        let setter_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_256::to_fn(
                &AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test_TestBody_Lambda_256 {
                    _empty: 0,
                },
            ),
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
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            None_,
        );
        let context1 = Context::New(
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
        let context2 = Context::New(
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
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            context1,
        ));
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context2))),
            context2,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"object_from_context1".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(object),
        )
        .Check();
        let getter = AccessRegressionTest::RetrieveFunctionFrom(
            this as *mut AccessRegressionTest,
            context2,
            c"Object.getOwnPropertyDescriptor(object_from_context1, 'property').get".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<NativeContext, NativeContext>(
                &raw mut gtest_ar,
                c"getter->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context1)".as_ptr(),
                &JSFunction::native_context(getter.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&raw const context1), false)
                    .internal_op_deref_const_6bcd5(),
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
        string::ctor_0(t_1.p(), c"AccessRegressionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_AccessRegressionTest(),
            SuiteApiResolver::<AccessRegressionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<AccessRegressionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_1d2b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test>,
                >(TestFactoryImpl::<
                    AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContext_Test,
                >::internal_new_46ef4());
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
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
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
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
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

/// Regression test for https://crbug.com/986063.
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
        // Regression test for https://crbug.com/986063.
    }

    pub unsafe fn TestBody(this: *mut Self) {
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

        let getter_template = FunctionTemplate::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_293::to_fn(&AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_293 { _empty: 0 }), Local::<Data>::new(), Local::<Signature>::new(), 0, constructor_behavior::kAllow, side_effect_type::kHasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        let setter_template = FunctionTemplate::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_295::to_fn(&AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_295 { _empty: 0 }), Local::<Data>::new(), Local::<Signature>::new(), 0, constructor_behavior::kAllow, side_effect_type::kHasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        let break_template = FunctionTemplate::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_297::to_fn(&AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test_TestBody_Lambda_297 { _empty: 0 }), Local::<Data>::new(), Local::<Signature>::new(), 0, constructor_behavior::kAllow, side_effect_type::kHasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0);
        let context1 = Context::New(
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
        let context2 = Context::New(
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
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"breakfn".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(break_template),
            None_,
        );
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"property".as_ptr(),
            )),
            getter_template,
            setter_template,
            None_,
        );
        let object1 = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            context1,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context1))),
                        context1,
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"object".as_ptr(),
                            ),
                        ),
                        Local::<Value>::new_T_373::<Object>(object1),
                    )
                    .v8_IsJust_const_90e4f(),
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
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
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
        let object2 = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            context2,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context2))),
                        context2,
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"object".as_ptr(),
                            ),
                        ),
                        Local::<Value>::new_T_373::<Object>(object2),
                    )
                    .v8_IsJust_const_90e4f(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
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
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context1);
            let _context_scope = rt::guard(context_scope);
            let iso = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ) as *mut crate::src::execution::isolate::Isolate;
            let break_fn = AccessRegressionTest::RetrieveFunctionFrom(
                this as *mut AccessRegressionTest,
                context1,
                c"object.breakfn".as_ptr(),
            );
            let mut id: i32 = 0;
            Debug::SetBreakpointForFunction(
                crate::src::execution::isolate::Isolate::debug(iso),
                internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
                    JSFunction::shared(break_fn.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    iso,
                ),
                DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(
                        crate::src::execution::isolate::Isolate::factory(iso) as *mut FactoryBase<Factory>,
                    ),
                ),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<NativeContext, NativeContext>(
                &raw mut gtest_ar,
                c"getter_c1->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context1)".as_ptr(),
                &JSFunction::native_context(getter_c1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&raw const context1), false)
                    .internal_op_deref_const_6bcd5(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<NativeContext, NativeContext>(
                &raw mut gtest_ar,
                c"getter_c2->native_context()".as_ptr(),
                c"*Utils::OpenDirectHandle(*context2)".as_ptr(),
                &JSFunction::native_context(getter_c2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&raw const context2), false)
                    .internal_op_deref_const_6bcd5(),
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
        string::ctor_0(t_1.p(), c"AccessRegressionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            GetTypeId_AccessRegressionTest(),
            SuiteApiResolver::<AccessRegressionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<AccessRegressionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                280,
            ),
            __Cr_unique_ptr_cfbb_ecfbb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test,
                    >,
                >(TestFactoryImpl::<
                    AccessRegressionTest_InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug_Test,
                >::internal_new_6b7b8());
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
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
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
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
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
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {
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

pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    NamedGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    ReturnValue::<Value>::Set_i32(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        *g_cross_context_int.p(),
    );
    intercepted::kYes
}

pub unsafe fn NamedSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    NamedSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn NamedSetter(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    if Value::IsInt32(Local::<Value>::op_arrow(&raw const value)) {
        *g_cross_context_int.p() = Int32::Value(Local::<Int32>::op_arrow(&MaybeLocal::<Int32>::ToLocalChecked(
            &mut Value::ToInt32(Local::<Value>::op_arrow(&raw const value), context),
        )));
    }
    intercepted::kYes
}

pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    NamedQuery(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedQuery(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Integer>::GetIsolate::<
        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        DontDelete as i32,
    );
    intercepted::kYes
}

pub unsafe fn NamedDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    NamedDeleter(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedDeleter(property: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    if !Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
        Local::<Name>::op_arrow(&raw const property) as *const Value,
        context,
        Local::<Value>::new_T_373::<String_>(v8_str(c"cross_context_int".as_ptr())),
    )) {
        return intercepted::kNo;
    }
    ReturnValue::<Boolean>::Set_bool(
        &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
        >(info),
        false,
    );
    intercepted::kYes
}

pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo<Array>) {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let names = Array::New(isolate, 1);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
        Local::<Array>::op_arrow(&raw const names) as *mut Object,
        context,
        0,
        Local::<Value>::new_T_373::<String_>(v8_str(c"cross_context_int".as_ptr())),
    ));
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        names,
    );
}

pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            *g_cross_context_int.p(),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedSetter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        if Value::IsInt32(Local::<Value>::op_arrow(&raw const value)) {
            *g_cross_context_int.p() = Int32::Value(Local::<Int32>::op_arrow(&MaybeLocal::<Int32>::ToLocalChecked(
                &mut Value::ToInt32(Local::<Value>::op_arrow(&raw const value), context),
            )));
        }
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedSetter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    IndexedSetter(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue::<Integer>::Set_i32(
            &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
            >(info),
            DontDelete as i32,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedDeleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    if index == 7 {
        ReturnValue::<Boolean>::Set_bool(
            &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
            >(info),
            false,
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo<Array>) {
    rt::check!(*g_expect_interceptor_call.p(), V8_Fatal, c"g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let names = Array::New(isolate, 1);
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
        Local::<Array>::op_arrow(&raw const names) as *mut Object,
        context,
        0,
        Local::<Value>::new_T_373::<String_>(v8_str_Isolate_ptr(isolate, c"7".as_ptr())),
    ));
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        names,
    );
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kFunctionTemplateTag: u16 = 24;

pub unsafe fn MethodGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    MethodGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn MethodGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let data = PropertyCallbackInfo::<Value>::DataV2::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)
    .v8_As_const_432_fa655::<External>();
    let function_template = External::Value(Local::<External>::op_arrow(&raw const data), kFunctionTemplateTag)
        as *mut Local<FunctionTemplate>;
    ReturnValue::<Value>::Set_T::<Function>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(function_template),
            context,
        )),
    );
    intercepted::kYes
}

pub unsafe fn MethodCallback(info: *const FunctionCallbackInfo<Value>) {
    ReturnValue::<Value>::Set_i32(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        8,
    );
}

pub unsafe fn NamedGetterThrowsException_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    NamedGetterThrowsException(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedGetterThrowsException(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    Isolate::ThrowException(
        isolate,
        Local::<Value>::new_T_373::<String_>(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())),
    );
    intercepted::kYes
}

pub unsafe fn NamedSetterThrowsException_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    NamedSetterThrowsException(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn NamedSetterThrowsException(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    Isolate::ThrowException(
        isolate,
        Local::<Value>::new_T_373::<String_>(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())),
    );
    intercepted::kYes
}

pub unsafe fn IndexedGetterThrowsException(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    Isolate::ThrowException(
        isolate,
        Local::<Value>::new_T_373::<String_>(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())),
    );
    intercepted::kYes
}

pub unsafe fn IndexedSetterThrowsException(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    Isolate::ThrowException(
        isolate,
        Local::<Value>::new_T_373::<String_>(v8_str_Isolate_ptr(isolate, c"exception".as_ptr())),
    );
    intercepted::kYes
}

pub unsafe fn IndexedSetterThrowsException_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    IndexedSetterThrowsException(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn GetCrossContextInt_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    GetCrossContextInt(rt::same_bytes(p0), p1)
}

pub unsafe fn GetCrossContextInt(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    rt::check!(!*g_expect_interceptor_call.p(), V8_Fatal, c"!g_expect_interceptor_call");
    ReturnValue::<Value>::Set_i32(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        *g_cross_context_int.p(),
    );
}

pub unsafe fn SetCrossContextInt_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    SetCrossContextInt(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn SetCrossContextInt(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) {
    rt::check!(!*g_expect_interceptor_call.p(), V8_Fatal, c"!g_expect_interceptor_call");
    let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    if Value::IsInt32(Local::<Value>::op_arrow(&raw const value)) {
        *g_cross_context_int.p() = Int32::Value(Local::<Int32>::op_arrow(&MaybeLocal::<Int32>::ToLocalChecked(
            &mut Value::ToInt32(Local::<Value>::op_arrow(&raw const value), context),
        )));
    }
}

pub unsafe fn Return42(property: Local<String_>, info: *const PropertyCallbackInfo<Value>) {
    ReturnValue::<Value>::Set_i32(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        42,
    );
}

pub unsafe fn Ctor(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(FunctionCallbackInfo::<Value>::IsConstructCall(info), V8_Fatal, c"info.IsConstructCall()");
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                Some(NamedSetter_plain),
                Some(NamedQuery_plain),
                Some(NamedDeleter_plain),
                Some(NamedEnumerator),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetter),
                Some(IndexedSetter_plain),
                Some(IndexedQuery),
                Some(IndexedDeleter),
                Some(IndexedEnumerator),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"cross_context_int".as_ptr(),
            )),
            Some(GetCrossContextInt_plain),
            Some(SetCrossContextInt_plain),
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let context0 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCanRunScriptInContext(this as *mut AccessCheckTest, context0);
        // Create another context.
        let context1 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCrossContextAccess(
            this as *mut AccessCheckTest,
            context1,
            Context::Global(Local::<Context>::op_arrow(&raw const context0)),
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
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver::<AccessCheckTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<AccessCheckTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_4476::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AccessCheckTest_AccessCheckWithInterceptor_Test>>(
                    TestFactoryImpl::<AccessCheckTest_AccessCheckWithInterceptor_Test>::internal_new_8a96a(),
                );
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
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global_template = FunctionTemplate::New(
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
            global_template,
        );
        let mut function_template = rt::room!(Local<FunctionTemplate>);
        function_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(MethodCallback),
            Local::<Data>::new_T_373::<External>(External::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const global_template),
            )),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(MethodGetter_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::new_T_373::<External>(External::New(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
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
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        let accessed_object = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const global_template)),
            MaybeLocal::<Value>::new(),
        ));
        let accessing_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(FunctionTemplate::InstanceTemplate(Local::<
                FunctionTemplate,
            >::op_arrow(
                &raw const global_template,
            ))),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const accessing_context))),
            accessing_context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"other".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(accessed_object),
        ));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, accessing_context);
        let _context_scope = rt::guard(context_scope);
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsInt32MatcherP_i32>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_35c2a(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsInt32MatcherP_i32>(IsInt32_i32(8)), c"RunJS(\"this.other.method()\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"this.other.method()".as_ptr()));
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
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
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
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver::<AccessCheckTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<AccessCheckTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                548,
            ),
            unique_ptr_faf7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test>,
                >(TestFactoryImpl::<
                    AccessCheckTest_CallFunctionWithRemoteContextReceiver_Test,
                >::internal_new_d1fc9());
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_TestBody_Lambda::to_fn(
                &AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test_TestBody_Lambda { _empty: 0 },
            ),
        );
        let global_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetterThrowsException_plain),
                Some(NamedSetterThrowsException_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetterThrowsException),
                Some(IndexedSetterThrowsException_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        // Create two contexts.
        let context0 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context1 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        AccessCheckTest::CheckCrossContextAccessWithException(
            this as *mut AccessCheckTest,
            context1,
            Context::Global(Local::<Context>::op_arrow(&raw const context0)),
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
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    584,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver::<AccessCheckTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                584,
            ),
            SuiteApiResolver::<AccessCheckTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                584,
            ),
            __Cr_unique_ptr_9b21_29b21::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test>,
                >(TestFactoryImpl::<
                    AccessCheckTest_AccessCheckWithExceptionThrowingInterceptor_Test,
                >::internal_new_14520());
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
    pub unsafe fn __invoke(target: Local<Object>, type_: AccessType, data: Local<Value>) {
        Self::call(std::ptr::null::<Self>(), target, type_, data);
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: AccessType, p2: usize) {
        Self::__invoke(rt::same_bytes(p0), p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, AccessType, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, target: Local<Object>, type_: AccessType, data: Local<Value>) {
        // This should never be called.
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                Some(NamedSetter_plain),
                Some(NamedQuery_plain),
                Some(NamedDeleter_plain),
                Some(NamedEnumerator),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetter),
                Some(IndexedSetter_plain),
                Some(IndexedQuery),
                Some(IndexedDeleter),
                Some(IndexedEnumerator),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"cross_context_int".as_ptr(),
            )),
            Some(GetCrossContextInt_plain),
            Some(SetCrossContextInt_plain),
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let global0 = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            global_template,
            MaybeLocal::<Value>::new(),
        ));
        // Create a real context.
        {
            let _other_scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let context1 = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::new(),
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
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let context2 = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(global0),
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
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let context3 = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCanRunScriptInContext(this as *mut AccessCheckTest, context3);
            // Turn the global object into a remote context, and try to access it.
            let context3_global = Context::Global(Local::<Context>::op_arrow(&raw const context3));
            Context::DetachGlobal(Local::<Context>::op_arrow(&raw const context3));
            let global3 = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                global_template,
                MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(context3_global),
            ));
            let context4 = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            AccessCheckTest::CheckCrossContextAccess(this as *mut AccessCheckTest, context4, global3);
            // Turn it back into a regular context.
            let context5 = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(global3),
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
        string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    605,
                );
                t_2.live()
            },
            GetTypeId_AccessCheckTest(),
            SuiteApiResolver::<AccessCheckTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                605,
            ),
            SuiteApiResolver::<AccessCheckTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                605,
            ),
            unique_ptr_345a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<AccessCheckTest_NewRemoteContext_Test>>(TestFactoryImpl::<
                        AccessCheckTest_NewRemoteContext_Test,
                    >::internal_new_02fad(
                    ));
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Ctor),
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
        let instance = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const tmpl));
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const instance),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                Some(NamedSetter_plain),
                Some(NamedQuery_plain),
                Some(NamedDeleter_plain),
                Some(NamedEnumerator),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                Some(IndexedGetter),
                Some(IndexedSetter_plain),
                Some(IndexedQuery),
                Some(IndexedDeleter),
                Some(IndexedEnumerator),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        let obj =
            MaybeLocal::<Object>::ToLocalChecked(&mut FunctionTemplate::NewRemoteInstance(
                Local::<FunctionTemplate>::op_arrow(&raw const tmpl),
            ));
        let context = Context::New(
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
        AccessCheckTest::CheckCrossContextAccess(this as *mut AccessCheckTest, context, obj);
    }
}

pub static AccessCheckTest_NewRemoteInstance_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AccessCheckTest_NewRemoteInstance_Test_test_info_() {
    *AccessCheckTest_NewRemoteInstance_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2c20);
            string::ctor_0(t_1.p(), c"AccessCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        662,
                    );
                    t_2.live()
                },
                GetTypeId_AccessCheckTest(),
                SuiteApiResolver::<AccessCheckTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                    662,
                ),
                SuiteApiResolver::<AccessCheckTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/access-check-unittest.cc".as_ptr(),
                    662,
                ),
                unique_ptr_2c20::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AccessCheckTest_NewRemoteInstance_Test>>(
                        TestFactoryImpl::<AccessCheckTest_NewRemoteInstance_Test>::internal_new_a7005(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AccessCheckTest_NewRemoteInstance_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessCheckTest::dtor(this as *mut AccessCheckTest); }
}
