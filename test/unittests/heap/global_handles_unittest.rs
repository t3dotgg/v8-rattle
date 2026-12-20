// Copyright 2013 the V8 project authors. All rights reserved.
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
// From test/unittests/heap/global-handles-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Eternal, Global, Persistent, PersistentBase};
use crate::include::v8_primitive::{Integer, Number};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase, op_eq};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6d95_a6d95, __Cr_unique_ptr_75fb_b75fb, __Cr_unique_ptr_ca79_aca79, __Cr_unique_ptr_d7e9_9d7e9,
    __Cr_unique_ptr_eb08_eeb08, make_unique_T_712, unique_ptr_06a7, unique_ptr_15d1, unique_ptr_2da6, unique_ptr_3438,
    unique_ptr_38a7, unique_ptr_3964, unique_ptr_3e92, unique_ptr_5ab4, unique_ptr_5f88, unique_ptr_6d20,
    unique_ptr_70ab, unique_ptr_758e, unique_ptr_8ef4, unique_ptr_a258, unique_ptr_b42b, unique_ptr_ba6c,
    unique_ptr_dab6,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_TracedReferenceWrapper_ptr;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpGTImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpGTImpl_usize_i32};
use crate::src::flags::flags::FlagValues;
use crate::src::handles::global_handles::{EternalHandles, GlobalHandles};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{IsHeapNumber, IsString};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GlobalHandlesTest;
use crate::test_::unittests::heap::heap_utils::{
    InYoungGeneration_Global_Object, InvokeMajorGC, InvokeMemoryReducingMajorGCs, InvokeMinorGC,
    IsNewObjectInCorrectGeneration_Global_Object, IsNewObjectInCorrectGeneration_TracedReference_Object, ManualGCScope,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceWrapper {
    pub handle: TracedReference<Object>,
}

impl TracedReferenceWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle: TracedReference::<Object>::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonRootingEmbedderRootsHandler {
    pub base: EmbedderRootsHandler,
    pub wrappers_: vector_TracedReferenceWrapper_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonRootingEmbedderRootsHandler_vtable {
    pub destroy: unsafe fn(*mut NonRootingEmbedderRootsHandler),
    pub delete: unsafe fn(*mut NonRootingEmbedderRootsHandler),
    pub ResetRoot: unsafe fn(*mut NonRootingEmbedderRootsHandler, *const TracedReference<Value>),
    pub TryResetRoot: unsafe fn(*mut NonRootingEmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

impl rt::Destroy for NonRootingEmbedderRootsHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NonRootingEmbedderRootsHandler) { NonRootingEmbedderRootsHandler::dtor(this) }
}

pub static NonRootingEmbedderRootsHandler_VTABLE: rt::Const<(rt::VTable<NonRootingEmbedderRootsHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonRootingEmbedderRootsHandler_vtable {
            destroy: NonRootingEmbedderRootsHandler::dtor,
            delete: |p0| unsafe {
                NonRootingEmbedderRootsHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ResetRoot: NonRootingEmbedderRootsHandler::ResetRoot,
            TryResetRoot: |p0, p1| unsafe { EmbedderRootsHandler::TryResetRoot(p0 as *mut EmbedderRootsHandler, p1) },
        },
    },));

impl NonRootingEmbedderRootsHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TracedReferenceWrapper_ptr::__Cr_dtor_6810b(&raw mut (*this).wrappers_);
        EmbedderRootsHandler::dtor(this as *mut EmbedderRootsHandler);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: EmbedderRootsHandler::new(), wrappers_: vector_TracedReferenceWrapper_ptr::new() };
        this.base.vptr = &raw const NonRootingEmbedderRootsHandler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ResetRoot(this: *mut Self, handle: *const TracedReference<Value>) {
        for wrapper in rt::values(
            vector_TracedReferenceWrapper_ptr::begin(&raw mut (*this).wrappers_).__i_,
            vector_TracedReferenceWrapper_ptr::end(&raw mut (*this).wrappers_).__i_,
        ) {
            if op_eq((*wrapper).handle.base.base, &raw const (*handle).base.base) {
                TracedReferenceBase::Reset(&raw mut (*wrapper).handle.base.base);
            }
        }
    }

    #[inline]
    pub unsafe fn Register(this: *mut Self, wrapper: *mut TracedReferenceWrapper) {
        vector_TracedReferenceWrapper_ptr::__Cr_push_back_T_7444b(&raw mut (*this).wrappers_, wrapper);
    }
}

pub unsafe fn SimpleCallback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    ReturnValue::<Value>::Set_T::<Number>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Number::New_i32(isolate, 0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagAndHandles {
    pub flag: bool,
    pub handle: Global<Object>,
    pub local: Local<Object>,
}

impl rt::Destroy for FlagAndHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagAndHandles) { FlagAndHandles::dtor(this) }
}

