// Copyright 2007-2008 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/parser/decls-unittest.cc

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, v8_Nothing_135_9b137};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, side_effect_type};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Boolean, Integer, Name, Number, Primitive, String_, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, constructor_behavior,
    intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_13a2_313a2, __Cr_unique_ptr_1fef_01fef, __Cr_unique_ptr_298b_d298b, __Cr_unique_ptr_bad1_9bad1,
    make_unique_T_712, unique_ptr_0b98, unique_ptr_0ba8, unique_ptr_0d77, unique_ptr_0fee, unique_ptr_1ab4,
    unique_ptr_32e8, unique_ptr_33e5, unique_ptr_4649, unique_ptr_48fa, unique_ptr_5b97, unique_ptr_6734,
    unique_ptr_7ccd, unique_ptr_8e98, unique_ptr_9f8c, unique_ptr_bfd0, unique_ptr_cd3d, unique_ptr_d68c,
    unique_ptr_d782, unique_ptr_dc1c,
};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::heap::heap_utils::{InvokeMemoryReducingMajorGCs, InvokeMinorGC};
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub type Expectations = u32;
pub const EXPECT_RESULT: Expectations = 0;
pub const EXPECT_EXCEPTION: Expectations = 1;
pub const EXPECT_ERROR: Expectations = 2;

/// A DeclarationContext holds a reference to a v8::Context and keeps
/// track of various declaration related counters to make it easier to
/// track if global declarations in the presence of interceptors behave
/// the right way.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationContext_vtable {
    pub destroy: unsafe fn(*mut DeclarationContext),
    pub delete: unsafe fn(*mut DeclarationContext),
    pub Get: unsafe fn(*mut DeclarationContext, usize) -> Local<Value>,
    pub Set: unsafe fn(*mut DeclarationContext, usize, usize) -> Maybe<bool>,
    pub Query: unsafe fn(*mut DeclarationContext, usize) -> Local<Integer>,
    pub PostInitializeContext: unsafe fn(*mut DeclarationContext, usize),
    pub GetHolder: unsafe fn(*mut DeclarationContext, usize) -> Local<ObjectTemplate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationContext {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub is_initialized_: bool,
    pub context_: Persistent<Context>,
    pub get_count_: i32,
    pub set_count_: i32,
    pub query_count_: i32,
}

impl rt::Destroy for DeclarationContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeclarationContext) { DeclarationContext::dtor(this) }
}

