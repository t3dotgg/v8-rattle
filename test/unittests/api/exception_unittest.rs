// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/exception-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::strcmp;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Primitive, String_, String__Utf8Value, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2edf_62edf, make_unique_T_712, unique_ptr_12af, unique_ptr_2da5, unique_ptr_4328, unique_ptr_5656,
    unique_ptr_81fc, unique_ptr_8e01, unique_ptr_f42f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
    strstr_i8_ptr_i8_ptr_f5909,
};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::V8_Fatal;
use crate::src::debug::debug_interface::GetFunctionDescription;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_mutrtcvoid_i8_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_APIExceptionTest, GetTypeId_TryCatchNestedTest,
};
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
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
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest),
    pub delete: unsafe fn(*mut APIExceptionTest),
    pub SetUp: unsafe fn(*mut APIExceptionTest),
    pub TearDown: unsafe fn(*mut APIExceptionTest),
    pub TestBody: unsafe fn(*mut APIExceptionTest),
    pub Setup: unsafe fn(*mut APIExceptionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_VTABLE: rt::Const<(rt::VTable<APIExceptionTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_vtable {
        destroy: APIExceptionTest::dtor,
        delete: |p0| unsafe {
            APIExceptionTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const APIExceptionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn CEvaluate(info: *const FunctionCallbackInfo<Value>) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS_Isolate_ptr_Local_String_(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut Value::ToString(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
            )),
        );
    }

    #[inline]
    pub unsafe fn CCatcher(info: *const FunctionCallbackInfo<Value>) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            ReturnValue::<Value>::Set_bool(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                false,
            );
            return;
        }
        let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
        );
        let _try_catch = rt::guard(try_catch);
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS_Isolate_ptr_Local_String_(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut Value::ToString(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
            )),
        );
        rt::check!(
            !TryCatch::HasCaught(try_catch) || result.IsEmpty(),
            V8_Fatal,
            c"!try_catch.HasCaught() || result.IsEmpty()"
        );
        ReturnValue::<Value>::Set_bool(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            TryCatch::HasCaught(try_catch),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExposeGc {
    pub was_exposed_: bool,
}

impl rt::Destroy for ScopedExposeGc {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExposeGc) { ScopedExposeGc::dtor(this) }
}