impl FlagAndHandles {
    #[inline]
    pub unsafe fn new() -> Self { Self { flag: false, handle: Global::<Object>::new(), local: Local::<Object>::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global::<Object>::dtor(&raw mut (*this).handle); }
}

pub unsafe fn ResetHandleAndSetFlag(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    PersistentBase::<Object>::Reset(
        &raw mut (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).handle.base,
    );
    (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).flag = true;
}

pub unsafe fn ConstructJSObject_FlagAndHandles(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut FlagAndHandles,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::New(isolate);
    rt::check!(!object.base.base.IsEmpty(), V8_Fatal, c"!object.IsEmpty()");
    PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
        &raw mut (*flag_and_persistent).handle.base,
        isolate,
        &raw const object,
    );
    rt::check!(!(*flag_and_persistent).handle.base.base.IsEmpty(), V8_Fatal, c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn ConstructJSObject_FlagAndHandles_plain(p0: *mut Isolate, p1: usize, p2: *mut FlagAndHandles) {
    ConstructJSObject_FlagAndHandles(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn ConstructJSObject_TracedReferenceWrapper(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut TracedReferenceWrapper,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::New(isolate);
    rt::check!(!object.base.base.IsEmpty(), V8_Fatal, c"!object.IsEmpty()");
    TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
        &raw mut (*flag_and_persistent).handle,
        isolate,
        &raw const object,
    );
    rt::check!(
        !(*flag_and_persistent).handle.base.base.base.IsEmpty(),
        V8_Fatal,
        c"!flag_and_persistent->handle.IsEmpty()"
    );
}

pub unsafe fn ConstructJSObject_TracedReferenceWrapper_plain(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReferenceWrapper,
) {
    ConstructJSObject_TracedReferenceWrapper(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn ConstructJSObject(isolate: *mut Isolate, global: *mut Global<Object>) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::New(isolate);
    rt::check!(!object.base.base.IsEmpty(), V8_Fatal, c"!object.IsEmpty()");
    Global::<Object>::op_assign(global, &mut rt::scoped(Global::<Object>::new_Isolate_ptr_T_367(isolate, object)).0);
    rt::check!(!(*global).base.base.IsEmpty(), V8_Fatal, c"!global->IsEmpty()");
}

pub unsafe fn ConstructJSObject_TracedReference_Object_ptr(
    isolate: *mut Isolate,
    handle: *mut TracedReference<Object>,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::New(isolate);
    rt::check!(!object.base.base.IsEmpty(), V8_Fatal, c"!object.IsEmpty()");
    {
        rt::local!(t_1, TracedReference<Object>);
        TracedReference::<Object>::ctor_Isolate_ptr(t_1, isolate, object);
        TracedReference::<Object>::v8_op_assign_T_fe425(handle, t_1);
    }
    rt::check!(!(*handle).base.base.base.IsEmpty(), V8_Fatal, c"!handle->IsEmpty()");
}

pub unsafe fn ConstructJSApiObject_FlagAndHandles(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut FlagAndHandles,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let fun = FunctionTemplate::New(
        isolate,
        Some(SimpleCallback),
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
    let object = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const fun),
            context,
        ))),
        context,
    ));
    rt::check!(!object.base.base.IsEmpty(), V8_Fatal, c"!object.IsEmpty()");
    PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
        &raw mut (*flag_and_persistent).handle.base,
        isolate,
        &raw const object,
    );
    rt::check!(!(*flag_and_persistent).handle.base.base.IsEmpty(), V8_Fatal, c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn ConstructJSApiObject_FlagAndHandles_plain(p0: *mut Isolate, p1: usize, p2: *mut FlagAndHandles) {
    ConstructJSApiObject_FlagAndHandles(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn ConstructJSApiObject_TracedReferenceWrapper(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut TracedReferenceWrapper,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let fun = FunctionTemplate::New(
        isolate,
        Some(SimpleCallback),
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
    let object = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const fun),
            context,
        ))),
        context,
    ));
    rt::check!(!object.base.base.IsEmpty(), V8_Fatal, c"!object.IsEmpty()");
    TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
        &raw mut (*flag_and_persistent).handle,
        isolate,
        &raw const object,
    );
    rt::check!(
        !(*flag_and_persistent).handle.base.base.base.IsEmpty(),
        V8_Fatal,
        c"!flag_and_persistent->handle.IsEmpty()"
    );
}

pub unsafe fn ConstructJSApiObject_TracedReferenceWrapper_plain(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReferenceWrapper,
) {
    ConstructJSApiObject_TracedReferenceWrapper(p0, rt::same_bytes(p1), p2)
}