pub static DeclarationContext_VTABLE: rt::Const<(rt::VTable<DeclarationContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclarationContext_vtable {
            destroy: DeclarationContext::dtor,
            delete: |p0| unsafe {
                DeclarationContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Get: |p0, p1| unsafe { DeclarationContext::Get(p0, rt::same_bytes(p1)) },
            Set: |p0, p1, p2| unsafe { DeclarationContext::Set(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
            Query: |p0, p1| unsafe { DeclarationContext::Query(p0, rt::same_bytes(p1)) },
            PostInitializeContext: |p0, p1| unsafe {
                DeclarationContext::PostInitializeContext(p0, rt::same_bytes(p1))
            },
            GetHolder: |p0, p1| unsafe { DeclarationContext::GetHolder(p0, rt::same_bytes(p1)) },
        },
    },));

impl DeclarationContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const DeclarationContext_VTABLE.0.0.slots as *const rt::Table;
        if (*this).is_initialized_ {
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            let context =
                Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
            Context::Exit(Local::<Context>::op_arrow(&raw const context));
            PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        }
        Persistent::<Context>::dtor(&raw mut (*this).context_);
    }

    #[inline]
    pub unsafe fn get_count(this: *const Self) -> i32 { (*this).get_count_ }

    #[inline]
    pub unsafe fn set_count(this: *const Self) -> i32 { (*this).set_count_ }

    #[inline]
    pub unsafe fn query_count(this: *const Self) -> i32 { (*this).query_count_ }

    /// Perform optional initialization steps on the context after it has
    /// been created. Defaults to none but may be overwritten.
    #[inline]
    pub unsafe fn PostInitializeContext(this: *mut Self, context: Local<Context>) {}

    /// Get the holder for the interceptor. Default to the instance template
    /// but may be overwritten.
    #[inline]
    pub unsafe fn GetHolder(this: *mut Self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function))
    }

    pub unsafe fn HandleGet_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::HandleGet(rt::same_bytes(p0), p1)
    }

    pub unsafe fn HandleSet_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
        Self::HandleSet(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn HandleQuery_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        Self::HandleQuery(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const DeclarationContext_VTABLE.0.0.slots as *const rt::Table,
            isolate_: Isolate::GetCurrent(),
            is_initialized_: false,
            context_: Persistent::<Context>::new(),
            get_count_: 0,
            set_count_: 0,
            query_count_: 0,
        }
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kDeclarationContextTag: u16 = 27;

impl DeclarationContext {
    pub unsafe fn InitializeIfNeeded(this: *mut Self) {
        if (*this).is_initialized_ {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let function = FunctionTemplate::New(
            (*this).isolate_,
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
        let data = Local::<Value>::new_T_373::<External>(External::New(
            (*this).isolate_,
            this as *mut rt::c_void,
            kDeclarationContextTag,
        ));
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&((**(this as *const *const DeclarationContext_vtable)).GetHolder)(
                this,
                rt::same_bytes(function),
            )),
            &NamedPropertyHandlerConfiguration::new(
                Some(Self::HandleGet_plain),
                Some(Self::HandleSet_plain),
                Some(Self::HandleQuery_plain),
                None,
                None,
                Local::<Data>::new_T_373::<Value>(data),
                property_handler_flags::kNone,
            ),
        );
        let context = Context::New(
            (*this).isolate_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(FunctionTemplate::InstanceTemplate(Local::<
                FunctionTemplate,
            >::op_arrow(
                &raw const function
            ))),
            MaybeLocal::<Value>::v8_new_T_741_65e77(Local::<Value>::new()),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            (*this).isolate_,
            &raw const context,
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        (*this).is_initialized_ = true;
        // Reset counts. Bootstrapping might have called into the interceptor.
        (*this).get_count_ = 0;
        (*this).set_count_ = 0;
        (*this).query_count_ = 0;
        Self::PostInitializeContext(this, context);
    }

    pub unsafe fn Check(
        this: *mut Self,
        source: *const i8,
        get: i32,
        set: i32,
        query: i32,
        expectations: Expectations,
        value: Local<Value>,
    ) {
        Self::InitializeIfNeeded(this);
        // A retry after a GC may pollute the counts, so perform gc now
        // to avoid that.
        InvokeMinorGC(Self::i_isolate(this));
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(catcher, TryCatch);
        TryCatch::ctor(catcher, (*this).isolate_);
        let _catcher = rt::guard(catcher);
        TryCatch::SetVerbose(catcher, true);
        let context = Isolate::GetCurrentContext(Self::isolate(this));
        let mut script = Script::Compile(
            context,
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                Self::isolate(this),
                source,
                new_string_type::kNormal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        );
        if expectations == EXPECT_ERROR {
            rt::check!(script.IsEmpty(), V8_Fatal, c"script.IsEmpty()");
            return;
        }
        rt::check!(!script.IsEmpty(), V8_Fatal, c"!script.IsEmpty()");
        let mut result =
            Script::Run(Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&raw mut script)), context);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(get, Self::get_count(this));
        rt::check!(_cmp, V8_Fatal, c"get == get_count()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(set, Self::set_count(this));
        rt::check!(_cmp, V8_Fatal, c"set == set_count()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(query, Self::query_count(this));
        rt::check!(_cmp, V8_Fatal, c"query == query_count()");
        if expectations == EXPECT_RESULT {
            rt::check!(!TryCatch::HasCaught(catcher), V8_Fatal, c"!catcher.HasCaught()");
            if !value.base.base.IsEmpty() {
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<Value>::op_arrow(&raw const value),
                        context,
                        MaybeLocal::<Value>::ToLocalChecked(&raw mut result)
                    )),
                    V8_Fatal,
                    c"value->Equals(context, result.ToLocalChecked()).FromJust()"
                );
            }
        } else {
            rt::check!(expectations == EXPECT_EXCEPTION, V8_Fatal, c"expectations == EXPECT_EXCEPTION");
            rt::check!(TryCatch::HasCaught(catcher), V8_Fatal, c"catcher.HasCaught()");
            if !value.base.base.IsEmpty() {
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<Value>::op_arrow(&raw const value),
                        context,
                        TryCatch::Exception(catcher)
                    )),
                    V8_Fatal,
                    c"value->Equals(context, catcher.Exception()).FromJust()"
                );
            }
        }
        // Clean slate for the next test.
        InvokeMemoryReducingMajorGCs(Self::i_isolate(this));
    }

    /// The handlers are called as static functions that forward
    /// to the instance specific virtual methods.
    pub unsafe fn HandleGet(key: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        let context = Self::GetInstance(PropertyCallbackInfo::<Value>::DataV2::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        (*context).get_count_ = (*context).get_count_.wrapping_add(1);
        let result: Local<Value> = Self::Get(context, key);
        if !result.base.base.IsEmpty() {
            ReturnValue::<Value>::SetNonEmpty::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                result,
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    pub unsafe fn HandleSet(
        key: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        let context = Self::GetInstance(PropertyCallbackInfo::<Boolean>::DataV2::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info));
        (*context).set_count_ = (*context).set_count_.wrapping_add(1);
        let maybe_result: Maybe<bool> = Self::Set(context, key, value);
        let mut result = false;
        if Maybe::<bool>::v8_To_T_const_78c1d(&raw const maybe_result, &raw mut result) {
            if !result {
                ReturnValue::<Boolean>::SetFalse(&mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                >(info));
            }
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    pub unsafe fn HandleQuery(key: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        let context = Self::GetInstance(PropertyCallbackInfo::<Integer>::DataV2::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
        >(info));
        (*context).query_count_ = (*context).query_count_.wrapping_add(1);
        let result: Local<Integer> =
            ((**(context as *const *const DeclarationContext_vtable)).Query)(context, rt::same_bytes(key));
        if !result.base.base.IsEmpty() {
            ReturnValue::<Integer>::SetNonEmpty::<Integer>(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                result,
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    pub unsafe fn GetInstance(data: Local<Data>) -> *mut Self {
        let value = External::Value(
            Local::<External>::op_arrow(&Local::<External>::v8_Cast_T_416_d5435::<Data>(data)),
            kDeclarationContextTag,
        );
        value as *mut Self
    }

    pub unsafe fn Get(this: *mut Self, key: Local<Name>) -> Local<Value> { Local::<Value>::new() }

    pub unsafe fn Set(this: *mut Self, key: Local<Name>, value: Local<Value>) -> Maybe<bool> { v8_Nothing_135_9b137() }

    pub unsafe fn Query(this: *mut Self, key: Local<Name>) -> Local<Integer> { Local::<Integer>::new() }
}

/// Test global declaration of a property the interceptor doesn't know
/// about and doesn't handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Unknown_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Unknown_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_Unknown_Test),
    pub delete: unsafe fn(*mut DeclsTest_Unknown_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_Unknown_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_Unknown_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_Unknown_Test),
    pub Setup: unsafe fn(*mut DeclsTest_Unknown_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_Unknown_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_Unknown_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_Unknown_Test_vtable {
            destroy: DeclsTest_Unknown_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_Unknown_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_Unknown_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_Unknown_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const DeclsTest_Unknown_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test global declaration of a property the interceptor doesn't know
        // about and doesn't handle.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let mut context = DeclarationContext::new();
            let _context = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context,
                c"var x; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
        {
            let mut context = DeclarationContext::new();
            let _context_2 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context,
                c"var x = 0; x".as_ptr(),
                /* access */ 1,
                /* initialization */ 1,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
        }
        {
            let mut context = DeclarationContext::new();
            let _context_3 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context,
                c"function x() { }; x".as_ptr(),
                /* access */ 1,
                1,
                1,
                EXPECT_RESULT,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DeclsTest_Unknown_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_Unknown_Test_test_info_() {
    *DeclsTest_Unknown_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d77);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Unknown".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 246);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 246), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 246), unique_ptr_0d77::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_Unknown_Test>>(TestFactoryImpl::<DeclsTest_Unknown_Test>::internal_new_18d9a());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_Unknown_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentPropertyContext {
    pub base: DeclarationContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentPropertyContext_vtable {
    pub destroy: unsafe fn(*mut AbsentPropertyContext),
    pub delete: unsafe fn(*mut AbsentPropertyContext),
    pub Get: unsafe fn(*mut AbsentPropertyContext, usize) -> Local<Value>,
    pub Set: unsafe fn(*mut AbsentPropertyContext, usize, usize) -> Maybe<bool>,
    pub Query: unsafe fn(*mut AbsentPropertyContext, usize) -> Local<Integer>,
    pub PostInitializeContext: unsafe fn(*mut AbsentPropertyContext, usize),
    pub GetHolder: unsafe fn(*mut AbsentPropertyContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for AbsentPropertyContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbsentPropertyContext) { AbsentPropertyContext::dtor(this) }
}

pub static AbsentPropertyContext_VTABLE: rt::Const<(rt::VTable<AbsentPropertyContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AbsentPropertyContext_vtable {
            destroy: AbsentPropertyContext::dtor,
            delete: |p0| unsafe {
                AbsentPropertyContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Get: |p0, p1| unsafe { DeclarationContext::Get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            Set: |p0, p1, p2| unsafe {
                DeclarationContext::Set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Query: |p0, p1| unsafe { AbsentPropertyContext::Query(p0, rt::same_bytes(p1)) },
            PostInitializeContext: |p0, p1| unsafe {
                DeclarationContext::PostInitializeContext(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            GetHolder: |p0, p1| unsafe {
                DeclarationContext::GetHolder(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
        },
    },));

impl AbsentPropertyContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeclarationContext::new() };
        this.base.vptr = &raw const AbsentPropertyContext_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeclarationContext::dtor(this as *mut DeclarationContext); }

    #[inline]
    pub unsafe fn Query(this: *mut Self, key: Local<Name>) -> Local<Integer> { Local::<Integer>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Absent_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Absent_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_Absent_Test),
    pub delete: unsafe fn(*mut DeclsTest_Absent_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_Absent_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_Absent_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_Absent_Test),
    pub Setup: unsafe fn(*mut DeclsTest_Absent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_Absent_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_Absent_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_Absent_Test_vtable {
            destroy: DeclsTest_Absent_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_Absent_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_Absent_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_Absent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const DeclsTest_Absent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let mut context = AbsentPropertyContext::new();
            let _context = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context.base,
                c"var x; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
        {
            let mut context = AbsentPropertyContext::new();
            let _context_2 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context.base,
                c"var x = 0; x".as_ptr(),
                /* access */ 1,
                /* initialization */ 1,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
        }
        {
            let mut context = AbsentPropertyContext::new();
            let _context_3 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context.base,
                c"function x() { }; x".as_ptr(),
                /* access */ 1,
                1,
                1,
                EXPECT_RESULT,
                Local::<Value>::new(),
            );
        }
        {
            let mut context = AbsentPropertyContext::new();
            let _context_4 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context.base,
                c"if (false) { var x = 0 }; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
    }
}

pub static DeclsTest_Absent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_Absent_Test_test_info_() {
    *DeclsTest_Absent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_13a2_313a2);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Absent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 279);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 279), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 279), __Cr_unique_ptr_13a2_313a2::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_Absent_Test>>(TestFactoryImpl::<DeclsTest_Absent_Test>::internal_new_ed9f6());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_Absent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppearingPropertyContext_vtable {
    pub destroy: unsafe fn(*mut AppearingPropertyContext),
    pub delete: unsafe fn(*mut AppearingPropertyContext),
    pub Get: unsafe fn(*mut AppearingPropertyContext, usize) -> Local<Value>,
    pub Set: unsafe fn(*mut AppearingPropertyContext, usize, usize) -> Maybe<bool>,
    pub Query: unsafe fn(*mut AppearingPropertyContext, usize) -> Local<Integer>,
    pub PostInitializeContext: unsafe fn(*mut AppearingPropertyContext, usize),
    pub GetHolder: unsafe fn(*mut AppearingPropertyContext, usize) -> Local<ObjectTemplate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppearingPropertyContext {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub is_initialized_: bool,
    pub context_: Persistent<Context>,
    pub get_count_: i32,
    pub set_count_: i32,
    pub query_count_: i32,
    pub state_: AppearingPropertyContext_State,
}

impl rt::Destroy for AppearingPropertyContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut AppearingPropertyContext) { AppearingPropertyContext::dtor(this) }
}

pub static AppearingPropertyContext_VTABLE: rt::Const<(rt::VTable<AppearingPropertyContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AppearingPropertyContext_vtable {
            destroy: AppearingPropertyContext::dtor,
            delete: |p0| unsafe {
                AppearingPropertyContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Get: |p0, p1| unsafe { DeclarationContext::Get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            Set: |p0, p1, p2| unsafe {
                DeclarationContext::Set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Query: |p0, p1| unsafe { AppearingPropertyContext::Query(p0, rt::same_bytes(p1)) },
            PostInitializeContext: |p0, p1| unsafe {
                DeclarationContext::PostInitializeContext(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            GetHolder: |p0, p1| unsafe {
                DeclarationContext::GetHolder(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
        },
    },));

impl AppearingPropertyContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeclarationContext::dtor(this as *mut DeclarationContext); }
}

pub type AppearingPropertyContext_State = u32;
impl AppearingPropertyContext {
    pub const DECLARE: AppearingPropertyContext_State = 0;
    pub const INITIALIZE_IF_ASSIGN: AppearingPropertyContext_State = 1;
    pub const UNKNOWN: AppearingPropertyContext_State = 2;

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            isolate_: std::ptr::null_mut::<Isolate>(),
            is_initialized_: false,
            context_: rt::room!(Persistent<Context>),
            get_count_: 0,
            set_count_: 0,
            query_count_: 0,
            state_: 0,
        };
        *(&raw mut this as *mut DeclarationContext) = DeclarationContext::new();
        this.vptr = &raw const AppearingPropertyContext_VTABLE.0.0.slots as *const rt::Table;
        this.state_ = Self::DECLARE;
        this
    }

    #[inline]
    pub unsafe fn Query(this: *mut Self, key: Local<Name>) -> Local<Integer> {
        match (*this).state_ {
            Self::DECLARE => {
                // Force declaration by returning that the
                // property is absent.
                (*this).state_ = Self::INITIALIZE_IF_ASSIGN;
                return Local::<Integer>::new();
            }
            Self::INITIALIZE_IF_ASSIGN => {
                // Return that the property is present so we only get the
                // setter called when initializing with a value.
                (*this).state_ = Self::UNKNOWN;
                return Integer::New(DeclarationContext::isolate(this as *const DeclarationContext), None_ as i32);
            }
            _ => {
                rt::check!((*this).state_ == Self::UNKNOWN, V8_Fatal, c"state_ == UNKNOWN");
            }
        }
        // Do the lookup in the object.
        Local::<Integer>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Appearing_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Appearing_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_Appearing_Test),
    pub delete: unsafe fn(*mut DeclsTest_Appearing_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_Appearing_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_Appearing_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_Appearing_Test),
    pub Setup: unsafe fn(*mut DeclsTest_Appearing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_Appearing_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_Appearing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_Appearing_Test_vtable {
            destroy: DeclsTest_Appearing_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_Appearing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_Appearing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_Appearing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const DeclsTest_Appearing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let mut context = AppearingPropertyContext::new();
            let _context = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context as *mut DeclarationContext,
                c"var x; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
        {
            let mut context = AppearingPropertyContext::new();
            let _context_2 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context as *mut DeclarationContext,
                c"var x = 0; x".as_ptr(),
                /* access */ 1,
                /* initialization */ 1,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
        }
        {
            let mut context = AppearingPropertyContext::new();
            let _context_3 = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context as *mut DeclarationContext,
                c"function x() { }; x".as_ptr(),
                /* access */ 1,
                1,
                1,
                EXPECT_RESULT,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DeclsTest_Appearing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_Appearing_Test_test_info_() {
    *DeclsTest_Appearing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bfd0);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Appearing".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 343);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 343), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 343), unique_ptr_bfd0::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_Appearing_Test>>(TestFactoryImpl::<DeclsTest_Appearing_Test>::internal_new_7f634());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_Appearing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistsInPrototypeContext {
    pub base: DeclarationContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistsInPrototypeContext_vtable {
    pub destroy: unsafe fn(*mut ExistsInPrototypeContext),
    pub delete: unsafe fn(*mut ExistsInPrototypeContext),
    pub Get: unsafe fn(*mut ExistsInPrototypeContext, usize) -> Local<Value>,
    pub Set: unsafe fn(*mut ExistsInPrototypeContext, usize, usize) -> Maybe<bool>,
    pub Query: unsafe fn(*mut ExistsInPrototypeContext, usize) -> Local<Integer>,
    pub PostInitializeContext: unsafe fn(*mut ExistsInPrototypeContext, usize),
    pub GetHolder: unsafe fn(*mut ExistsInPrototypeContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for ExistsInPrototypeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExistsInPrototypeContext) { ExistsInPrototypeContext::dtor(this) }
}

pub static ExistsInPrototypeContext_VTABLE: rt::Const<(rt::VTable<ExistsInPrototypeContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExistsInPrototypeContext_vtable {
            destroy: ExistsInPrototypeContext::dtor,
            delete: |p0| unsafe {
                ExistsInPrototypeContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Get: |p0, p1| unsafe { DeclarationContext::Get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            Set: |p0, p1, p2| unsafe {
                DeclarationContext::Set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Query: |p0, p1| unsafe { ExistsInPrototypeContext::Query(p0, rt::same_bytes(p1)) },
            PostInitializeContext: |p0, p1| unsafe {
                DeclarationContext::PostInitializeContext(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            GetHolder: |p0, p1| unsafe { ExistsInPrototypeContext::GetHolder(p0, rt::same_bytes(p1)) },
        },
    },));

impl ExistsInPrototypeContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeclarationContext::dtor(this as *mut DeclarationContext); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let made_1 = DeclarationContext::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 44usize);
        (*this).base.vptr = &raw const ExistsInPrototypeContext_VTABLE.0.0.slots as *const rt::Table;
        DeclarationContext::InitializeIfNeeded(this as *mut DeclarationContext);
    }

    #[inline]
    pub unsafe fn Query(this: *mut Self, key: Local<Name>) -> Local<Integer> {
        // Let it seem that the property exists in the prototype object.
        Integer::New(DeclarationContext::isolate(this as *const DeclarationContext), None_ as i32)
    }

    /// Use the prototype as the holder for the interceptors.
    #[inline]
    pub unsafe fn GetHolder(this: *mut Self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_ExistsInPrototype_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_ExistsInPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_ExistsInPrototype_Test),
    pub delete: unsafe fn(*mut DeclsTest_ExistsInPrototype_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_ExistsInPrototype_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_ExistsInPrototype_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_ExistsInPrototype_Test),
    pub Setup: unsafe fn(*mut DeclsTest_ExistsInPrototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_ExistsInPrototype_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_ExistsInPrototype_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_ExistsInPrototype_Test_vtable {
            destroy: DeclsTest_ExistsInPrototype_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_ExistsInPrototype_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_ExistsInPrototype_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_ExistsInPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_ExistsInPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // Sanity check to make sure that the holder of the interceptor
        // really is the prototype object.
        {
            rt::local!(context, ExistsInPrototypeContext);
            ExistsInPrototypeContext::ctor(context);
            let _context = rt::guard(context);
            DeclarationContext::Check(
                context as *mut DeclarationContext,
                c"this.x = 87; this.x".as_ptr(),
                0,
                0,
                1,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    87,
                )),
            );
        }
        {
            rt::local!(context, ExistsInPrototypeContext);
            ExistsInPrototypeContext::ctor(context);
            let _context_2 = rt::guard(context);
            DeclarationContext::Check(
                context as *mut DeclarationContext,
                c"var x; x".as_ptr(),
                0,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
        {
            rt::local!(context, ExistsInPrototypeContext);
            ExistsInPrototypeContext::ctor(context);
            let _context_3 = rt::guard(context);
            DeclarationContext::Check(
                context as *mut DeclarationContext,
                c"var x = 0; x".as_ptr(),
                0,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
        }
    }
}

pub static DeclsTest_ExistsInPrototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_ExistsInPrototype_Test_test_info_() {
    *DeclsTest_ExistsInPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_48fa);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExistsInPrototype".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 385);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 385), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 385), unique_ptr_48fa::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_ExistsInPrototype_Test>>(TestFactoryImpl::<DeclsTest_ExistsInPrototype_Test>::internal_new_88ac5());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_ExistsInPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentInPrototypeContext {
    pub base: DeclarationContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentInPrototypeContext_vtable {
    pub destroy: unsafe fn(*mut AbsentInPrototypeContext),
    pub delete: unsafe fn(*mut AbsentInPrototypeContext),
    pub Get: unsafe fn(*mut AbsentInPrototypeContext, usize) -> Local<Value>,
    pub Set: unsafe fn(*mut AbsentInPrototypeContext, usize, usize) -> Maybe<bool>,
    pub Query: unsafe fn(*mut AbsentInPrototypeContext, usize) -> Local<Integer>,
    pub PostInitializeContext: unsafe fn(*mut AbsentInPrototypeContext, usize),
    pub GetHolder: unsafe fn(*mut AbsentInPrototypeContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for AbsentInPrototypeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbsentInPrototypeContext) { AbsentInPrototypeContext::dtor(this) }
}

pub static AbsentInPrototypeContext_VTABLE: rt::Const<(rt::VTable<AbsentInPrototypeContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AbsentInPrototypeContext_vtable {
            destroy: AbsentInPrototypeContext::dtor,
            delete: |p0| unsafe {
                AbsentInPrototypeContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Get: |p0, p1| unsafe { DeclarationContext::Get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            Set: |p0, p1, p2| unsafe {
                DeclarationContext::Set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Query: |p0, p1| unsafe { AbsentInPrototypeContext::Query(p0, rt::same_bytes(p1)) },
            PostInitializeContext: |p0, p1| unsafe {
                DeclarationContext::PostInitializeContext(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            GetHolder: |p0, p1| unsafe { AbsentInPrototypeContext::GetHolder(p0, rt::same_bytes(p1)) },
        },
    },));

impl AbsentInPrototypeContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeclarationContext::new() };
        this.base.vptr = &raw const AbsentInPrototypeContext_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeclarationContext::dtor(this as *mut DeclarationContext); }

    #[inline]
    pub unsafe fn Query(this: *mut Self, key: Local<Name>) -> Local<Integer> {
        // Let it seem that the property is absent in the prototype object.
        Local::<Integer>::new()
    }

    /// Use the prototype as the holder for the interceptors.
    #[inline]
    pub unsafe fn GetHolder(this: *mut Self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_AbsentInPrototype_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_AbsentInPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_AbsentInPrototype_Test),
    pub delete: unsafe fn(*mut DeclsTest_AbsentInPrototype_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_AbsentInPrototype_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_AbsentInPrototype_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_AbsentInPrototype_Test),
    pub Setup: unsafe fn(*mut DeclsTest_AbsentInPrototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_AbsentInPrototype_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_AbsentInPrototype_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_AbsentInPrototype_Test_vtable {
            destroy: DeclsTest_AbsentInPrototype_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_AbsentInPrototype_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_AbsentInPrototype_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_AbsentInPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_AbsentInPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let mut context = AbsentInPrototypeContext::new();
            let _context = rt::guard(&raw mut context);
            DeclarationContext::Check(
                &raw mut context.base,
                c"if (false) { var x = 0; }; x".as_ptr(),
                0,
                0,
                0,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
        }
    }
}

pub static DeclsTest_AbsentInPrototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_AbsentInPrototype_Test_test_info_() {
    *DeclsTest_AbsentInPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd3d);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"AbsentInPrototype".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 421);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 421), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 421), unique_ptr_cd3d::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_AbsentInPrototype_Test>>(TestFactoryImpl::<DeclsTest_AbsentInPrototype_Test>::internal_new_3bdac());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_AbsentInPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleContext {
    pub handle_scope_: HandleScope,
    pub context_: Local<Context>,
}

impl rt::Destroy for SimpleContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleContext) { SimpleContext::dtor(this) }
}

impl SimpleContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).handle_scope_ = HandleScope::new(Isolate::GetCurrent());
        (*this).context_ = Context::New(
            Isolate::GetCurrent(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const (*this).context_));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Context::Exit(Local::<Context>::op_arrow(&raw const (*this).context_));
        HandleScope::dtor(&raw mut (*this).handle_scope_);
    }

    #[inline]
    pub unsafe fn Check(this: *mut Self, source: *const i8, expectations: Expectations, value: Local<Value>) {
        let isolate = Isolate::GetCurrent();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(catcher, TryCatch);
        TryCatch::ctor(catcher, isolate);
        let _catcher = rt::guard(catcher);
        TryCatch::SetVerbose(catcher, true);
        let mut script = Script::Compile(
            (*this).context_,
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                source,
                new_string_type::kNormal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        );
        if expectations == EXPECT_ERROR {
            rt::check!(script.IsEmpty(), V8_Fatal, c"script.IsEmpty()");
            return;
        }
        rt::check!(!script.IsEmpty(), V8_Fatal, c"!script.IsEmpty()");
        let mut result = Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&raw mut script)),
            (*this).context_,
        );
        if expectations == EXPECT_RESULT {
            rt::check!(!TryCatch::HasCaught(catcher), V8_Fatal, c"!catcher.HasCaught()");
            if !value.base.base.IsEmpty() {
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<Value>::op_arrow(&raw const value),
                        (*this).context_,
                        MaybeLocal::<Value>::ToLocalChecked(&raw mut result)
                    )),
                    V8_Fatal,
                    c"value->Equals(context_, result.ToLocalChecked()).FromJust()"
                );
            }
        } else {
            rt::check!(expectations == EXPECT_EXCEPTION, V8_Fatal, c"expectations == EXPECT_EXCEPTION");
            rt::check!(TryCatch::HasCaught(catcher), V8_Fatal, c"catcher.HasCaught()");
            if !value.base.base.IsEmpty() {
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<Value>::op_arrow(&raw const value),
                        (*this).context_,
                        TryCatch::Exception(catcher)
                    )),
                    V8_Fatal,
                    c"value->Equals(context_, catcher.Exception()).FromJust()"
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferences_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferences_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptReferences_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptReferences_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptReferences_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptReferences_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptReferences_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptReferences_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptReferences_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptReferences_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptReferences_Test_vtable {
        destroy: DeclsTest_CrossScriptReferences_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptReferences_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptReferences_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptReferences_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptReferences_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"var x = 1; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"var x = 2; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    2,
                )),
            );
            SimpleContext::Check(
                context,
                c"x = 5; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
            SimpleContext::Check(
                context,
                c"var x = 6; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    6,
                )),
            );
            SimpleContext::Check(
                context,
                c"this.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    6,
                )),
            );
            SimpleContext::Check(
                context,
                c"function x() { return 7 }; x()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    7,
                )),
            );
        }
    }
}