impl ScopedExposeGc {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { was_exposed_: (*v8_flags.p()).expose_gc.to_bool() };
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, (*this).was_exposed_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test),
    pub Setup: unsafe fn(
        *mut APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_vtable {
        destroy: APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            crate::src::execution::isolate::Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            ),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _expose_gc = rt::scoped(ScopedExposeGc::new());
        let mut weak_context = Persistent::<Context>::new();
        let _weak_context = rt::guard(&raw mut weak_context);
        {
            let _handle_scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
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
            PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut weak_context.base,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const context,
            );
            PersistentBase::<Context>::SetWeak(&raw mut weak_context.base);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            Isolate::ThrowException(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
        Isolate::RequestGarbageCollectionForTesting(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Isolate::kFullGarbageCollection,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak_context.base.base.IsEmpty()),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_context.IsEmpty()".as_ptr(),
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
}

pub static APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_test_info_() {
    *APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_81fc);
        string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExceptionMessageDoesNotKeepContextAlive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_APIExceptionTest(),
            SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_81fc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test>,
                >(TestFactoryImpl::<
                    APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test,
                >::internal_new_b5760());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTest_ExceptionMessageDoesNotKeepContextAlive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchCustomException_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchCustomException_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_TryCatchCustomException_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_TryCatchCustomException_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_TryCatchCustomException_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_TryCatchCustomException_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_TryCatchCustomException_Test),
    pub Setup: unsafe fn(*mut APIExceptionTest_TryCatchCustomException_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_TryCatchCustomException_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_TryCatchCustomException_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_TryCatchCustomException_Test_vtable {
        destroy: APIExceptionTest_TryCatchCustomException_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_TryCatchCustomException_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_TryCatchCustomException_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_TryCatchCustomException_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_TryCatchCustomException_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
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
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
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
            c"function CustomError() { this.a = 'b'; }(function f() { throw new CustomError(); })();".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                    Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                        &mut Object::Get_Local_Context_Local_Value(
                            Local::<Object>::op_arrow(&MaybeLocal::<Object>::ToLocalChecked(&mut Value::ToObject(
                                Local::<Value>::op_arrow(&TryCatch::Exception(try_catch)),
                                context,
                            ))),
                            context,
                            Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<
                                WithIsolateMixin_TestWithPlatform,
                            >::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"a".as_ptr(),
                            )),
                        ),
                    )),
                    context,
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"b".as_ptr(),
                        ),
                    ),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"try_catch.Exception() ->ToObject(context) .ToLocalChecked() ->Get(context, NewString(\"a\")) .ToLocalChecked() ->Equals(context, NewString(\"b\")) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static APIExceptionTest_TryCatchCustomException_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_TryCatchCustomException_Test_test_info_() {
    *APIExceptionTest_TryCatchCustomException_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2da5);
        string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryCatchCustomException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_APIExceptionTest(),
            SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_2da5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<APIExceptionTest_TryCatchCustomException_Test>>(
                    TestFactoryImpl::<APIExceptionTest_TryCatchCustomException_Test>::internal_new_15019(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTest_TryCatchCustomException_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTest_vtable {
    pub destroy: unsafe fn(*mut TryCatchNestedTest),
    pub delete: unsafe fn(*mut TryCatchNestedTest),
    pub SetUp: unsafe fn(*mut TryCatchNestedTest),
    pub TearDown: unsafe fn(*mut TryCatchNestedTest),
    pub TestBody: unsafe fn(*mut TryCatchNestedTest),
    pub Setup: unsafe fn(*mut TryCatchNestedTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryCatchNestedTest_VTABLE: rt::Const<(rt::VTable<TryCatchNestedTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryCatchNestedTest_vtable {
            destroy: TryCatchNestedTest::dtor,
            delete: |p0| unsafe {
                TryCatchNestedTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TryCatchNestedTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const TryCatchNestedTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn TryCatchNested1Helper(this: *mut Self, depth: i32) {
        if depth > 0 {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            TryCatch::SetVerbose(try_catch, true);
            Self::TryCatchNested1Helper(this, depth.wrapping_sub(1));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            107,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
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
            TryCatch::ReThrow(try_catch);
        } else {
            Isolate::ThrowException(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"E1".as_ptr(),
                    ),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn TryCatchNested2Helper(this: *mut Self, depth: i32) {
        if depth > 0 {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            TryCatch::SetVerbose(try_catch, true);
            Self::TryCatchNested2Helper(this, depth.wrapping_sub(1));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            119,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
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
            TryCatch::ReThrow(try_catch);
        } else {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"throw 'E2';".as_ptr(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTest_TryCatchNested_Test {
    pub base: TryCatchNestedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchNestedTest_TryCatchNested_Test_vtable {
    pub destroy: unsafe fn(*mut TryCatchNestedTest_TryCatchNested_Test),
    pub delete: unsafe fn(*mut TryCatchNestedTest_TryCatchNested_Test),
    pub SetUp: unsafe fn(*mut TryCatchNestedTest_TryCatchNested_Test),
    pub TearDown: unsafe fn(*mut TryCatchNestedTest_TryCatchNested_Test),
    pub TestBody: unsafe fn(*mut TryCatchNestedTest_TryCatchNested_Test),
    pub Setup: unsafe fn(*mut TryCatchNestedTest_TryCatchNested_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TryCatchNestedTest_TryCatchNested_Test_VTABLE: rt::Const<(
    rt::VTable<TryCatchNestedTest_TryCatchNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryCatchNestedTest_TryCatchNested_Test_vtable {
        destroy: TryCatchNestedTest_TryCatchNested_Test::dtor,
        delete: |p0| unsafe {
            TryCatchNestedTest_TryCatchNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TryCatchNestedTest_TryCatchNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TryCatchNestedTest_TryCatchNested_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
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
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        {
            // Test nested try-catch with a native throw in the end.
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            TryCatchNestedTest::TryCatchNested1Helper(this as *mut TryCatchNestedTest, 5);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            136,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_5, String__Utf8Value);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"strcmp(*v8::String::Utf8Value(isolate(), try_catch.Exception()), \"E1\")".as_ptr(),
                        &0,
                        &strcmp(
                            String__Utf8Value::op_deref({
                                String__Utf8Value::ctor(
                                    t_5.p(),
                                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    ),
                                    TryCatch::Exception(try_catch),
                                );
                                t_5.live()
                            }),
                            c"E1".as_ptr(),
                        ),
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            139,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
        }
        {
            // Test nested try-catch with a JavaScript throw in the end.
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_2 = rt::guard(try_catch);
            TryCatchNestedTest::TryCatchNested2Helper(this as *mut TryCatchNestedTest, 5);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            146,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_13, String__Utf8Value);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"strcmp(*v8::String::Utf8Value(isolate(), try_catch.Exception()), \"E2\")".as_ptr(),
                        &0,
                        &strcmp(
                            String__Utf8Value::op_deref({
                                String__Utf8Value::ctor(
                                    t_13.p(),
                                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    ),
                                    TryCatch::Exception(try_catch),
                                );
                                t_13.live()
                            }),
                            c"E2".as_ptr(),
                        ),
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TryCatchNestedTest::ctor(this as *mut TryCatchNestedTest);
        *(this as *mut *const rt::Table) =
            &raw const TryCatchNestedTest_TryCatchNested_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TryCatchNestedTest_TryCatchNested_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TryCatchNestedTest_TryCatchNested_Test_test_info_() {
    *TryCatchNestedTest_TryCatchNested_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f42f);
            string::ctor_0(t_1.p(), c"TryCatchNestedTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryCatchNested".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TryCatchNestedTest(),
                SuiteApiResolver::<TryCatchNestedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                    127,
                ),
                SuiteApiResolver::<TryCatchNestedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                    127,
                ),
                unique_ptr_f42f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TryCatchNestedTest_TryCatchNested_Test>>(
                        TestFactoryImpl::<TryCatchNestedTest_TryCatchNested_Test>::internal_new_03e33(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TryCatchNestedTest_TryCatchNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TryCatchNestedTest::dtor(this as *mut TryCatchNestedTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test),
    pub Setup: unsafe fn(
        *mut APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_vtable {
        destroy: APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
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
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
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
            c"try { throw ''; } catch (e) {}".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!TryCatch::HasCaught(try_catch)),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.HasCaught()".as_ptr(),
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
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"try { throw ''; } finally {}".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
        TryCatch::Reset(try_catch);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"(function() {try { throw ''; } finally { return; }})()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!TryCatch::HasCaught(try_catch)),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.HasCaught()".as_ptr(),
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
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"(function()  { try { throw ''; } finally { throw 0; }})()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_test_info_() {
    *APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4328);
        string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryCatchFinallyUsingTryCatchHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_APIExceptionTest(),
            SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                153,
            ),
            unique_ptr_4328::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test>,
                >(TestFactoryImpl::<
                    APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test,
                >::internal_new_3b332());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTest_TryCatchFinallyUsingTryCatchHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryFinallyMessage_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryFinallyMessage_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_TryFinallyMessage_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_TryFinallyMessage_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_TryFinallyMessage_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_TryFinallyMessage_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_TryFinallyMessage_Test),
    pub Setup: unsafe fn(*mut APIExceptionTest_TryFinallyMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_TryFinallyMessage_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_TryFinallyMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_TryFinallyMessage_Test_vtable {
        destroy: APIExceptionTest_TryFinallyMessage_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_TryFinallyMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_TryFinallyMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_TryFinallyMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_TryFinallyMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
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
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        {
            // Test that the original error message is not lost if there is a
            // recursive call into Javascript is done in the finally block, e.g. to
            // initialize an IC. (crbug.com/129171)
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            // Trigger an IC initialization here.
            let trigger_ic: *const i8 = c"try {                      \n  throw new Error('test'); \n} finally {                \n  var x = 0;               \n  x++;                     \n}                          \n".as_ptr();
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                trigger_ic,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            192,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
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
            let message = TryCatch::Message(try_catch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!message.base.base.IsEmpty()),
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            194,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!message.IsEmpty()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"2".as_ptr(),
                    c"message->GetLineNumber(context).FromJust()".as_ptr(),
                    &2,
                    &Maybe::<i32>::v8_FromJust_d919d(&mut crate::include::v8_message::Message::GetLineNumber(
                        Local::<crate::include::v8_message::Message>::op_arrow(&raw const message),
                        context,
                    )),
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
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            195,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        {
            // Test that the original exception message is indeed overwritten if
            // a new error is thrown in the finally block.
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_2 = rt::guard(try_catch);
            // This is the new uncaught error.
            let throw_again: *const i8 = c"try {                       \n  throw new Error('test');  \n} finally {                 \n  var x = 0;                \n  x++;                      \n  throw new Error('again'); \n}                           \n".as_ptr();
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                throw_again,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            211,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            let message = TryCatch::Message(try_catch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!message.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_19, string);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            213,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_19.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!message.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_19.live()
                            }),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"6".as_ptr(),
                    c"message->GetLineNumber(context).FromJust()".as_ptr(),
                    &6,
                    &Maybe::<i32>::v8_FromJust_d919d(&mut crate::include::v8_message::Message::GetLineNumber(
                        Local::<crate::include::v8_message::Message>::op_arrow(&raw const message),
                        context,
                    )),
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
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            214,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_22.live(), a_21);
                    }
                }
            }
        }
    }
}

pub static APIExceptionTest_TryFinallyMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_TryFinallyMessage_Test_test_info_() {
    *APIExceptionTest_TryFinallyMessage_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_2edf_62edf);
            string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryFinallyMessage".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_APIExceptionTest(),
                SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                    175,
                ),
                SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                    175,
                ),
                __Cr_unique_ptr_2edf_62edf::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<APIExceptionTest_TryFinallyMessage_Test>>(
                        TestFactoryImpl::<APIExceptionTest_TryFinallyMessage_Test>::internal_new_c084b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl APIExceptionTest_TryFinallyMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}

/// Test that a try-finally block doesn't shadow a try-catch block
/// when setting up an external handler.
///
/// BUG(271): Some of the exception propagation does not work on the
/// ARM simulator because the simulator separates the C++ stack and the
/// JS stack.  This test therefore fails on the simulator.  The test is
/// not threaded to allow the threading tests to run on the simulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchInTryFinally_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchInTryFinally_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_TryCatchInTryFinally_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_TryCatchInTryFinally_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_TryCatchInTryFinally_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_TryCatchInTryFinally_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_TryCatchInTryFinally_Test),
    pub Setup: unsafe fn(*mut APIExceptionTest_TryCatchInTryFinally_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_TryCatchInTryFinally_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_TryCatchInTryFinally_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_TryCatchInTryFinally_Test_vtable {
        destroy: APIExceptionTest_TryCatchInTryFinally_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_TryCatchInTryFinally_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_TryCatchInTryFinally_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_TryCatchInTryFinally_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_TryCatchInTryFinally_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that a try-finally block doesn't shadow a try-catch block
        // when setting up an external handler.
        //
        // BUG(271): Some of the exception propagation does not work on the
        // ARM simulator because the simulator separates the C++ stack and the
        // JS stack.  This test therefore fails on the simulator.  The test is
        // not threaded to allow the threading tests to run on the simulator.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let templ = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"CCatcher".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(APIExceptionTest::CCatcher),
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
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(templ),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"try {  try {    CCatcher('throw 7;');  } finally {  }} catch (e) {}".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsTrue(Local::<Value>::op_arrow(
                    &raw const result,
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsTrue()".as_ptr(),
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
}

pub static APIExceptionTest_TryCatchInTryFinally_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_TryCatchInTryFinally_Test_test_info_() {
    *APIExceptionTest_TryCatchInTryFinally_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12af);
        string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryCatchInTryFinally".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_APIExceptionTest(),
            SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_12af::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<APIExceptionTest_TryCatchInTryFinally_Test>>(
                    TestFactoryImpl::<APIExceptionTest_TryCatchInTryFinally_Test>::internal_new_b44d4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTest_TryCatchInTryFinally_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test),
    pub Setup: unsafe fn(
        *mut APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_vtable {
        destroy: APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let templ = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"CEvaluate".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(APIExceptionTest::CEvaluate),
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
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(templ),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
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
            c"try {  CEvaluate('throw 1;');} finally {}".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        256,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!TryCatch::Message(try_catch).base.base.IsEmpty()),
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
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.Message().IsEmpty()".as_ptr(),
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
        rt::local!(exception_value, String__Utf8Value);
        String__Utf8Value::ctor(
            exception_value,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TryCatch::Exception(try_catch),
        );
        let _exception_value = rt::guard(exception_value);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(*exception_value, \"1\")".as_ptr(),
                &0,
                &strcmp(String__Utf8Value::op_deref(exception_value), c"1".as_ptr()),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        TryCatch::Reset(try_catch);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"try {  CEvaluate('throw 1;');} finally {  throw 2;}".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!TryCatch::Message(try_catch).base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, string);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.Message().IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        rt::local!(finally_exception_value, String__Utf8Value);
        String__Utf8Value::ctor(
            finally_exception_value,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TryCatch::Exception(try_catch),
        );
        let _finally_exception_value = rt::guard(finally_exception_value);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strcmp(*finally_exception_value, \"2\")".as_ptr(),
                &0,
                &strcmp(String__Utf8Value::op_deref(finally_exception_value), c"2".as_ptr()),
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
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }
}

pub static APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_test_info_() {
    *APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e01);
        string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryCatchFinallyStoresMessageUsingTryCatchHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_APIExceptionTest(),
            SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_8e01::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test>,
                >(TestFactoryImpl::<
                    APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test,
                >::internal_new_6dea9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTest_TryCatchFinallyStoresMessageUsingTryCatchHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}

pub unsafe fn PrintStackCallback(info: *const FunctionCallbackInfo<Value>) {
    rt::local!(out, ostringstream);
    ostringstream::ctor(out);
    let _out = rt::guard(out);
    crate::include::v8_message::Message::PrintCurrentStackTrace(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        out as *mut ostream,
        None,
    );
    {
        rt::temp!(t_1, string);
        ReturnValue::<Value>::Set_T::<String_>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                string::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_1.p(), out);
                    t_1.live()
                }),
                new_string_type::kNormal,
                -1,
            )),
        );
    }
}

/// Regression test for https://crbug.com/575539921.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_HugeFunctionNameOverflow_Test {
    pub base: APIExceptionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct APIExceptionTest_HugeFunctionNameOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut APIExceptionTest_HugeFunctionNameOverflow_Test),
    pub delete: unsafe fn(*mut APIExceptionTest_HugeFunctionNameOverflow_Test),
    pub SetUp: unsafe fn(*mut APIExceptionTest_HugeFunctionNameOverflow_Test),
    pub TearDown: unsafe fn(*mut APIExceptionTest_HugeFunctionNameOverflow_Test),
    pub TestBody: unsafe fn(*mut APIExceptionTest_HugeFunctionNameOverflow_Test),
    pub Setup:
        unsafe fn(*mut APIExceptionTest_HugeFunctionNameOverflow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static APIExceptionTest_HugeFunctionNameOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<APIExceptionTest_HugeFunctionNameOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: APIExceptionTest_HugeFunctionNameOverflow_Test_vtable {
        destroy: APIExceptionTest_HugeFunctionNameOverflow_Test::dtor,
        delete: |p0| unsafe {
            APIExceptionTest_HugeFunctionNameOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: APIExceptionTest_HugeFunctionNameOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl APIExceptionTest_HugeFunctionNameOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        APIExceptionTest::ctor(this as *mut APIExceptionTest);
        *(this as *mut *const rt::Table) =
            &raw const APIExceptionTest_HugeFunctionNameOverflow_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://crbug.com/575539921.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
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
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Build a ConsString close to String::kMaxLength without flattening 512MB.
        let mut make_name = rt::room!(string);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"'a'.repeat(".as_ptr(), {
                to_string_i32(t_2.p(), String_::kMaxLength - 10);
                t_2.live()
            });
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut make_name, t_1.live(), c")".as_ptr());
        }
        let _make_name = rt::guard(&raw mut make_name);
        let huge_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            string::__Cr_c_str_const_e0295(&raw const make_name),
        )
        .v8_As_const_432_fa655::<String_>();
        // 1. Native/API JSFunction with an overflowing NativeCodeFunctionSourceString
        // ("function " + name + "() { [native code] }").
        let api_fn = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            context,
            Some(PrintStackCallback),
            Local::<Data>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ));
        Function::SetName(Local::<Function>::op_arrow(&raw const api_fn), huge_name);
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"apiFn".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Function>(api_fn),
        ));
        // Function.prototype.toString throws RangeError.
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
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"apiFn.toString()".as_ptr(),
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_6, string);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_5.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            304,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"apiFn.toString()\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_6.live()
                            }),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_10, string);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            305,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_10.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_10.live()
                            }),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        // Object::NoSideEffectsToMaybeString falls back to "[object Function]".
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_2 = rt::guard(try_catch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"Promise.prototype.then.call(apiFn)".as_ptr(),
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, string);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            311,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"Promise.prototype.then.call(apiFn)\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, string);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            312,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            rt::local!(msg, String__Utf8Value);
            String__Utf8Value::ctor(
                msg,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TryCatch::Exception(try_catch),
            );
            let _msg = rt::guard(msg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_i8_ptr(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"strstr(*msg, \"[object Function]\")".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(msg), c"[object Function]".as_ptr()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                            314,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        // v8::debug::GetFunctionDescription falls back without throwing inside
        // DisallowExceptionsDebugOnly.
        let desc = GetFunctionDescription(api_fn);
        rt::local!(desc_utf8, String__Utf8Value);
        String__Utf8Value::ctor(
            desc_utf8,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<Value>::new_T_373::<String_>(desc),
        );
        let _desc_utf8 = rt::guard(desc_utf8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"function () { [native code] }\"".as_ptr(),
                c"*desc_utf8".as_ptr(),
                c"function () { [native code] }".as_ptr(),
                String__Utf8Value::op_deref(desc_utf8),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // 2. User JSFunction in a Script whose ScriptOrigin name is huge_name, so
        // AppendEvalOrigin overflows String::kMaxLength without flattening huge_name.
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(huge_name),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                context,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"function evalFn(s) { return eval(s); }".as_ptr(),
                ),
                origin,
            ))),
            context,
        ));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"Error.prepareStackTrace = (e, frames) => frames;globalThis.frames = evalFn('new Error().stack');Error.prepareStackTrace = undefined;".as_ptr());
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_3 = rt::guard(try_catch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"frames[0].getEvalOrigin()".as_ptr(),
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            339,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"frames[0].getEvalOrigin()\").IsEmpty()".as_ptr(),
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
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_32, string);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            340,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_32.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_32.live()
                            }),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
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
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"frames[0].toString()".as_ptr(),
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_36, string);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            344,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_36.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"frames[0].toString()\").IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_36.live()
                            }),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_40, string);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            345,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_40.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_40.live()
                            }),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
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
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"Error.stackTraceLimit = 1; evalFn('new Error()').stack".as_ptr(),
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_44, string);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            351,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_44.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TryRunJS(\"Error.stackTraceLimit = 1; evalFn('new Error()').stack\") .IsEmpty()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_44.live()
                            }),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                    expected_result: true,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_45, Message);
                        rt::temp!(t_48, string);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            352,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_48.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_48.live()
                            }),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
                    }
                }
            }
        }
        // v8::Message::PrintCurrentStackTrace prints "<error>" for overflowing frames
        // without crashing or tripping DisallowExceptionsDebugOnly.
        let printed = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"evalFn('apiFn()')".as_ptr(),
        )
        .v8_As_const_432_fa655::<String_>();
        rt::local!(printed_utf8, String__Utf8Value);
        String__Utf8Value::ctor(
            printed_utf8,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<Value>::new_T_373::<String_>(printed),
        );
        let _printed_utf8 = rt::guard(printed_utf8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_i8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"strstr(*printed_utf8, \"<error>\")".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(printed_utf8), c"<error>".as_ptr()),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static APIExceptionTest_HugeFunctionNameOverflow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_APIExceptionTest_HugeFunctionNameOverflow_Test_test_info_() {
    *APIExceptionTest_HugeFunctionNameOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5656);
        string::ctor_0(t_1.p(), c"APIExceptionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HugeFunctionNameOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_APIExceptionTest(),
            SuiteApiResolver::<APIExceptionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<APIExceptionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/exception-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_5656::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<APIExceptionTest_HugeFunctionNameOverflow_Test>>(
                    TestFactoryImpl::<APIExceptionTest_HugeFunctionNameOverflow_Test>::internal_new_29a36(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl APIExceptionTest_HugeFunctionNameOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { APIExceptionTest::dtor(this as *mut APIExceptionTest); }
}