pub type SurvivalMode = i32;
pub mod survival_mode {
    pub const kSurvives: i32 = 0;
    pub const kDies: i32 = 1;
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_9242c(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_f3a2a,
    gc_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_a8c0e,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_a8c0e::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_28369(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_ead88,
    gc_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_7c5dd,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_7c5dd::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_c6a64(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_384,
    gc_function: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_387,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_384::call(
        &raw const modifier_function,
        &raw mut fp,
    );
    GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_387::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_8809a(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_616c2,
    gc_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_e4dc7,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_e4dc7::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_743ae(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_431,
    gc_function: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_434,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_431::call(
        &raw const modifier_function,
        &raw mut fp,
    );
    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_434::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_26e86(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_2b84e,
    gc_function: internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_bc926,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_bc926::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_fa8f1(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_452,
    gc_function: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_455,
    survives: SurvivalMode,
) {
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, isolate as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::New(
        isolate,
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
    let mut fp = FlagAndHandles::new();
    let _fp = rt::guard(&raw mut fp);
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    rt::check!(
        IsNewObjectInCorrectGeneration_Global_Object(isolate, &raw const fp.handle),
        V8_Fatal,
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(ResetHandleAndSetFlag),
        weak_callback_type::kParameter,
    );
    fp.flag = false;
    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_452::call(
        &raw const modifier_function,
        &raw mut fp,
    );
    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_455::call(
        &raw const gc_function,
    );
    rt::check!(
        survives != survival_mode::kSurvives || !fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    rt::check!(
        survives != survival_mode::kDies || fp.flag,
        V8_Fatal,
        c"survives == SurvivalMode::kDies implies fp.flag"
    );
}

pub unsafe fn EmptyWeakCallback(data: *const WeakCallbackInfo<(), rt::c_void>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest),
    pub delete: unsafe fn(*mut GlobalHandlesTest),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest),
    pub Setup: unsafe fn(*mut GlobalHandlesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_VTABLE: rt::Const<(rt::VTable<GlobalHandlesTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalHandlesTest_vtable {
            destroy: GlobalHandlesTest::dtor,
            delete: |p0| unsafe {
                GlobalHandlesTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GlobalHandlesTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const GlobalHandlesTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn local_TracedReferenceTestWithScavenge_fn_Lambda_fn_Lambda_SurvivalMode_161_77d72(
        this: *mut Self,
        construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReferenceWrapper)>,
        modifier_function: GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_TestBody_Lambda,
        survives: SurvivalMode,
    ) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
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
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        let mut roots_handler = NonRootingEmbedderRootsHandler::new();
        let _roots_handler = rt::guard(&raw mut roots_handler);
        Isolate::SetEmbedderRootsHandler(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw mut roots_handler as *mut EmbedderRootsHandler,
        );
        let mut fp = make_unique_T_712::<TracedReferenceWrapper>(TracedReferenceWrapper::new());
        let _fp = rt::guard(&raw mut fp);
        NonRootingEmbedderRootsHandler::Register(&raw mut roots_handler, fp.get());
        rt::known(construct_function)(isolate, rt::same_bytes(context), fp.get());
        rt::check!(
            IsNewObjectInCorrectGeneration_TracedReference_Object(isolate, &raw const (*fp.op_arrow()).handle),
            V8_Fatal,
            c"IsNewObjectInCorrectGeneration(isolate, fp->handle)"
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        // Scavenge clear properly resets the original handle, so we can check the
        // handle directly here.
        rt::check!(
            survives != survival_mode::kSurvives || !(*fp.op_arrow()).handle.base.base.base.IsEmpty(),
            V8_Fatal,
            c"survives == SurvivalMode::kSurvives implies !fp->handle.IsEmpty()"
        );
        rt::check!(
            survives != survival_mode::kDies || (*fp.op_arrow()).handle.base.base.base.IsEmpty(),
            V8_Fatal,
            c"survives == SurvivalMode::kDies implies fp->handle.IsEmpty()"
        );
        Isolate::SetEmbedderRootsHandler(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<EmbedderRootsHandler>(),
        );
    }

    #[inline]
    pub unsafe fn local_TracedReferenceTestWithScavenge_fn_Lambda_fn_Lambda_SurvivalMode_161_61565(
        this: *mut Self,
        construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReferenceWrapper)>,
        modifier_function: GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_TestBody_Lambda,
        survives: SurvivalMode,
    ) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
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
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        let mut roots_handler = NonRootingEmbedderRootsHandler::new();
        let _roots_handler = rt::guard(&raw mut roots_handler);
        Isolate::SetEmbedderRootsHandler(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw mut roots_handler as *mut EmbedderRootsHandler,
        );
        let mut fp = make_unique_T_712::<TracedReferenceWrapper>(TracedReferenceWrapper::new());
        let _fp = rt::guard(&raw mut fp);
        NonRootingEmbedderRootsHandler::Register(&raw mut roots_handler, fp.get());
        rt::known(construct_function)(isolate, rt::same_bytes(context), fp.get());
        rt::check!(
            IsNewObjectInCorrectGeneration_TracedReference_Object(isolate, &raw const (*fp.op_arrow()).handle),
            V8_Fatal,
            c"IsNewObjectInCorrectGeneration(isolate, fp->handle)"
        );
        GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_TestBody_Lambda::call(
            &raw const modifier_function,
            fp.get(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        // Scavenge clear properly resets the original handle, so we can check the
        // handle directly here.
        rt::check!(
            survives != survival_mode::kSurvives || !(*fp.op_arrow()).handle.base.base.base.IsEmpty(),
            V8_Fatal,
            c"survives == SurvivalMode::kSurvives implies !fp->handle.IsEmpty()"
        );
        rt::check!(
            survives != survival_mode::kDies || (*fp.op_arrow()).handle.base.base.base.IsEmpty(),
            V8_Fatal,
            c"survives == SurvivalMode::kDies implies fp->handle.IsEmpty()"
        );
        Isolate::SetEmbedderRootsHandler(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<EmbedderRootsHandler>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_EternalHandles_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_EternalHandles_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_EternalHandles_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_EternalHandles_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_EternalHandles_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_EternalHandles_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_EternalHandles_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_EternalHandles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_EternalHandles_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_EternalHandles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_EternalHandles_Test_vtable {
        destroy: GlobalHandlesTest_EternalHandles_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_EternalHandles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_EternalHandles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_EternalHandles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_EternalHandles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let v8_isolate = isolate as *mut Isolate;
        let eternal_handles = crate::src::execution::isolate::Isolate::eternal_handles(isolate);
        // Create a number of handles that will not be on a block boundary
        let kArrayLength: i32 = 2048 - 1;
        rt::local!(indices, [i32; 2047]);
        rt::local!(eternals, [Eternal<Value>; 2047]);
        rt::construct_array(eternals as *mut Eternal<Value>, rt::len(eternals), |e_1| *e_1 = Eternal::<Value>::new());
        let _cmp = CmpEQImpl_i32_usize(0, EternalHandles::handles_count(eternal_handles));
        rt::check!(_cmp, V8_Fatal, c"0 == eternal_handles->handles_count()");
        for i in 0..kArrayLength {
            *(indices as *mut i32).offset(i as isize) = -1;
            let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let object = Object::New(v8_isolate);
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Object>::op_arrow(&raw const object),
                Isolate::GetCurrentContext(v8_isolate),
                i as u32,
                Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, i)),
            ));
            // Create with internal api
            EternalHandles::Create(
                eternal_handles,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const object), false)
                        .internal_op_deref_const_6bcd5()
                        .base
                        .base,
                ),
                (indices as *mut i32).offset(i as isize),
            );
            // Create with external api
            rt::check!(
                (*(eternals as *mut Eternal<Value>).offset(i as isize)).base.IsEmpty(),
                V8_Fatal,
                c"eternals[i].IsEmpty()"
            );
            Eternal::<Value>::Set::<Object>((eternals as *mut Eternal<Value>).offset(i as isize), v8_isolate, object);
            rt::check!(
                !(*(eternals as *mut Eternal<Value>).offset(i as isize)).base.IsEmpty(),
                V8_Fatal,
                c"!eternals[i].IsEmpty()"
            );
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                crate::src::execution::isolate::Isolate::heap(isolate),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            InvokeMemoryReducingMajorGCs(isolate);
        }
        for i in 0..kArrayLength {
            for j in 0..2i32 {
                let _scope_2 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
                let local: Local<Value> = if j == 0 {
                    // Test internal api
                    Utils::ToLocal_Handle_Object(EternalHandles::Get(
                        eternal_handles,
                        *(indices as *mut i32).offset(i as isize),
                    ))
                } else {
                    // Test external api
                    Eternal::<Value>::Get((eternals as *mut Eternal<Value>).offset(i as isize), v8_isolate)
                };
                let object = Local::<Object>::v8_Cast_T_416_d5435::<Value>(local);
                let value = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Object>::op_arrow(&raw const object),
                    Isolate::GetCurrentContext(v8_isolate),
                    i as u32,
                ));
                rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const value)), V8_Fatal, c"value->IsInt32()");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    i,
                    Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                        Local::<Value>::op_arrow(&raw const value),
                        Isolate::GetCurrentContext(v8_isolate),
                    )),
                );
                rt::check!(_cmp, V8_Fatal, c"i == value->Int32Value(v8_isolate->GetCurrentContext()).FromJust()");
            }
        }
        let _cmp = CmpEQImpl_i32_usize(2i32.wrapping_mul(kArrayLength), EternalHandles::handles_count(eternal_handles));
        rt::check!(_cmp, V8_Fatal, c"2 * kArrayLength == eternal_handles->handles_count()");
        // Create an eternal via the constructor
        {
            let _scope_3 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let object = Object::New(v8_isolate);
            rt::local!(eternal, Eternal<Object>);
            Eternal::<Object>::ctor(eternal, v8_isolate, object);
            rt::check!(!(*eternal).base.IsEmpty(), V8_Fatal, c"!eternal.IsEmpty()");
            rt::check!(
                Local::<Object>::op_eq::<Object>(&raw const object, &Eternal::<Object>::Get(eternal, v8_isolate)),
                V8_Fatal,
                c"object == eternal.Get(v8_isolate)"
            );
        }
        let _cmp = CmpEQImpl_i32_usize(
            2i32.wrapping_mul(kArrayLength).wrapping_add(1),
            EternalHandles::handles_count(eternal_handles),
        );
        rt::check!(_cmp, V8_Fatal, c"2 * kArrayLength + 1 == eternal_handles->handles_count()");
    }
}