pub static DeclsTest_CrossScriptReferences_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptReferences_Test_test_info_() {
    *DeclsTest_CrossScriptReferences_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc1c);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptReferences".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 474);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 474), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 474), unique_ptr_dc1c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptReferences_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptReferences_Test>::internal_new_b3dd3());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptReferences_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferences_Simple_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferences_Simple_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptReferences_Simple_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptReferences_Simple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptReferences_Simple_Test_vtable {
        destroy: DeclsTest_CrossScriptReferences_Simple_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptReferences_Simple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptReferences_Simple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptReferences_Simple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptReferences_Simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"let x = 1; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(context, c"let x = 5; x".as_ptr(), EXPECT_EXCEPTION, Local::<Value>::new());
        }
    }
}

pub static DeclsTest_CrossScriptReferences_Simple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptReferences_Simple_Test_test_info_() {
    *DeclsTest_CrossScriptReferences_Simple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ba8);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptReferences_Simple".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 489);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 489), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 489), unique_ptr_0ba8::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptReferences_Simple_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptReferences_Simple_Test>::internal_new_78a9a());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptReferences_Simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferences_Simple2_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferences_Simple2_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple2_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple2_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple2_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple2_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple2_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptReferences_Simple2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptReferences_Simple2_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptReferences_Simple2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptReferences_Simple2_Test_vtable {
        destroy: DeclsTest_CrossScriptReferences_Simple2_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptReferences_Simple2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptReferences_Simple2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptReferences_Simple2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptReferences_Simple2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        for k in 0..100i32 {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            let cond = k % 2 == 0;
            if cond {
                SimpleContext::Check(
                    context,
                    c"let x = 1; x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        1,
                    )),
                );
                SimpleContext::Check(
                    context,
                    c"let z = 4; z".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        4,
                    )),
                );
            } else {
                SimpleContext::Check(
                    context,
                    c"let z = 1; z".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        1,
                    )),
                );
                SimpleContext::Check(
                    context,
                    c"let x = 4; x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        4,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"let y = 2; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    if cond { 1 } else { 4 },
                )),
            );
        }
    }
}

pub static DeclsTest_CrossScriptReferences_Simple2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptReferences_Simple2_Test_test_info_() {
    *DeclsTest_CrossScriptReferences_Simple2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0fee);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptReferences_Simple2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 501);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 501), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 501), unique_ptr_0fee::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptReferences_Simple2_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptReferences_Simple2_Test>::internal_new_81935());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptReferences_Simple2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferencesHarmony_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferencesHarmony_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmony_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmony_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmony_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmony_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmony_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmony_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptReferencesHarmony_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptReferencesHarmony_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptReferencesHarmony_Test_vtable {
        destroy: DeclsTest_CrossScriptReferencesHarmony_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptReferencesHarmony_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptReferencesHarmony_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptReferencesHarmony_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptReferencesHarmony_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // Check that simple cross-script global scope access works.
        let mut decs: [*const i8; 9] = [
            c"'use strict'; var x = 1; x".as_ptr(),
            c"x".as_ptr(),
            c"'use strict'; function x() { return 1 }; x()".as_ptr(),
            c"x()".as_ptr(),
            c"'use strict'; let x = 1; x".as_ptr(),
            c"x".as_ptr(),
            c"'use strict'; const x = 1; x".as_ptr(),
            c"x".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        let mut i: i32 = 0;
        while !(*(&raw mut decs as *mut *const i8).offset(i as isize)).is_null() {
            {
                rt::local!(context, SimpleContext);
                SimpleContext::ctor(context);
                let _context = rt::guard(context);
                SimpleContext::Check(
                    context,
                    *(&raw mut decs as *mut *const i8).offset(i as isize),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        1,
                    )),
                );
                SimpleContext::Check(
                    context,
                    *(&raw mut decs as *mut *const i8).offset(i.wrapping_add(1) as isize),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        1,
                    )),
                );
            }
            i = i.wrapping_add(2);
        }
        // Check that cross-script global scope access works with late declarations.
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_2 = rt::guard(context);
            SimpleContext::Check(
                context,
                /* dynamic lookup */ c"function d0() { return x0 }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            SimpleContext::Check(
                context,
                c"this.x0 = -1;d0()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    -1,
                )),
            );
            SimpleContext::Check(context, c"'use strict';function f0() { let y = 10; return x0 + y }function g0() { let y = 10; return eval('x0 + y') }function h0() { let y = 10; return (1,eval)('x0') + y }x0 + f0() + g0() + h0()".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Number>(Number::New_i32(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 26)));
            SimpleContext::Check(context, c"'use strict';let x1 = 1;function f1() { let y = 10; return x1 + y }function g1() { let y = 10; return eval('x1 + y') }function h1() { let y = 10; return (1,eval)('x1') + y }function i1() {   let y = 10; return (typeof x2 === 'undefined' ? 0 : 2) + y}function j1() { let y = 10; return eval('x2 + y') }function k1() { let y = 10; return (1,eval)('x2') + y }function cl() {   let y = 10;   return {     f: function(){ return x1 + y },    g: function(){ return eval('x1 + y') },    h: function(){ return (1,eval)('x1') + y },    i: function(){      return (typeof x2 == 'undefined' ? 0 : 2) + y    },    j: function(){ return eval('x2 + y') },    k: function(){ return (1,eval)('x2') + y },  }}let o = cl();x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Number>(Number::New_i32(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 36)));
            SimpleContext::Check(
                context,
                c"x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    36,
                )),
            );
            SimpleContext::Check(
                context,
                c"o.f() + o.g() + o.h();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    33,
                )),
            );
            SimpleContext::Check(
                context,
                c"i1() + o.i();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    20,
                )),
            );
            SimpleContext::Check(context, c"'use strict';let x2 = 2;function f2() { let y = 20; return x2 + y }function g2() { let y = 20; return eval('x2 + y') }function h2() { let y = 20; return (1,eval)('x2') + y }function i2() { let y = 20; return x1 + y }function j2() { let y = 20; return eval('x1 + y') }function k2() { let y = 20; return (1,eval)('x1') + y }x2 + eval('x2') + (1,eval)('x2') + f2() + g2() + h2();".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Number>(Number::New_i32(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 72)));
            SimpleContext::Check(
                context,
                c"x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    36,
                )),
            );
            SimpleContext::Check(
                context,
                c"i1() + j1() + k1();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    36,
                )),
            );
            SimpleContext::Check(
                context,
                c"i2() + j2() + k2();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    63,
                )),
            );
            SimpleContext::Check(
                context,
                c"o.f() + o.g() + o.h();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    33,
                )),
            );
            SimpleContext::Check(
                context,
                c"o.i() + o.j() + o.k();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    36,
                )),
            );
            SimpleContext::Check(
                context,
                c"i1() + o.i();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    24,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let x0 = 100;x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    730,
                )),
            );
            SimpleContext::Check(
                context,
                c"x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    730,
                )),
            );
            SimpleContext::Check(
                context,
                c"delete this.x0;x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    730,
                )),
            );
            SimpleContext::Check(
                context,
                c"this.x1 = 666;x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    36,
                )),
            );
            SimpleContext::Check(
                context,
                c"delete this.x1;x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    36,
                )),
            );
        }
        // Check that caching does respect scopes.
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_3 = rt::guard(context);
            let script1: *const i8 = c"(function(){ return y1 })()".as_ptr();
            let script2: *const i8 = c"(function(){ return y2 })()".as_ptr();
            SimpleContext::Check(context, script1, EXPECT_EXCEPTION, Local::<Value>::new());
            SimpleContext::Check(
                context,
                c"this.y1 = 1; this.y2 = 2; 0;".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
            SimpleContext::Check(
                context,
                script1,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict'; let y1 = 3; 0;".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
            SimpleContext::Check(
                context,
                script1,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    3,
                )),
            );
            SimpleContext::Check(
                context,
                c"y1 = 4;".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    4,
                )),
            );
            SimpleContext::Check(
                context,
                script1,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    4,
                )),
            );
            SimpleContext::Check(
                context,
                script2,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    2,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict'; let y2 = 5; 0;".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
            SimpleContext::Check(
                context,
                script1,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    4,
                )),
            );
            SimpleContext::Check(
                context,
                script2,
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
        }
    }
}