pub static GlobalHandlesTest_EternalHandles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_EternalHandles_Test_test_info_() {
    *GlobalHandlesTest_EternalHandles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e92);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EternalHandles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_3e92::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_EternalHandles_Test>>(TestFactoryImpl::<
                        GlobalHandlesTest_EternalHandles_Test,
                    >::internal_new_293ce(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_EternalHandles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_StrongGlobalHandles_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_StrongGlobalHandles_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_StrongGlobalHandles_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_StrongGlobalHandles_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_StrongGlobalHandles_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_StrongGlobalHandles_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_StrongGlobalHandles_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_StrongGlobalHandles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_StrongGlobalHandles_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_StrongGlobalHandles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_StrongGlobalHandles_Test_vtable {
        destroy: GlobalHandlesTest_StrongGlobalHandles_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_StrongGlobalHandles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_StrongGlobalHandles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_StrongGlobalHandles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_StrongGlobalHandles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        let global_handles = crate::src::execution::isolate::Isolate::global_handles(isolate);
        let h1: Handle<crate::src::objects::objects::Object>;
        let h2: Handle<crate::src::objects::objects::Object>;
        let h3: Handle<crate::src::objects::objects::Object>;
        let h4: Handle<crate::src::objects::objects::Object>;
        {
            let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let i = DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_84c5b::<String_>(
                Factory::NewStringFromStaticChars::<5>(
                    factory,
                    c"fisk".as_ptr() as *const [i8; 5],
                    allocation_type::kYoung,
                ),
            );
            let u = DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_84c5b::<
                internal_Union_e13b5<Smi, HeapNumber>,
            >(FactoryBase::<Factory>::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                1.12344,
            ));
            h1 = GlobalHandles::Create_Tagged_Object(global_handles, i.internal_op_deref_const_1a7e3());
            h2 = GlobalHandles::Create_Tagged_Object(global_handles, u.internal_op_deref_const_1a7e3());
            h3 = GlobalHandles::Create_Tagged_Object(global_handles, i.internal_op_deref_const_1a7e3());
            h4 = GlobalHandles::Create_Tagged_Object(global_handles, u.internal_op_deref_const_1a7e3());
        }
        // After GC, objects should survive.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsString(h1.internal_op_deref_const_2e33d())),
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
                            __data_: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsString(*h1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsHeapNumber(h2.internal_op_deref_const_2e33d())),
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
                            __data_: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        287,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapNumber(*h2)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsString(h3.internal_op_deref_const_2e33d())),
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
                            __data_: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsString(*h3)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapNumber(h4.internal_op_deref_const_2e33d())),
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
                            __data_: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapNumber(*h4)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*h3".as_ptr(),
                c"*h1".as_ptr(),
                &h3.internal_op_deref_const_2e33d(),
                &h1.internal_op_deref_const_2e33d(),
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
                        c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        GlobalHandles::Destroy(h1.base.location());
        GlobalHandles::Destroy(h3.base.location());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*h4".as_ptr(),
                c"*h2".as_ptr(),
                &h4.internal_op_deref_const_2e33d(),
                &h2.internal_op_deref_const_2e33d(),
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
                        c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                        295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        GlobalHandles::Destroy(h2.base.location());
        GlobalHandles::Destroy(h4.base.location());
    }
}

pub static GlobalHandlesTest_StrongGlobalHandles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_StrongGlobalHandles_Test_test_info_() {
    *GlobalHandlesTest_StrongGlobalHandles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d7e9_9d7e9);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StrongGlobalHandles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                261,
            ),
            __Cr_unique_ptr_d7e9_9d7e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_StrongGlobalHandles_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_StrongGlobalHandles_Test>::internal_new_ba8c0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_StrongGlobalHandles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_PersistentBaseGetLocal_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_PersistentBaseGetLocal_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_PersistentBaseGetLocal_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_PersistentBaseGetLocal_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_PersistentBaseGetLocal_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_PersistentBaseGetLocal_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_PersistentBaseGetLocal_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_PersistentBaseGetLocal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_PersistentBaseGetLocal_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_PersistentBaseGetLocal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_PersistentBaseGetLocal_Test_vtable {
        destroy: GlobalHandlesTest_PersistentBaseGetLocal_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_PersistentBaseGetLocal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_PersistentBaseGetLocal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_PersistentBaseGetLocal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_PersistentBaseGetLocal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let o = Object::New(isolate);
        rt::check!(!o.base.base.IsEmpty(), V8_Fatal, c"!o.IsEmpty()");
        let mut p = Persistent::<Object>::new_Isolate_ptr(isolate, o);
        let _p = rt::guard(&raw mut p);
        rt::check!(
            Local::<Object>::op_eq::<Object>(&raw const o, &PersistentBase::<Object>::Get(&raw const p.base, isolate)),
            V8_Fatal,
            c"o == p.Get(isolate)"
        );
        rt::check!(
            Local::<Object>::op_eq::<Object>(
                &Local::<Object>::v8_New_Isolate_ptr_T_4951b(isolate, &raw const p.base),
                &PersistentBase::<Object>::Get(&raw const p.base, isolate)
            ),
            V8_Fatal,
            c"v8::Local<v8::Object>::New(isolate, p) == p.Get(isolate)"
        );
        let mut g = Global::<Object>::new_Isolate_ptr_T_367(isolate, o);
        let _g = rt::guard(&raw mut g);
        rt::check!(
            Local::<Object>::op_eq::<Object>(&raw const o, &PersistentBase::<Object>::Get(&raw const g.base, isolate)),
            V8_Fatal,
            c"o == g.Get(isolate)"
        );
        rt::check!(
            Local::<Object>::op_eq::<Object>(
                &Local::<Object>::v8_New_Isolate_ptr_T_4951b(isolate, &raw const g.base),
                &PersistentBase::<Object>::Get(&raw const g.base, isolate)
            ),
            V8_Fatal,
            c"v8::Local<v8::Object>::New(isolate, g) == g.Get(isolate)"
        );
    }
}

pub static GlobalHandlesTest_PersistentBaseGetLocal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_PersistentBaseGetLocal_Test_test_info_() {
    *GlobalHandlesTest_PersistentBaseGetLocal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_75fb_b75fb);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PersistentBaseGetLocal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                300,
            ),
            __Cr_unique_ptr_75fb_b75fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_PersistentBaseGetLocal_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_PersistentBaseGetLocal_Test>::internal_new_5f3ae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_PersistentBaseGetLocal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakPersistentSmi_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakPersistentSmi_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakPersistentSmi_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakPersistentSmi_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakPersistentSmi_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakPersistentSmi_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakPersistentSmi_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_WeakPersistentSmi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakPersistentSmi_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakPersistentSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakPersistentSmi_Test_vtable {
        destroy: GlobalHandlesTest_WeakPersistentSmi_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakPersistentSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakPersistentSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakPersistentSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakPersistentSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let n = Number::New_i32(isolate, 0);
        let mut g = Global::<Number>::new_Isolate_ptr_T_367(isolate, n);
        let _g = rt::guard(&raw mut g);
        // Should not crash.
        PersistentBase::<Number>::SetWeak_void_ptr(
            &raw mut g.base,
            std::ptr::null_mut::<rt::c_void>(),
            Some(EmptyWeakCallback),
            weak_callback_type::kParameter,
        );
    }
}