pub static DeclsTest_CrossScriptReferencesHarmony_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptReferencesHarmony_Test_test_info_() {
    *DeclsTest_CrossScriptReferencesHarmony_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e98);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptReferencesHarmony".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 521);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 521), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 521), unique_ptr_8e98::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptReferencesHarmony_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptReferencesHarmony_Test>::internal_new_e413c());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptReferencesHarmony_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferencesHarmonyRegress_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptReferencesHarmonyRegress_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmonyRegress_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmonyRegress_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmonyRegress_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmonyRegress_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmonyRegress_Test),
    pub Setup:
        unsafe fn(*mut DeclsTest_CrossScriptReferencesHarmonyRegress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptReferencesHarmonyRegress_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptReferencesHarmonyRegress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptReferencesHarmonyRegress_Test_vtable {
        destroy: DeclsTest_CrossScriptReferencesHarmonyRegress_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptReferencesHarmonyRegress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptReferencesHarmonyRegress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptReferencesHarmonyRegress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptReferencesHarmonyRegress_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(context, SimpleContext);
        SimpleContext::ctor(context);
        let _context = rt::guard(context);
        SimpleContext::Check(
            context,
            c"'use strict';function i1() {   let y = 10; return (typeof x2 === 'undefined' ? 0 : 2) + y}i1();i1();"
                .as_ptr(),
            EXPECT_RESULT,
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                10,
            )),
        );
        SimpleContext::Check(
            context,
            c"'use strict';let x2 = 2; i1();".as_ptr(),
            EXPECT_RESULT,
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                12,
            )),
        );
    }
}

pub static DeclsTest_CrossScriptReferencesHarmonyRegress_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptReferencesHarmonyRegress_Test_test_info_() {
    *DeclsTest_CrossScriptReferencesHarmonyRegress_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ccd);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptReferencesHarmonyRegress".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 663);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 663), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 663), unique_ptr_7ccd::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptReferencesHarmonyRegress_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptReferencesHarmonyRegress_Test>::internal_new_4954c());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptReferencesHarmonyRegress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_GlobalLexicalOSR_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_GlobalLexicalOSR_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_GlobalLexicalOSR_Test),
    pub delete: unsafe fn(*mut DeclsTest_GlobalLexicalOSR_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_GlobalLexicalOSR_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_GlobalLexicalOSR_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_GlobalLexicalOSR_Test),
    pub Setup: unsafe fn(*mut DeclsTest_GlobalLexicalOSR_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_GlobalLexicalOSR_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_GlobalLexicalOSR_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_GlobalLexicalOSR_Test_vtable {
            destroy: DeclsTest_GlobalLexicalOSR_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_GlobalLexicalOSR_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_GlobalLexicalOSR_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_GlobalLexicalOSR_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_GlobalLexicalOSR_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(context, SimpleContext);
        SimpleContext::ctor(context);
        let _context = rt::guard(context);
        SimpleContext::Check(
            context,
            c"'use strict';let x = 1; x;".as_ptr(),
            EXPECT_RESULT,
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                1,
            )),
        );
        SimpleContext::Check(context, c"'use strict';let y = 2*x;++x;let z = 0;const limit = 100000;for (var i = 0; i < limit; ++i) {  z += x + y;}z;".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Number>(Number::New_i32(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 400000)));
    }
}

pub static DeclsTest_GlobalLexicalOSR_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_GlobalLexicalOSR_Test_test_info_() {
    *DeclsTest_GlobalLexicalOSR_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ab4);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"GlobalLexicalOSR".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 680);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 680), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 680), unique_ptr_1ab4::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_GlobalLexicalOSR_Test>>(TestFactoryImpl::<DeclsTest_GlobalLexicalOSR_Test>::internal_new_a471b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_GlobalLexicalOSR_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptConflicts_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptConflicts_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptConflicts_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptConflicts_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptConflicts_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptConflicts_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptConflicts_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptConflicts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptConflicts_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptConflicts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptConflicts_Test_vtable {
        destroy: DeclsTest_CrossScriptConflicts_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptConflicts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptConflicts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptConflicts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptConflicts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let mut firsts: [*const i8; 5] = [
            c"var x = 1; x".as_ptr(),
            c"function x() { return 1 }; x()".as_ptr(),
            c"let x = 1; x".as_ptr(),
            c"const x = 1; x".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        let mut seconds: [*const i8; 5] = [
            c"var x = 2; x".as_ptr(),
            c"function x() { return 2 }; x()".as_ptr(),
            c"let x = 2; x".as_ptr(),
            c"const x = 2; x".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        let mut i: i32 = 0;
        while !(*(&raw mut firsts as *mut *const i8).offset(i as isize)).is_null() {
            let mut j: i32 = 0;
            while !(*(&raw mut seconds as *mut *const i8).offset(j as isize)).is_null() {
                {
                    rt::local!(context, SimpleContext);
                    SimpleContext::ctor(context);
                    let _context = rt::guard(context);
                    SimpleContext::Check(
                        context,
                        *(&raw mut firsts as *mut *const i8).offset(i as isize),
                        EXPECT_RESULT,
                        Local::<Value>::new_T_373::<Number>(Number::New_i32(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            1,
                        )),
                    );
                    let success_case = i < 2 && j < 2;
                    let mut success_result = Local::<Value>::new();
                    if success_case {
                        success_result = Local::<Value>::new_T_373::<Number>(Number::New_i32(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            2,
                        ));
                    }
                    SimpleContext::Check(
                        context,
                        *(&raw mut seconds as *mut *const i8).offset(j as isize),
                        if success_case { EXPECT_RESULT } else { EXPECT_EXCEPTION },
                        success_result,
                    );
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static DeclsTest_CrossScriptConflicts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptConflicts_Test_test_info_() {
    *DeclsTest_CrossScriptConflicts_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_298b_d298b);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptConflicts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 703);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 703), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 703), __Cr_unique_ptr_298b_d298b::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptConflicts_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptConflicts_Test>::internal_new_a5bbf());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptConflicts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptDynamicLookup_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptDynamicLookup_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptDynamicLookup_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptDynamicLookup_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptDynamicLookup_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptDynamicLookup_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptDynamicLookup_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptDynamicLookup_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptDynamicLookup_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptDynamicLookup_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptDynamicLookup_Test_vtable {
        destroy: DeclsTest_CrossScriptDynamicLookup_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptDynamicLookup_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptDynamicLookup_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptDynamicLookup_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptDynamicLookup_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            let undefined_string = String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"undefined".as_ptr() as *const [i8; 10],
                new_string_type::kInternalized,
            );
            let number_string = String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"number".as_ptr() as *const [i8; 7],
                new_string_type::kInternalized,
            );
            SimpleContext::Check(context, c"function f(o) { with(o) { return x; } }function g(o) { with(o) { x = 15; } }function h(o) { with(o) { return typeof x; } }".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>))));
            SimpleContext::Check(
                context,
                c"h({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<String_>(undefined_string),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let x = 1;f({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';g({});0".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    0,
                )),
            );
            SimpleContext::Check(
                context,
                c"f({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            SimpleContext::Check(
                context,
                c"h({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<String_>(number_string),
            );
        }
    }
}