pub static GlobalHandlesTest_WeakPersistentSmi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakPersistentSmi_Test_test_info_() {
    *GlobalHandlesTest_WeakPersistentSmi_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_38a7);
            string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WeakPersistentSmi".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        315,
                    );
                    t_2.live()
                },
                GetTypeId_GlobalHandlesTest(),
                SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                    315,
                ),
                SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                    315,
                ),
                unique_ptr_38a7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_WeakPersistentSmi_Test>>(
                        TestFactoryImpl::<GlobalHandlesTest_WeakPersistentSmi_Test>::internal_new_b2b0d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GlobalHandlesTest_WeakPersistentSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_vtable {
        destroy: GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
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
        let mut g1 = Global::<Object>::new();
        let _g1 = rt::guard(&raw mut g1);
        let mut g2 = Global::<Object>::new();
        let _g2 = rt::guard(&raw mut g2);
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut g1.base,
                isolate,
                &Object::New(isolate),
            );
            PersistentBase::<Object>::SetWeak(&raw mut g1.base);
            PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut g2.base,
                isolate,
                &Object::New(isolate),
            );
            PersistentBase::<Object>::SetWeak(&raw mut g2.base);
        }
        rt::check!(!g1.base.base.IsEmpty(), V8_Fatal, c"!g1.IsEmpty()");
        rt::check!(!g2.base.base.IsEmpty(), V8_Fatal, c"!g2.IsEmpty()");
        InvokeMemoryReducingMajorGCs(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        rt::check!(g1.base.base.IsEmpty(), V8_Fatal, c"g1.IsEmpty()");
        rt::check!(g2.base.base.IsEmpty(), V8_Fatal, c"g2.IsEmpty()");
    }
}

pub static GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_test_info_() {
    *GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ab4);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhantomHandlesWithoutCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                327,
            ),
            unique_ptr_5ab4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test>::internal_new_d670f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_PhantomHandlesWithoutCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // We need to invoke GC without stack, otherwise the object may survive.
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
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_9242c(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Some(ConstructJSObject_FlagAndHandles_plain),
            internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_f3a2a {
                _empty: 0,
            },
            internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_a8c0e {
                this_: this,
            },
            survival_mode::kDies,
        );
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_test_info_() {
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3964);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSObjectDiesOnScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_3964::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test,
                >::internal_new_8942b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_a8c0e {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_f3a2a {
    pub _empty: u8,
}

impl internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnScavenge_Test_TestBody_Lambda_356_a8c0e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_vtable {
        destroy: GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        GlobalHandlesTest::local_TracedReferenceTestWithScavenge_fn_Lambda_fn_Lambda_SurvivalMode_161_77d72(
            this as *mut GlobalHandlesTest,
            Some(ConstructJSObject_TracedReferenceWrapper_plain),
            GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_TestBody_Lambda { _empty: 0 },
            survival_mode::kSurvives,
        );
    }
}

pub static GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_test_info_() {
    *GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2da6);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceToUnmodifiedJSObjectSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    360,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                360,
            ),
            unique_ptr_2da6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test,
                >::internal_new_bb82b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToUnmodifiedJSObjectSurvivesScavenge_Test_TestBody_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We need to invoke GC without stack, otherwise the object may survive.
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
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_28369(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Some(ConstructJSObject_FlagAndHandles_plain),
            internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_ead88 {
                _empty: 0,
            },
            internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_7c5dd {
                this_: this,
            },
            survival_mode::kDies,
        );
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_test_info_() {
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_758e);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                369,
            ),
            unique_ptr_758e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test,
                >::internal_new_54cd2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_7c5dd {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_ead88 {
    pub _empty: u8,
}

impl internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact_Test_TestBody_Lambda_376_7c5dd {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_c6a64(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Some(ConstructJSObject_FlagAndHandles_plain),
            GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_384 {
                this_: this,
            },
            GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_387 {
                this_: this,
            },
            survival_mode::kSurvives,
        );
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_test_info_() {
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_eb08_eeb08);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                381,
            ),
            __Cr_unique_ptr_eb08_eeb08::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test,
                    >,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test,
                >::internal_new_ff2ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_384 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test,
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_384 {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        (*fp).local = Local::<Object>::v8_New_Isolate_ptr_T_4951b(
            WithIsolateMixin_TestWithPlatform::v8_isolate((*this).this_ as *const WithIsolateMixin_TestWithPlatform),
            &raw const (*fp).handle.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_387 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test,
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_387 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // We need to invoke GC without stack, otherwise the object may survive.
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
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_8809a(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Some(ConstructJSApiObject_FlagAndHandles_plain),
            internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_616c2 {
                _empty: 0,
            },
            internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_e4dc7 {
                this_: this,
            },
            survival_mode::kDies,
        );
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_test_info_() {
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3438);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_3438::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test,
                >::internal_new_f3e2f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_e4dc7 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_616c2 {
    pub _empty: u8,
}

impl internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge_Test_TestBody_Lambda_399_e4dc7 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_vtable {
        destroy: GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let mut weakmap = Factory::NewJSWeakMap(crate::src::execution::isolate::Isolate::factory(isolate));
        GlobalHandlesTest::local_TracedReferenceTestWithScavenge_fn_Lambda_fn_Lambda_SurvivalMode_161_61565(
            this as *mut GlobalHandlesTest,
            Some(ConstructJSApiObject_TracedReferenceWrapper_plain),
            GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_TestBody_Lambda {
                this_: this,
                weakmap: &raw mut weakmap,
                isolate,
            },
            survival_mode::kSurvives,
        );
    }
}

pub static GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_test_info_() {
    *GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca79_aca79);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                404,
            ),
            __Cr_unique_ptr_ca79_aca79::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test,
                    >,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test,
                >::internal_new_91b3c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_TestBody_Lambda {
    pub this_: *mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test,
    pub weakmap: *mut Handle<JSWeakMap>,
    pub isolate: *mut crate::src::execution::isolate::Isolate,
}

impl GlobalHandlesTest_TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut TracedReferenceWrapper) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            (*this).this_ as *const WithIsolateMixin_TestWithPlatform,
        )));
        let key = Utils::OpenDirectHandle_Object_ptr(
            Local::<Object>::op_deref(&BasicTracedReference::<Object>::Get(
                &raw const (*fp).handle.base,
                WithIsolateMixin_TestWithPlatform::v8_isolate(
                    (*this).this_ as *const WithIsolateMixin_TestWithPlatform,
                ),
            )),
            false,
        );
        let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(23), (*this).isolate);
        let hash = crate::src::objects::objects::Object::GetOrCreateHash(
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            (*this).isolate,
        )
        .value();
        JSWeakCollection::Set(
            DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>(*(*this).weakmap),
            DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSReceiver>(key),
            DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<Smi>(smi),
            hash,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_743ae(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Some(ConstructJSApiObject_FlagAndHandles_plain),
            GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_431 {
                this_: this,
            },
            GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_434 {
                this_: this,
            },
            survival_mode::kSurvives,
        );
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_test_info_() {
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15d1);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_15d1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test,
                    >,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test,
                >::internal_new_3ad92());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_431 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test,
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_431 {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        (*fp).local = Local::<Object>::v8_New_Isolate_ptr_T_4951b(
            WithIsolateMixin_TestWithPlatform::v8_isolate((*this).this_ as *const WithIsolateMixin_TestWithPlatform),
            &raw const (*fp).handle.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_434 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test,
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle_Test_TestBody_Lambda_434 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We need to invoke GC without stack, otherwise the object may survive.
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
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_26e86(WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform), Some(ConstructJSApiObject_FlagAndHandles_plain), internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_2b84e { _empty: 0 }, internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_bc926 { this_: this }, survival_mode::kDies);
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_test_info_() {
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06a7);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    437,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                437,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                437,
            ),
            unique_ptr_06a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test,
                >::internal_new_6177c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_bc926
{
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_2b84e
{
    pub _empty: u8,
}

impl internal_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact_Test_TestBody_Lambda_444_bc926 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_vtable {
    pub destroy:
        unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test),
    pub TearDown:
        unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test),
    pub TestBody:
        unsafe fn(*mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_VTABLE: rt::Const<
    (rt::VTable<GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_vtable {
        destroy: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        local_WeakHandleTest_fn_Lambda_Lambda_Isolate_ptr_fn_Lambda_Lambda_SurvivalMode_136_fa8f1(WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform), Some(ConstructJSApiObject_FlagAndHandles_plain), GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_452 { this_: this }, GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_455 { this_: this }, survival_mode::kSurvives);
    }
}