pub static DeclsTest_CrossScriptDynamicLookup_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptDynamicLookup_Test_test_info_() {
    *DeclsTest_CrossScriptDynamicLookup_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1fef_01fef);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptDynamicLookup".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 727);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 727), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 727), __Cr_unique_ptr_1fef_01fef::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptDynamicLookup_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptDynamicLookup_Test>::internal_new_c5172());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptDynamicLookup_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptGlobal_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptGlobal_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptGlobal_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptGlobal_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptGlobal_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptGlobal_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptGlobal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptGlobal_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_CrossScriptGlobal_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_CrossScriptGlobal_Test_vtable {
            destroy: DeclsTest_CrossScriptGlobal_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_CrossScriptGlobal_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_CrossScriptGlobal_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_CrossScriptGlobal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptGlobal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"var global = this;global.x = 255;x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    255,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let x = 1;global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    255,
                )),
            );
            SimpleContext::Check(
                context,
                c"global.x = 15; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"x = 221; global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            SimpleContext::Check(
                context,
                c"z = 15;function f() { return z; };for (var k = 0; k < 3; k++) { f(); }f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let z = 5; f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
            SimpleContext::Check(
                context,
                c"function f() { konst = 10; return konst; };f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';const konst = 255;f()".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DeclsTest_CrossScriptGlobal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptGlobal_Test_test_info_() {
    *DeclsTest_CrossScriptGlobal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0b98);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptGlobal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 757);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 757), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 757), unique_ptr_0b98::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptGlobal_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptGlobal_Test>::internal_new_55b33());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptStaticLookupUndeclared_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptStaticLookupUndeclared_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptStaticLookupUndeclared_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptStaticLookupUndeclared_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptStaticLookupUndeclared_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptStaticLookupUndeclared_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptStaticLookupUndeclared_Test),
    pub Setup:
        unsafe fn(*mut DeclsTest_CrossScriptStaticLookupUndeclared_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptStaticLookupUndeclared_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptStaticLookupUndeclared_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptStaticLookupUndeclared_Test_vtable {
        destroy: DeclsTest_CrossScriptStaticLookupUndeclared_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptStaticLookupUndeclared_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptStaticLookupUndeclared_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptStaticLookupUndeclared_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptStaticLookupUndeclared_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            let undefined_string = String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"undefined".as_ptr() as *const [i8; 10],
                new_string_type::kInternalized,
            );
            let number_string = String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"number".as_ptr() as *const [i8; 7],
                new_string_type::kInternalized,
            );
            SimpleContext::Check(
                context,
                c"function f(o) { return x; }function g(v) { x = v; }function h(o) { return typeof x; }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            SimpleContext::Check(
                context,
                c"h({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<String_>(undefined_string),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let x = 1;f({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';g(15);x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            SimpleContext::Check(
                context,
                c"h({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<String_>(number_string),
            );
            SimpleContext::Check(
                context,
                c"f({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            SimpleContext::Check(
                context,
                c"h({})".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<String_>(number_string),
            );
        }
    }
}

pub static DeclsTest_CrossScriptStaticLookupUndeclared_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptStaticLookupUndeclared_Test_test_info_() {
    *DeclsTest_CrossScriptStaticLookupUndeclared_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33e5);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptStaticLookupUndeclared".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 797);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 797), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 797), unique_ptr_33e5::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptStaticLookupUndeclared_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptStaticLookupUndeclared_Test>::internal_new_d5620());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptStaticLookupUndeclared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptLoadICs_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptLoadICs_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptLoadICs_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptLoadICs_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptLoadICs_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptLoadICs_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptLoadICs_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptLoadICs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptLoadICs_Test_VTABLE: rt::Const<
    (rt::VTable<DeclsTest_CrossScriptLoadICs_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptLoadICs_Test_vtable {
        destroy: DeclsTest_CrossScriptLoadICs_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptLoadICs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptLoadICs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptLoadICs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptLoadICs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(context, c"x = 15;function f() { return x; };function g() { return x; };%PrepareFunctionForOptimization(f);%PrepareFunctionForOptimization(g);f()".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Number>(Number::New_i32(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 15)));
            SimpleContext::Check(
                context,
                c"'use strict';let x = 5;f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"g()".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        5,
                    )),
                );
            }
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"f()".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        5,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(g); g()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f); f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
        }
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_2 = rt::guard(context);
            SimpleContext::Check(
                context,
                c"x = 15;function f() { return x; }%PrepareFunctionForOptimization(f);f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"f()".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        15,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f); f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    15,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let x = 5;%PrepareFunctionForOptimization(f);f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"f()".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        5,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f); f()".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    5,
                )),
            );
        }
    }
}

pub static DeclsTest_CrossScriptLoadICs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptLoadICs_Test_test_info_() {
    *DeclsTest_CrossScriptLoadICs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d68c);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptLoadICs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 828);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 828), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 828), unique_ptr_d68c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptLoadICs_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptLoadICs_Test>::internal_new_9a0cf());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptLoadICs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptStoreICs_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptStoreICs_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptStoreICs_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptStoreICs_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptStoreICs_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptStoreICs_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptStoreICs_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptStoreICs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptStoreICs_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptStoreICs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptStoreICs_Test_vtable {
        destroy: DeclsTest_CrossScriptStoreICs_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptStoreICs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptStoreICs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptStoreICs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptStoreICs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(context, c"var global = this;x = 15;function f(v) { x = v; };function g(v) { x = v; };%PrepareFunctionForOptimization(f);%PrepareFunctionForOptimization(g);f(10); x".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Number>(Number::New_i32(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 10)));
            SimpleContext::Check(
                context,
                c"'use strict';let x = 5;f(7); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    7,
                )),
            );
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"g(31); x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        31,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"f(32); x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        32,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(g); g(18); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    18,
                )),
            );
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f); f(33); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    33,
                )),
            );
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
        }
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_2 = rt::guard(context);
            SimpleContext::Check(
                context,
                c"var global = this;x = 15;function f(v) { x = v; };%PrepareFunctionForOptimization(f);f(10); x"
                    .as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    10,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"f(18); x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        18,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f); f(20); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    20,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict';let x = 5;f(8); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    8,
                )),
            );
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    20,
                )),
            );
            for _ in 0..3i32 {
                SimpleContext::Check(
                    context,
                    c"f(13); x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        13,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    20,
                )),
            );
            SimpleContext::Check(
                context,
                c"%PrepareFunctionForOptimization(f);%OptimizeFunctionOnNextCall(f); f(41); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    41,
                )),
            );
            SimpleContext::Check(
                context,
                c"global.x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    20,
                )),
            );
        }
    }
}