pub static GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_test_info_()
{
    *GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70ab);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                449,
            ),
            unique_ptr_70ab::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test,
                    >,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test,
                >::internal_new_3335b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_452 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test,
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_452 {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        (*fp).local = Local::<Object>::v8_New_Isolate_ptr_T_4951b(
            WithIsolateMixin_TestWithPlatform::v8_isolate((*this).this_ as *const WithIsolateMixin_TestWithPlatform),
            &raw const (*fp).handle.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_455 {
    pub this_: *mut GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test,
}

impl GlobalHandlesTest_WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle_Test_TestBody_Lambda_455 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_vtable {
        destroy: GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let mut handle = TracedReference::<Object>::new();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // Create an API object which does not have the same map as constructor.
            let function_template = FunctionTemplate::New(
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
            let instance_t =
                FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function_template));
            Template::Set_Isolate_ptr(
                Local::<ObjectTemplate>::op_arrow(&raw const instance_t) as *mut Template,
                isolate,
                c"a".as_ptr(),
                Local::<Data>::new_T_373::<Number>(Number::New_i32(isolate, 10)),
                None_,
            );
            let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const function_template),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let i = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
                Local::<Function>::op_arrow(&raw const function),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(&raw mut handle, isolate, &raw const i);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(!handle.base.base.base.IsEmpty(), V8_Fatal, c"!handle.IsEmpty()");
    }
}

pub static GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_test_info_() {
    *GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f88);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    459,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                459,
            ),
            unique_ptr_5f88::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test,
                >::internal_new_cf23a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test),
    pub Setup: unsafe fn(
        *mut GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_vtable {
        destroy: GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let mut handle = TracedReference::<Object>::new();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // Create an API object which has elements.
            let function_template = FunctionTemplate::New(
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
            let instance_t =
                FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function_template));
            Template::Set_Isolate_ptr(
                Local::<ObjectTemplate>::op_arrow(&raw const instance_t) as *mut Template,
                isolate,
                c"1".as_ptr(),
                Local::<Data>::new_T_373::<Number>(Number::New_i32(isolate, 10)),
                None_,
            );
            Template::Set_Isolate_ptr(
                Local::<ObjectTemplate>::op_arrow(&raw const instance_t) as *mut Template,
                isolate,
                c"2".as_ptr(),
                Local::<Data>::new_T_373::<Number>(Number::New_i32(isolate, 10)),
                None_,
            );
            let function = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const function_template),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let i = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
                Local::<Function>::op_arrow(&raw const function),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(&raw mut handle, isolate, &raw const i);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(!handle.base.base.base.IsEmpty(), V8_Fatal, c"!handle.IsEmpty()");
    }
}

pub static GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_test_info_() {
    *GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a258);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_a258::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test>,
                >(TestFactoryImpl::<
                    GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test,
                >::internal_new_eaa01());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

pub unsafe fn ForceMinorGC2(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).flag = true;
    InvokeMinorGC(WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetIsolate(data)
        as *mut crate::src::execution::isolate::Isolate);
}

pub unsafe fn ForceMinorGC1(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    PersistentBase::<Object>::Reset(
        &raw mut (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).handle.base,
    );
    WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::SetSecondPassCallback(data, Some(ForceMinorGC2));
}

pub unsafe fn ForceMajorGC2(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).flag = true;
    InvokeMajorGC(WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetIsolate(data)
        as *mut crate::src::execution::isolate::Isolate);
}

pub unsafe fn ForceMajorGC1(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    PersistentBase::<Object>::Reset(
        &raw mut (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).handle.base,
    );
    WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::SetSecondPassCallback(data, Some(ForceMajorGC2));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_GCFromWeakCallbacks_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_GCFromWeakCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_GCFromWeakCallbacks_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_GCFromWeakCallbacks_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_GCFromWeakCallbacks_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_GCFromWeakCallbacks_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_GCFromWeakCallbacks_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_GCFromWeakCallbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_GCFromWeakCallbacks_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_GCFromWeakCallbacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_GCFromWeakCallbacks_Test_vtable {
        destroy: GlobalHandlesTest_GCFromWeakCallbacks_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_GCFromWeakCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_GCFromWeakCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_GCFromWeakCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_GCFromWeakCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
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
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        if FlagValues::single_generation.to_bool() {
            let mut fp = FlagAndHandles::new();
            let _fp = rt::guard(&raw mut fp);
            ConstructJSApiObject_FlagAndHandles(isolate, context, &raw mut fp);
            rt::check!(
                FlagValues::single_generation.to_bool()
                    || !InYoungGeneration_Global_Object(isolate, &raw const fp.handle),
                V8_Fatal,
                c"!v8_flags.single_generation implies !InYoungGeneration(isolate, fp.handle)"
            );
            fp.flag = false;
            PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
                &raw mut fp.handle.base,
                &raw mut fp,
                Some(ForceMajorGC1),
                weak_callback_type::kParameter,
            );
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
            );
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            );
            rt::check!(fp.flag, V8_Fatal, c"fp.flag");
            return;
        }
        let mut gc_forcing_callback: [Option<unsafe fn(*const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>)>;
            GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_kNumberOfGCTypes as usize] = [
            Some(ForceMinorGC1 as unsafe fn(*const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>)),
            Some(ForceMajorGC1 as unsafe fn(*const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>)),
        ];
        let mut invoke_gc = rt::room!(
            [__Cr_function_fn_d0930; GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_kNumberOfGCTypes as usize]
        );
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_f7d66(
            &raw mut invoke_gc as *mut __Cr_function_fn_d0930,
            GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556 { this_: this },
        );
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_300d4(
            (&raw mut invoke_gc as *mut __Cr_function_fn_d0930).add(1),
            GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557 { this_: this },
        );
        let _invoke_gc = rt::guard(&raw mut invoke_gc);
        for outer_gc in 0..GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_kNumberOfGCTypes {
            for inner_gc in 0..GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_kNumberOfGCTypes {
                let mut fp = FlagAndHandles::new();
                let _fp_2 = rt::guard(&raw mut fp);
                ConstructJSApiObject_FlagAndHandles(isolate, context, &raw mut fp);
                rt::check!(
                    InYoungGeneration_Global_Object(isolate, &raw const fp.handle),
                    V8_Fatal,
                    c"InYoungGeneration(isolate, fp.handle)"
                );
                fp.flag = false;
                PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
                    &raw mut fp.handle.base,
                    &raw mut fp,
                    *(&raw mut gc_forcing_callback
                        as *mut Option<unsafe fn(*const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>)>)
                        .offset(inner_gc as isize),
                    weak_callback_type::kParameter,
                );
                __Cr_function_fn_d0930::call(
                    (&raw mut invoke_gc as *mut __Cr_function_fn_d0930).offset(outer_gc as isize),
                );
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                );
                rt::check!(fp.flag, V8_Fatal, c"fp.flag");
            }
        }
    }
}

pub static GlobalHandlesTest_GCFromWeakCallbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_GCFromWeakCallbacks_Test_test_info_() {
    *GlobalHandlesTest_GCFromWeakCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d20);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCFromWeakCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_6d20::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_GCFromWeakCallbacks_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_GCFromWeakCallbacks_Test>::internal_new_e3f42(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_GCFromWeakCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

pub const GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_kNumberOfGCTypes: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556 {
    pub this_: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test,
}

impl GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557 {
    pub this_: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test,
}

impl GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

pub unsafe fn SecondPassCallback(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).flag = true;
}

pub unsafe fn FirstPassCallback(data: *const WeakCallbackInfo<FlagAndHandles, FlagAndHandles>) {
    PersistentBase::<Object>::Reset(
        &raw mut (*WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::GetParameter(data)).handle.base,
    );
    WeakCallbackInfo::<FlagAndHandles, FlagAndHandles>::SetSecondPassCallback(data, Some(SecondPassCallback));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_SecondPassPhantomCallbacks_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_SecondPassPhantomCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_SecondPassPhantomCallbacks_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_SecondPassPhantomCallbacks_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_SecondPassPhantomCallbacks_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_SecondPassPhantomCallbacks_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_SecondPassPhantomCallbacks_Test),
    pub Setup:
        unsafe fn(*mut GlobalHandlesTest_SecondPassPhantomCallbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_SecondPassPhantomCallbacks_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_SecondPassPhantomCallbacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_SecondPassPhantomCallbacks_Test_vtable {
        destroy: GlobalHandlesTest_SecondPassPhantomCallbacks_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_SecondPassPhantomCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_SecondPassPhantomCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_SecondPassPhantomCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_SecondPassPhantomCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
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
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        let mut fp = FlagAndHandles::new();
        let _fp = rt::guard(&raw mut fp);
        ConstructJSApiObject_FlagAndHandles(isolate, context, &raw mut fp);
        fp.flag = false;
        PersistentBase::<Object>::SetWeak_T::<FlagAndHandles>(
            &raw mut fp.handle.base,
            &raw mut fp,
            Some(FirstPassCallback),
            weak_callback_type::kParameter,
        );
        rt::check!(!fp.flag, V8_Fatal, c"!fp.flag");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(fp.flag, V8_Fatal, c"fp.flag");
    }
}