pub static DeclsTest_CrossScriptStoreICs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptStoreICs_Test_test_info_() {
    *DeclsTest_CrossScriptStoreICs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6734);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptStoreICs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 886);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 886), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 886), unique_ptr_6734::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptStoreICs_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptStoreICs_Test>::internal_new_da31b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptStoreICs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptAssignmentToConst_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_CrossScriptAssignmentToConst_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_CrossScriptAssignmentToConst_Test),
    pub delete: unsafe fn(*mut DeclsTest_CrossScriptAssignmentToConst_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_CrossScriptAssignmentToConst_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_CrossScriptAssignmentToConst_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_CrossScriptAssignmentToConst_Test),
    pub Setup: unsafe fn(*mut DeclsTest_CrossScriptAssignmentToConst_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_CrossScriptAssignmentToConst_Test_VTABLE: rt::Const<(
    rt::VTable<DeclsTest_CrossScriptAssignmentToConst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTest_CrossScriptAssignmentToConst_Test_vtable {
        destroy: DeclsTest_CrossScriptAssignmentToConst_Test::dtor,
        delete: |p0| unsafe {
            DeclsTest_CrossScriptAssignmentToConst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeclsTest_CrossScriptAssignmentToConst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeclsTest_CrossScriptAssignmentToConst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_CrossScriptAssignmentToConst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { x = 27; }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            SimpleContext::Check(
                context,
                c"'use strict';const x = 1; x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"%PrepareFunctionForOptimization(f);f();".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(context, c"f();".as_ptr(), EXPECT_EXCEPTION, Local::<Value>::new());
            SimpleContext::Check(
                context,
                c"x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f);f();".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
        }
    }
}

pub static DeclsTest_CrossScriptAssignmentToConst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_CrossScriptAssignmentToConst_Test_test_info_() {
    *DeclsTest_CrossScriptAssignmentToConst_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d782);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CrossScriptAssignmentToConst".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 955);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 955), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 955), unique_ptr_d782::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_CrossScriptAssignmentToConst_Test>>(TestFactoryImpl::<DeclsTest_CrossScriptAssignmentToConst_Test>::internal_new_7af8e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_CrossScriptAssignmentToConst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Regress425510_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Regress425510_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_Regress425510_Test),
    pub delete: unsafe fn(*mut DeclsTest_Regress425510_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_Regress425510_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_Regress425510_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_Regress425510_Test),
    pub Setup: unsafe fn(*mut DeclsTest_Regress425510_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_Regress425510_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_Regress425510_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_Regress425510_Test_vtable {
            destroy: DeclsTest_Regress425510_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_Regress425510_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_Regress425510_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_Regress425510_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const DeclsTest_Regress425510_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"'use strict'; o; const o = 10".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            for _ in 0..100i32 {
                SimpleContext::Check(context, c"o.prototype".as_ptr(), EXPECT_EXCEPTION, Local::<Value>::new());
            }
        }
    }
}

pub static DeclsTest_Regress425510_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_Regress425510_Test_test_info_() {
    *DeclsTest_Regress425510_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b97);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress425510".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 976);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 976), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 976), unique_ptr_5b97::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_Regress425510_Test>>(TestFactoryImpl::<DeclsTest_Regress425510_Test>::internal_new_15575());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_Regress425510_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Regress3941_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Regress3941_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_Regress3941_Test),
    pub delete: unsafe fn(*mut DeclsTest_Regress3941_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_Regress3941_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_Regress3941_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_Regress3941_Test),
    pub Setup: unsafe fn(*mut DeclsTest_Regress3941_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_Regress3941_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_Regress3941_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_Regress3941_Test_vtable {
            destroy: DeclsTest_Regress3941_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_Regress3941_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_Regress3941_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_Regress3941_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const DeclsTest_Regress3941_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { x = 1; }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            SimpleContext::Check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Train ICs.
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_2 = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { x = 1; }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::Check(
                    context,
                    c"f(); x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        1,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Optimize.
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_3 = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { x = 1; };%PrepareFunctionForOptimization(f);".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::Check(
                    context,
                    c"f(); x".as_ptr(),
                    EXPECT_RESULT,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        1,
                    )),
                );
            }
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f); f(); x".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    1,
                )),
            );
            SimpleContext::Check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DeclsTest_Regress3941_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_Regress3941_Test_test_info_() {
    *DeclsTest_Regress3941_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4649);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress3941".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 992);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 992), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 992), unique_ptr_4649::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_Regress3941_Test>>(TestFactoryImpl::<DeclsTest_Regress3941_Test>::internal_new_a4460());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_Regress3941_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Regress3941_Reads_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_Regress3941_Reads_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_Regress3941_Reads_Test),
    pub delete: unsafe fn(*mut DeclsTest_Regress3941_Reads_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_Regress3941_Reads_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_Regress3941_Reads_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_Regress3941_Reads_Test),
    pub Setup: unsafe fn(*mut DeclsTest_Regress3941_Reads_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_Regress3941_Reads_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_Regress3941_Reads_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_Regress3941_Reads_Test_vtable {
            destroy: DeclsTest_Regress3941_Reads_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_Regress3941_Reads_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_Regress3941_Reads_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_Regress3941_Reads_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_Regress3941_Reads_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { return x; }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            SimpleContext::Check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Train ICs.
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_2 = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { return x; }".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::Check(context, c"f()".as_ptr(), EXPECT_EXCEPTION, Local::<Value>::new());
            }
            SimpleContext::Check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Optimize.
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context_3 = rt::guard(context);
            SimpleContext::Check(
                context,
                c"function f() { return x; };%PrepareFunctionForOptimization(f);".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::Check(context, c"f()".as_ptr(), EXPECT_EXCEPTION, Local::<Value>::new());
            }
            SimpleContext::Check(
                context,
                c"%OptimizeFunctionOnNextCall(f);".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
            );
            SimpleContext::Check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DeclsTest_Regress3941_Reads_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_Regress3941_Reads_Test_test_info_() {
    *DeclsTest_Regress3941_Reads_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32e8);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress3941_Reads".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1032);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1032), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1032), unique_ptr_32e8::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_Regress3941_Reads_Test>>(TestFactoryImpl::<DeclsTest_Regress3941_Reads_Test>::internal_new_270f7());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_Regress3941_Reads_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_TestUsing_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_TestUsing_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_TestUsing_Test),
    pub delete: unsafe fn(*mut DeclsTest_TestUsing_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_TestUsing_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_TestUsing_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_TestUsing_Test),
    pub Setup: unsafe fn(*mut DeclsTest_TestUsing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_TestUsing_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_TestUsing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_TestUsing_Test_vtable {
            destroy: DeclsTest_TestUsing_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_TestUsing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_TestUsing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_TestUsing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const DeclsTest_TestUsing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(context, c"using x = 42;".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(context, c"{using await x = 1;}".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(context, c"{using \n x = 1;}".as_ptr(), EXPECT_EXCEPTION, Local::<Value>::new());
            SimpleContext::Check(context, c"{using {x} = {x:5};}".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(
                context,
                c"{for(using x in [1, 2, 3]){\n console.log(x);}}".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"{for(using {x} = {x:5}; x < 10 ; i++) {\n console.log(x);}}".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"{for(using\n x = 0; x < 10 ; x++) {\n console.log(x);}) {}}".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"{var using; \n using = 42;}".as_ptr(),
                EXPECT_RESULT,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    42,
                )),
            );
            SimpleContext::Check(context, c"let label = \"1\"; \n switch (label) { \n case 1: \n let y = 2; \nusing x = { \n      value: 1, \n       [Symbol.dispose]() { \n        return 42; \n      } \n    };  }".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(context, c"let label = \"1\"; \n switch (label) { \n case 1: {\n let y = 2; \nusing x = { \n      value: 1, \n       [Symbol.dispose]() { \n        return 42; \n      } \n    };  } }".as_ptr(), EXPECT_RESULT, Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>))));
        }
    }
}

pub static DeclsTest_TestUsing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_TestUsing_Test_test_info_() {
    *DeclsTest_TestUsing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f8c);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestUsing".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1072);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1072), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1072), unique_ptr_9f8c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_TestUsing_Test>>(TestFactoryImpl::<DeclsTest_TestUsing_Test>::internal_new_56404());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_TestUsing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_TestAwaitUsing_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTest_TestAwaitUsing_Test_vtable {
    pub destroy: unsafe fn(*mut DeclsTest_TestAwaitUsing_Test),
    pub delete: unsafe fn(*mut DeclsTest_TestAwaitUsing_Test),
    pub SetUp: unsafe fn(*mut DeclsTest_TestAwaitUsing_Test),
    pub TearDown: unsafe fn(*mut DeclsTest_TestAwaitUsing_Test),
    pub TestBody: unsafe fn(*mut DeclsTest_TestAwaitUsing_Test),
    pub Setup: unsafe fn(*mut DeclsTest_TestAwaitUsing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeclsTest_TestAwaitUsing_Test_VTABLE: rt::Const<(rt::VTable<DeclsTest_TestAwaitUsing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTest_TestAwaitUsing_Test_vtable {
            destroy: DeclsTest_TestAwaitUsing_Test::dtor,
            delete: |p0| unsafe {
                DeclsTest_TestAwaitUsing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeclsTest_TestAwaitUsing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeclsTest_TestAwaitUsing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeclsTest_TestAwaitUsing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            rt::local!(context, SimpleContext);
            SimpleContext::ctor(context);
            let _context = rt::guard(context);
            SimpleContext::Check(context, c"await using x = 42;".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(
                context,
                c"async function f() {await using = 1;} \n f();".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {await using await x = 1;} \n f();".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {await using {x} = {x:5};} \n f();".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {for(await using x in [1, 2, 3]){\n console.log(x);}} \n f();".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {for(await using {x} = {x:5}; x < 10 ; i++) {\n console.log(x);}} \n f();"
                    .as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {for(await \n using x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {for(await using \n x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(
                context,
                c"async function f() {for(await \n using \n x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();"
                    .as_ptr(),
                EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::Check(context, c"class staticBlockClass { \n  static { \n    await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n  } \n } ".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(context, c"async function f() { \n  class staticBlockClass { \n  static { \n    await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n  } \n  } } \n  f(); ".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::Check(context, c"async function f() {let label = \"1\"; \n switch (label){ \n case 1: \n let y = 2;\n await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n }} \n f();".as_ptr(), EXPECT_ERROR, Local::<Value>::new());
        }
    }
}

pub static DeclsTest_TestAwaitUsing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeclsTest_TestAwaitUsing_Test_test_info_() {
    *DeclsTest_TestAwaitUsing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bad1_9bad1);
        string::ctor_0(t_1.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TestAwaitUsing".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1110);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1110), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1110), __Cr_unique_ptr_bad1_9bad1::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeclsTest_TestAwaitUsing_Test>>(TestFactoryImpl::<DeclsTest_TestAwaitUsing_Test>::internal_new_8a6aa());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeclsTest_TestAwaitUsing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}