pub static GlobalHandlesTest_SecondPassPhantomCallbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_SecondPassPhantomCallbacks_Test_test_info_() {
    *GlobalHandlesTest_SecondPassPhantomCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b42b);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SecondPassPhantomCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    587,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                587,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                587,
            ),
            unique_ptr_b42b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_SecondPassPhantomCallbacks_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_SecondPassPhantomCallbacks_Test>::internal_new_bdd09(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_SecondPassPhantomCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_MoveStrongGlobal_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_MoveStrongGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_MoveStrongGlobal_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_MoveStrongGlobal_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_MoveStrongGlobal_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_MoveStrongGlobal_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_MoveStrongGlobal_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_MoveStrongGlobal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_MoveStrongGlobal_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_MoveStrongGlobal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_MoveStrongGlobal_Test_vtable {
        destroy: GlobalHandlesTest_MoveStrongGlobal_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_MoveStrongGlobal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_MoveStrongGlobal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_MoveStrongGlobal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_MoveStrongGlobal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()) as *mut Global<Object>, Global::<Object>::new());
        ConstructJSObject(isolate, global);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::local!(global2, Global<Object>);
        Global::<Object>::ctor(global2, global);
        let _global2 = rt::guard(global2);
        if !global.is_null() {
            Global::<Object>::dtor(global);
            rt::operator_delete(global as *mut rt::c_void);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

pub static GlobalHandlesTest_MoveStrongGlobal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_MoveStrongGlobal_Test_test_info_() {
    *GlobalHandlesTest_MoveStrongGlobal_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_dab6);
            string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MoveStrongGlobal".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        604,
                    );
                    t_2.live()
                },
                GetTypeId_GlobalHandlesTest(),
                SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                    604,
                ),
                SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                    604,
                ),
                unique_ptr_dab6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_MoveStrongGlobal_Test>>(
                        TestFactoryImpl::<GlobalHandlesTest_MoveStrongGlobal_Test>::internal_new_174a6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GlobalHandlesTest_MoveStrongGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_MoveWeakGlobal_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_MoveWeakGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_MoveWeakGlobal_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_MoveWeakGlobal_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_MoveWeakGlobal_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_MoveWeakGlobal_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_MoveWeakGlobal_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_MoveWeakGlobal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_MoveWeakGlobal_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_MoveWeakGlobal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_MoveWeakGlobal_Test_vtable {
        destroy: GlobalHandlesTest_MoveWeakGlobal_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_MoveWeakGlobal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_MoveWeakGlobal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_MoveWeakGlobal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_MoveWeakGlobal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()) as *mut Global<Object>, Global::<Object>::new());
        ConstructJSObject(isolate, global);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        PersistentBase::<Object>::SetWeak(global as *mut PersistentBase<Object>);
        rt::local!(global2, Global<Object>);
        Global::<Object>::ctor(global2, global);
        let _global2 = rt::guard(global2);
        if !global.is_null() {
            Global::<Object>::dtor(global);
            rt::operator_delete(global as *mut rt::c_void);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

pub static GlobalHandlesTest_MoveWeakGlobal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_MoveWeakGlobal_Test_test_info_() {
    *GlobalHandlesTest_MoveWeakGlobal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ef4);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveWeakGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    616,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                616,
            ),
            unique_ptr_8ef4::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_MoveWeakGlobal_Test>>(TestFactoryImpl::<
                        GlobalHandlesTest_MoveWeakGlobal_Test,
                    >::internal_new_5d70e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_MoveWeakGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TotalSizeRegularNode_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TotalSizeRegularNode_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_TotalSizeRegularNode_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_TotalSizeRegularNode_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_TotalSizeRegularNode_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_TotalSizeRegularNode_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_TotalSizeRegularNode_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_TotalSizeRegularNode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_TotalSizeRegularNode_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_TotalSizeRegularNode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_TotalSizeRegularNode_Test_vtable {
        destroy: GlobalHandlesTest_TotalSizeRegularNode_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_TotalSizeRegularNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_TotalSizeRegularNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_TotalSizeRegularNode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_TotalSizeRegularNode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // This is not necessarily zero, if the implementation of tests uses global
        // handles.
        let initial_total =
            GlobalHandles::TotalSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let initial_used =
            GlobalHandles::UsedSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()) as *mut Global<Object>, Global::<Object>::new());
        let _cmp = CmpEQImpl_usize_usize(
            GlobalHandles::TotalSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            initial_total,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->global_handles()->TotalSize() == initial_total");
        let _cmp = CmpEQImpl_usize_usize(
            GlobalHandles::UsedSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            initial_used,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->global_handles()->UsedSize() == initial_used");
        ConstructJSObject(isolate, global);
        let _cmp = CmpGEImpl_usize_usize(
            GlobalHandles::TotalSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            initial_total,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->global_handles()->TotalSize() >= initial_total");
        let _cmp = CmpGTImpl_usize_usize(
            GlobalHandles::UsedSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            initial_used,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->global_handles()->UsedSize() > initial_used");
        if !global.is_null() {
            Global::<Object>::dtor(global);
            rt::operator_delete(global as *mut rt::c_void);
        }
        let _cmp = CmpGEImpl_usize_usize(
            GlobalHandles::TotalSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            initial_total,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->global_handles()->TotalSize() >= initial_total");
        let _cmp = CmpEQImpl_usize_usize(
            GlobalHandles::UsedSize(crate::src::execution::isolate::Isolate::global_handles(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            initial_used,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->global_handles()->UsedSize() == initial_used");
    }
}

pub static GlobalHandlesTest_TotalSizeRegularNode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_TotalSizeRegularNode_Test_test_info_() {
    *GlobalHandlesTest_TotalSizeRegularNode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6d95_a6d95);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TotalSizeRegularNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    629,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                629,
            ),
            __Cr_unique_ptr_6d95_a6d95::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_TotalSizeRegularNode_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_TotalSizeRegularNode_Test>::internal_new_574d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_TotalSizeRegularNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TotalSizeTracedNode_Test {
    pub base: GlobalHandlesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest_TotalSizeTracedNode_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest_TotalSizeTracedNode_Test),
    pub delete: unsafe fn(*mut GlobalHandlesTest_TotalSizeTracedNode_Test),
    pub SetUp: unsafe fn(*mut GlobalHandlesTest_TotalSizeTracedNode_Test),
    pub TearDown: unsafe fn(*mut GlobalHandlesTest_TotalSizeTracedNode_Test),
    pub TestBody: unsafe fn(*mut GlobalHandlesTest_TotalSizeTracedNode_Test),
    pub Setup: unsafe fn(*mut GlobalHandlesTest_TotalSizeTracedNode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalHandlesTest_TotalSizeTracedNode_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTest_TotalSizeTracedNode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTest_TotalSizeTracedNode_Test_vtable {
        destroy: GlobalHandlesTest_TotalSizeTracedNode_Test::dtor,
        delete: |p0| unsafe {
            GlobalHandlesTest_TotalSizeTracedNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalHandlesTest_TotalSizeTracedNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalHandlesTest_TotalSizeTracedNode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GlobalHandlesTest::ctor(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GlobalHandlesTest_TotalSizeTracedNode_Test_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let handle = rt::new_at(
            rt::operator_new(size_of::<TracedReference<Object>>()) as *mut TracedReference<Object>,
            TracedReference::<Object>::new(),
        );
        let _cmp = CmpEQImpl_usize_i32(
            TracedHandles::total_size_bytes(crate::src::execution::isolate::Isolate::traced_handles(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->traced_handles()->total_size_bytes() == 0");
        let _cmp = CmpEQImpl_usize_i32(
            TracedHandles::used_size_bytes(crate::src::execution::isolate::Isolate::traced_handles(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->traced_handles()->used_size_bytes() == 0");
        ConstructJSObject_TracedReference_Object_ptr(isolate, handle);
        let _cmp = CmpGTImpl_usize_i32(
            TracedHandles::total_size_bytes(crate::src::execution::isolate::Isolate::traced_handles(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->traced_handles()->total_size_bytes() > 0");
        let _cmp = CmpGTImpl_usize_i32(
            TracedHandles::used_size_bytes(crate::src::execution::isolate::Isolate::traced_handles(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->traced_handles()->used_size_bytes() > 0");
        if !handle.is_null() {
            rt::operator_delete(handle as *mut rt::c_void);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        let _cmp = CmpGTImpl_usize_i32(
            TracedHandles::total_size_bytes(crate::src::execution::isolate::Isolate::traced_handles(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->traced_handles()->total_size_bytes() > 0");
        let _cmp = CmpEQImpl_usize_i32(
            TracedHandles::used_size_bytes(crate::src::execution::isolate::Isolate::traced_handles(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->traced_handles()->used_size_bytes() == 0");
    }
}

pub static GlobalHandlesTest_TotalSizeTracedNode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalHandlesTest_TotalSizeTracedNode_Test_test_info_() {
    *GlobalHandlesTest_TotalSizeTracedNode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba6c);
        string::ctor_0(t_1.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TotalSizeTracedNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    649,
                );
                t_2.live()
            },
            GetTypeId_GlobalHandlesTest(),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                649,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                649,
            ),
            unique_ptr_ba6c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalHandlesTest_TotalSizeTracedNode_Test>>(
                    TestFactoryImpl::<GlobalHandlesTest_TotalSizeTracedNode_Test>::internal_new_bfeb9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTest_TotalSizeTracedNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalHandlesTest::dtor(this as *mut GlobalHandlesTest); }
}
