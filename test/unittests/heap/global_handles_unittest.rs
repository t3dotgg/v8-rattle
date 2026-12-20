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

use crate::experimental::redline::commands::roundtrip_command;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Eternal, Global, Persistent, PersistentBase};
use crate::include::v8_primitive::{Integer, Number};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase, eq};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrGlobalHandlesTestEternalHandlesTest, UniquePtrGlobalHandlesTestGCFromWeakCallbacksTest,
    UniquePtrGlobalHandlesTestMoveStrongGlobalTest, UniquePtrGlobalHandlesTestMoveWeakGlobalTest,
    UniquePtrGlobalHandlesTestPersistentBaseGetLocalTest, UniquePtrGlobalHandlesTestPhantomHandlesWithoutCallbacksTest,
    UniquePtrGlobalHandlesTestSecondPassPhantomCallbacksTest, UniquePtrGlobalHandlesTestStrongGlobalHandlesTest,
    UniquePtrGlobalHandlesTestTotalSizeRegularNodeTest, UniquePtrGlobalHandlesTestTotalSizeTracedNodeTest,
    UniquePtrGlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest,
    UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest,
    UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest,
    UniquePtrGlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest,
    UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest,
    UniquePtrGlobalHandlesTestWeakPersistentSmiTest, UniquePtrTracedReferenceWrapper, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorTracedReferenceWrapper;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_ge_2, check_gt_2, check_gt_3, check_implies, cmp_eq_impl_13,
    cmp_eq_impl_i32_usize, v8_fatal,
};
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles;
use crate::src::handles::global_handles::{EternalHandles, GlobalHandles};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::objects;
use crate::src::objects::heap_object::{is_heap_number, is_string};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_global_handles_test;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, in_young_generation, invoke_major_gc, invoke_memory_reducing_major_gcs, invoke_minor_gc,
    is_new_object_in_correct_generation_isolate,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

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
    pub wrappers: VectorTracedReferenceWrapper,
}

impl NonRootingEmbedderRootsHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorTracedReferenceWrapper::destroy(&raw mut (*this).wrappers);
        EmbedderRootsHandler::destroy(this as *mut EmbedderRootsHandler);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: EmbedderRootsHandler::new(), wrappers: VectorTracedReferenceWrapper::new() };
        this.base.vptr = &raw const NON_ROOTING_EMBEDDER_ROOTS_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reset_root(this: *mut Self, handle: *const TracedReference<Value>) {
        for wrapper in rt::values(
            VectorTracedReferenceWrapper::begin(&raw mut (*this).wrappers).__i,
            VectorTracedReferenceWrapper::end(&raw mut (*this).wrappers).__i,
        ) {
            if eq((*wrapper).handle.base.base, &raw const (*handle).base.base) {
                TracedReferenceBase::reset(&raw mut (*wrapper).handle.base.base);
            }
        }
    }

    #[inline]
    pub unsafe fn register(this: *mut Self, wrapper: *mut TracedReferenceWrapper) {
        VectorTracedReferenceWrapper::push_back(&raw mut (*this).wrappers, wrapper);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonRootingEmbedderRootsHandlerVtable {
    pub destroy: unsafe fn(*mut NonRootingEmbedderRootsHandler),
    pub delete: unsafe fn(*mut NonRootingEmbedderRootsHandler),
    pub reset_root: unsafe fn(*mut NonRootingEmbedderRootsHandler, *const TracedReference<Value>),
    pub try_reset_root: unsafe fn(*mut NonRootingEmbedderRootsHandler, *const TracedReference<Value>) -> bool,
}

impl rt::Destroy for NonRootingEmbedderRootsHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NonRootingEmbedderRootsHandler) { NonRootingEmbedderRootsHandler::destroy(this) }
}

pub static NON_ROOTING_EMBEDDER_ROOTS_HANDLER_VTABLE: rt::Const<(rt::VTable<NonRootingEmbedderRootsHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonRootingEmbedderRootsHandlerVtable {
            destroy: NonRootingEmbedderRootsHandler::destroy,
            delete: |p0| unsafe {
                NonRootingEmbedderRootsHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reset_root: NonRootingEmbedderRootsHandler::reset_root,
            try_reset_root: |p0, p1| unsafe {
                EmbedderRootsHandler::try_reset_root(p0 as *mut EmbedderRootsHandler, p1)
            },
        },
    },));

pub unsafe fn simple_callback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    ReturnValue::<Value>::set_local::<Number>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Number::make_i32(isolate, 0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagAndHandles {
    pub flag: bool,
    pub handle: Global<Object>,
    pub local: Local<Object>,
}

impl FlagAndHandles {
    #[inline]
    pub unsafe fn new() -> Self { Self { flag: false, handle: Global::<Object>::new(), local: Local::<Object>::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Global::<Object>::destroy(&raw mut (*this).handle); }
}

impl rt::Destroy for FlagAndHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagAndHandles) { FlagAndHandles::destroy(this) }
}

pub unsafe fn reset_handle_and_set_flag(data: *const WeakCallbackInfo<FlagAndHandles>) {
    PersistentBase::<Object>::reset(&raw mut (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).handle.base);
    (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).flag = true;
}

pub unsafe fn construct_js_object_context_flag_and_handles(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut FlagAndHandles,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.base.is_empty(), c"!object.IsEmpty()");
    PersistentBase::<Object>::reset_with_isolate(
        &raw mut (*flag_and_persistent).handle.base,
        isolate,
        &raw const object,
    );
    check!(!(*flag_and_persistent).handle.base.base.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_object_plain_flag_and_handles(p0: *mut Isolate, p1: usize, p2: *mut FlagAndHandles) {
    construct_js_object_context_flag_and_handles(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn construct_js_object_context_traced_reference_wrapper(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut TracedReferenceWrapper,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.base.is_empty(), c"!object.IsEmpty()");
    TracedReference::<Object>::reset(&raw mut (*flag_and_persistent).handle, isolate, &raw const object);
    check!(!(*flag_and_persistent).handle.base.base.base.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_object_plain_traced_reference_wrapper(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReferenceWrapper,
) {
    construct_js_object_context_traced_reference_wrapper(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn construct_js_object(isolate: *mut Isolate, global: *mut Global<Object>) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.base.is_empty(), c"!object.IsEmpty()");
    Global::<Object>::assign(global, &mut rt::scoped(Global::<Object>::with_isolate(isolate, object)).0);
    check!(!(*global).base.base.is_empty(), c"!global->IsEmpty()");
}

pub unsafe fn construct_js_object_traced_reference(isolate: *mut Isolate, handle: *mut TracedReference<Object>) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.base.is_empty(), c"!object.IsEmpty()");
    {
        rt::local!(t = TracedReference::<Object>::construct_with_isolate(isolate, object));
        TracedReference::<Object>::assign_move(handle, t);
    }
    check!(!(*handle).base.base.base.is_empty(), c"!handle->IsEmpty()");
}

pub unsafe fn construct_js_api_object_flag_and_handles(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut FlagAndHandles,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let fun = FunctionTemplate::make(
        isolate,
        Some(simple_callback),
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
    let object = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun),
            context,
        ))),
        context,
    ));
    check!(!object.base.base.is_empty(), c"!object.IsEmpty()");
    PersistentBase::<Object>::reset_with_isolate(
        &raw mut (*flag_and_persistent).handle.base,
        isolate,
        &raw const object,
    );
    check!(!(*flag_and_persistent).handle.base.base.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_api_object_plain_flag_and_handles(p0: *mut Isolate, p1: usize, p2: *mut FlagAndHandles) {
    construct_js_api_object_flag_and_handles(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn construct_js_api_object_traced_reference_wrapper(
    isolate: *mut Isolate,
    context: Local<Context>,
    flag_and_persistent: *mut TracedReferenceWrapper,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let fun = FunctionTemplate::make(
        isolate,
        Some(simple_callback),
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
    let object = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun),
            context,
        ))),
        context,
    ));
    check!(!object.base.base.is_empty(), c"!object.IsEmpty()");
    TracedReference::<Object>::reset(&raw mut (*flag_and_persistent).handle, isolate, &raw const object);
    check!(!(*flag_and_persistent).handle.base.base.base.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_api_object_plain_traced_reference_wrapper(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReferenceWrapper,
) {
    construct_js_api_object_traced_reference_wrapper(p0, rt::same_bytes(p1), p2)
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SurvivalMode {
    Survives,
    Dies,
}

pub unsafe fn weak_handle_test<ModifierFunction: Copy, GCFunction: Copy>(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: ModifierFunction,
    gc_function: GCFunction,
    survives: SurvivalMode,
) where
    GCFunction: Call,
{
    rt::object!(manual_gc_scope = ManualGCScope::construct(isolate as *mut isolate::Isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    check!(
        is_new_object_in_correct_generation_isolate::<Global<Object>, PersistentBase<Object>>(
            isolate,
            &raw const fp.handle
        ),
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::set_weak_with_parameter::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(reset_handle_and_set_flag),
        WeakCallbackType::Parameter,
    );
    fp.flag = false;
    <GCFunction as Call>::call(&raw const gc_function);
    check_implies!(
        matches!(survives, SurvivalMode::Survives),
        !fp.flag,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    check_implies!(matches!(survives, SurvivalMode::Dies), fp.flag, c"survives == SurvivalMode::kDies implies fp.flag");
}

pub unsafe fn weak_handle_test_2<ModifierFunction: Copy, GCFunction: Copy>(
    isolate: *mut Isolate,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: ModifierFunction,
    gc_function: GCFunction,
    survives: SurvivalMode,
) where
    ModifierFunction: Call_2,
    GCFunction: Call_3,
{
    rt::object!(manual_gc_scope = ManualGCScope::construct(isolate as *mut isolate::Isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
    rt::known(construct_function)(isolate, rt::same_bytes(context), &raw mut fp);
    check!(
        is_new_object_in_correct_generation_isolate::<Global<Object>, PersistentBase<Object>>(
            isolate,
            &raw const fp.handle
        ),
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    PersistentBase::<Object>::set_weak_with_parameter::<FlagAndHandles>(
        &raw mut fp.handle.base,
        &raw mut fp,
        Some(reset_handle_and_set_flag),
        WeakCallbackType::Parameter,
    );
    fp.flag = false;
    <ModifierFunction as Call_2>::call(&raw const modifier_function, &raw mut fp);
    <GCFunction as Call_3>::call(&raw const gc_function);
    check_implies!(
        matches!(survives, SurvivalMode::Survives),
        !fp.flag,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    check_implies!(matches!(survives, SurvivalMode::Dies), fp.flag, c"survives == SurvivalMode::kDies implies fp.flag");
}

pub unsafe fn empty_weak_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GlobalHandlesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const GLOBAL_HANDLES_TEST_VTABLE.0.0.slots as *const rt::Table;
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

    #[inline]
    pub unsafe fn traced_reference_test_with_scavenge(
        this: *mut Self,
        construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReferenceWrapper)>,
        modifier_function: GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestTestBodyClosure,
        survives: SurvivalMode,
    ) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::scoped!(NonRootingEmbedderRootsHandler, roots_handler = NonRootingEmbedderRootsHandler::new());
        Isolate::set_embedder_roots_handler(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw mut roots_handler as *mut EmbedderRootsHandler,
        );
        rt::scoped!(
            UniquePtrTracedReferenceWrapper,
            fp = make_unique::<TracedReferenceWrapper>(TracedReferenceWrapper::new())
        );
        NonRootingEmbedderRootsHandler::register(&raw mut roots_handler, fp.get());
        rt::known(construct_function)(isolate, rt::same_bytes(context), fp.get());
        check!(
            is_new_object_in_correct_generation_isolate::<TracedReference<Object>, BasicTracedReference<Object>>(
                isolate,
                &raw const (*fp.arrow()).handle
            ),
            c"IsNewObjectInCorrectGeneration(isolate, fp->handle)"
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        // Scavenge clear properly resets the original handle, so we can check the
        // handle directly here.
        check_implies!(
            matches!(survives, SurvivalMode::Survives),
            !(*fp.arrow()).handle.base.base.base.is_empty(),
            c"survives == SurvivalMode::kSurvives implies !fp->handle.IsEmpty()"
        );
        check_implies!(
            matches!(survives, SurvivalMode::Dies),
            (*fp.arrow()).handle.base.base.base.is_empty(),
            c"survives == SurvivalMode::kDies implies fp->handle.IsEmpty()"
        );
        Isolate::set_embedder_roots_handler(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<EmbedderRootsHandler>(),
        );
    }

    #[inline]
    pub unsafe fn traced_reference_test_with_scavenge_2(
        this: *mut Self,
        construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReferenceWrapper)>,
        modifier_function: GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestTestBodyClosure,
        survives: SurvivalMode,
    ) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::scoped!(NonRootingEmbedderRootsHandler, roots_handler = NonRootingEmbedderRootsHandler::new());
        Isolate::set_embedder_roots_handler(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw mut roots_handler as *mut EmbedderRootsHandler,
        );
        rt::scoped!(
            UniquePtrTracedReferenceWrapper,
            fp = make_unique::<TracedReferenceWrapper>(TracedReferenceWrapper::new())
        );
        NonRootingEmbedderRootsHandler::register(&raw mut roots_handler, fp.get());
        rt::known(construct_function)(isolate, rt::same_bytes(context), fp.get());
        check!(
            is_new_object_in_correct_generation_isolate::<TracedReference<Object>, BasicTracedReference<Object>>(
                isolate,
                &raw const (*fp.arrow()).handle
            ),
            c"IsNewObjectInCorrectGeneration(isolate, fp->handle)"
        );
        GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestTestBodyClosure::call(
            &raw const modifier_function,
            fp.get(),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        // Scavenge clear properly resets the original handle, so we can check the
        // handle directly here.
        check_implies!(
            matches!(survives, SurvivalMode::Survives),
            !(*fp.arrow()).handle.base.base.base.is_empty(),
            c"survives == SurvivalMode::kSurvives implies !fp->handle.IsEmpty()"
        );
        check_implies!(
            matches!(survives, SurvivalMode::Dies),
            (*fp.arrow()).handle.base.base.base.is_empty(),
            c"survives == SurvivalMode::kDies implies fp->handle.IsEmpty()"
        );
        Isolate::set_embedder_roots_handler(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<EmbedderRootsHandler>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTest),
    pub delete: unsafe fn(*mut GlobalHandlesTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTest),
    pub setup: unsafe fn(*mut GlobalHandlesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_VTABLE: rt::Const<(rt::VTable<GlobalHandlesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalHandlesTestVtable {
            destroy: GlobalHandlesTest::destroy,
            delete: |p0| unsafe {
                GlobalHandlesTest::destroy(p0);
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
pub struct GlobalHandlesTestEternalHandlesTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestEternalHandlesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let v8_isolate = isolate as *mut Isolate;
        let eternal_handles = isolate::Isolate::eternal_handles(isolate);
        // Create a number of handles that will not be on a block boundary
        let array_length: i32 = 2048 - 1;
        rt::local!(indices, [i32; 2047]);
        rt::local!(eternals, [Eternal<Value>; 2047]);
        rt::construct_array(eternals as *mut Eternal<Value>, rt::len(eternals), |e_1| *e_1 = Eternal::<Value>::new());
        let _cmp = cmp_eq_impl_i32_usize(0, EternalHandles::handles_count(eternal_handles));
        rt::check!(_cmp, v8_fatal, c"0 == eternal_handles->handles_count()");
        for i in 0..array_length {
            *(indices as *mut i32).offset(i as isize) = -1;
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let object = Object::make(v8_isolate);
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Object>::arrow(&raw const object),
                Isolate::get_current_context(v8_isolate),
                i as u32,
                Local::<Value>::from_local_integer(Integer::make(v8_isolate, i)),
            ));
            // Create with internal api
            EternalHandles::create(
                eternal_handles,
                isolate,
                TaggedObject::from_tagged_impl(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const object)).deref().base.base,
                ),
                (indices as *mut i32).offset(i as isize),
            );
            // Create with external api
            check!((*(eternals as *mut Eternal<Value>).offset(i as isize)).base.is_empty(), c"eternals[i].IsEmpty()");
            Eternal::<Value>::set::<Object>((eternals as *mut Eternal<Value>).offset(i as isize), v8_isolate, object);
            check!(!(*(eternals as *mut Eternal<Value>).offset(i as isize)).base.is_empty(), c"!eternals[i].IsEmpty()");
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap(isolate))
            );
            invoke_memory_reducing_major_gcs(isolate);
        }
        for i in 0..array_length {
            for j in 0..2i32 {
                let _scope = rt::scoped(handles::HandleScope::new(isolate));
                let local: Local<Value> = if j == 0 {
                    // Test internal api
                    Utils::to_local::<objects::Object, Value>(EternalHandles::get(
                        eternal_handles,
                        *(indices as *mut i32).offset(i as isize),
                    ))
                } else {
                    // Test external api
                    Eternal::<Value>::get((eternals as *mut Eternal<Value>).offset(i as isize), v8_isolate)
                };
                let object = Local::<Object>::cast(local);
                let value = MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Object>::arrow(&raw const object),
                    Isolate::get_current_context(v8_isolate),
                    i as u32,
                ));
                check!(Value::is_int32(Local::<Value>::arrow(&raw const value)), c"value->IsInt32()");
                check_eq!(
                    i,
                    Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                        Local::<Value>::arrow(&raw const value),
                        Isolate::get_current_context(v8_isolate)
                    )),
                    c"i == value->Int32Value(v8_isolate->GetCurrentContext()).FromJust()"
                );
            }
        }
        let _cmp = cmp_eq_impl_i32_usize(2 * array_length, EternalHandles::handles_count(eternal_handles));
        rt::check!(_cmp, v8_fatal, c"2 * kArrayLength == eternal_handles->handles_count()");
        // Create an eternal via the constructor
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let object = Object::make(v8_isolate);
            rt::local!(eternal = Eternal::<Object>::construct(v8_isolate, object));
            check!(!(*eternal).base.is_empty(), c"!eternal.IsEmpty()");
            check!(
                Local::<Object>::eq::<Object>(&raw const object, &Eternal::<Object>::get(eternal, v8_isolate)),
                c"object == eternal.Get(v8_isolate)"
            );
        }
        let _cmp = cmp_eq_impl_i32_usize(2 * array_length + 1, EternalHandles::handles_count(eternal_handles));
        rt::check!(_cmp, v8_fatal, c"2 * kArrayLength + 1 == eternal_handles->handles_count()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestEternalHandlesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EternalHandles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrGlobalHandlesTestEternalHandlesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestEternalHandlesTest>>(TestFactoryImplVtable::<GlobalHandlesTestEternalHandlesTest>::new_global_handles_test_eternal_handles_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestEternalHandlesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_ETERNAL_HANDLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestEternalHandlesTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestEternalHandlesTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestEternalHandlesTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestEternalHandlesTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestEternalHandlesTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestEternalHandlesTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestEternalHandlesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_ETERNAL_HANDLES_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestEternalHandlesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestEternalHandlesTestVtable {
        destroy: GlobalHandlesTestEternalHandlesTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestEternalHandlesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestEternalHandlesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestStrongGlobalHandlesTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestStrongGlobalHandlesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = isolate::Isolate::factory(isolate);
        let global_handles = isolate::Isolate::global_handles(isolate);
        let h1: Handle<objects::Object>;
        let h2: Handle<objects::Object>;
        let h3: Handle<objects::Object>;
        let h4: Handle<objects::Object>;
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let i = DirectHandle::<objects::Object>::from_handle_string(Factory::new_string_from_static_chars::<5>(
                factory,
                rt::literal(b"fisk\0"),
                AllocationType::Young,
            ));
            let u = DirectHandle::<objects::Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                1.12344,
            ));
            h1 = GlobalHandles::create_object(global_handles, i.deref_object());
            h2 = GlobalHandles::create_object(global_handles, u.deref_object());
            h3 = GlobalHandles::create_object(global_handles, i.deref_object());
            h4 = GlobalHandles::create_object(global_handles, u.deref_object());
        }
        // After GC, objects should survive.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string(h1.deref_object())),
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
                            __data: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsString(*h1)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_number(h2.deref_object())),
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
                            __data: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        287,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapNumber(*h2)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string(h3.deref_object())),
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
                            __data: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsString(*h3)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_number(h4.deref_object())),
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
                            __data: c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapNumber(*h4)".as_ptr(),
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
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*h3".as_ptr(),
                c"*h1".as_ptr(),
                &h3.deref_object(),
                &h1.deref_object(),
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
                        c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GlobalHandles::destroy_with_location(h1.base.location());
        GlobalHandles::destroy_with_location(h3.base.location());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*h4".as_ptr(),
                c"*h2".as_ptr(),
                &h4.deref_object(),
                &h2.deref_object(),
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
                        c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                        295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GlobalHandles::destroy_with_location(h2.base.location());
        GlobalHandles::destroy_with_location(h4.base.location());
    }
}

pub static GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_strong_global_handles_test_test_info() {
    *GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestStrongGlobalHandlesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StrongGlobalHandles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrGlobalHandlesTestStrongGlobalHandlesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestStrongGlobalHandlesTest>>(TestFactoryImplVtable::<GlobalHandlesTestStrongGlobalHandlesTest>::new_global_handles_test_strong_global_handles_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestStrongGlobalHandlesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestStrongGlobalHandlesTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestStrongGlobalHandlesTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestStrongGlobalHandlesTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestStrongGlobalHandlesTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestStrongGlobalHandlesTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestStrongGlobalHandlesTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestStrongGlobalHandlesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestStrongGlobalHandlesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestStrongGlobalHandlesTestVtable {
        destroy: GlobalHandlesTestStrongGlobalHandlesTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestStrongGlobalHandlesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestStrongGlobalHandlesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestPersistentBaseGetLocalTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestPersistentBaseGetLocalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let o = Object::make(isolate);
        check!(!o.base.base.is_empty(), c"!o.IsEmpty()");
        rt::scoped!(Persistent<Object>, p = Persistent::<Object>::with_isolate(isolate, o));
        check!(
            Local::<Object>::eq::<Object>(&raw const o, &PersistentBase::<Object>::get(&raw const p.base, isolate)),
            c"o == p.Get(isolate)"
        );
        check!(
            Local::<Object>::eq::<Object>(
                &Local::<Object>::make_persistent_base(isolate, &raw const p.base),
                &PersistentBase::<Object>::get(&raw const p.base, isolate)
            ),
            c"v8::Local<v8::Object>::New(isolate, p) == p.Get(isolate)"
        );
        rt::scoped!(Global<Object>, g = Global::<Object>::with_isolate(isolate, o));
        check!(
            Local::<Object>::eq::<Object>(&raw const o, &PersistentBase::<Object>::get(&raw const g.base, isolate)),
            c"o == g.Get(isolate)"
        );
        check!(
            Local::<Object>::eq::<Object>(
                &Local::<Object>::make_persistent_base(isolate, &raw const g.base),
                &PersistentBase::<Object>::get(&raw const g.base, isolate)
            ),
            c"v8::Local<v8::Object>::New(isolate, g) == g.Get(isolate)"
        );
    }
}

pub static GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_persistent_base_get_local_test_test_info() {
    *GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestPersistentBaseGetLocalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PersistentBaseGetLocal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                300,
            ),
            UniquePtrGlobalHandlesTestPersistentBaseGetLocalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestPersistentBaseGetLocalTest>>(TestFactoryImplVtable::<GlobalHandlesTestPersistentBaseGetLocalTest>::new_global_handles_test_persistent_base_get_local_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestPersistentBaseGetLocalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestPersistentBaseGetLocalTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestPersistentBaseGetLocalTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestPersistentBaseGetLocalTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestPersistentBaseGetLocalTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestPersistentBaseGetLocalTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestPersistentBaseGetLocalTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestPersistentBaseGetLocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestPersistentBaseGetLocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestPersistentBaseGetLocalTestVtable {
        destroy: GlobalHandlesTestPersistentBaseGetLocalTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestPersistentBaseGetLocalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestPersistentBaseGetLocalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakPersistentSmiTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakPersistentSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let n = Number::make_i32(isolate, 0);
        rt::scoped!(Global<Number>, g = Global::<Number>::with_isolate(isolate, n));
        // Should not crash.
        PersistentBase::<Number>::set_weak_with_parameter_void(
            &raw mut g.base,
            std::ptr::null_mut::<rt::c_void>(),
            Some(empty_weak_callback),
            WeakCallbackType::Parameter,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_persistent_smi_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakPersistentSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakPersistentSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                315,
            ),
            UniquePtrGlobalHandlesTestWeakPersistentSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakPersistentSmiTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakPersistentSmiTest>::new_global_handles_test_weak_persistent_smi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestWeakPersistentSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakPersistentSmiTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakPersistentSmiTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakPersistentSmiTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakPersistentSmiTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakPersistentSmiTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakPersistentSmiTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestWeakPersistentSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestWeakPersistentSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestWeakPersistentSmiTestVtable {
        destroy: GlobalHandlesTestWeakPersistentSmiTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestWeakPersistentSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestWeakPersistentSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestPhantomHandlesWithoutCallbacksTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestPhantomHandlesWithoutCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        rt::scoped!(Global<Object>, g1 = Global::<Object>::new());
        rt::scoped!(Global<Object>, g2 = Global::<Object>::new());
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            PersistentBase::<Object>::reset_with_isolate(&raw mut g1.base, isolate, &Object::make(isolate));
            PersistentBase::<Object>::set_weak(&raw mut g1.base);
            PersistentBase::<Object>::reset_with_isolate(&raw mut g2.base, isolate, &Object::make(isolate));
            PersistentBase::<Object>::set_weak(&raw mut g2.base);
        }
        check!(!g1.base.base.is_empty(), c"!g1.IsEmpty()");
        check!(!g2.base.base.is_empty(), c"!g2.IsEmpty()");
        invoke_memory_reducing_major_gcs(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        check!(g1.base.base.is_empty(), c"g1.IsEmpty()");
        check!(g2.base.base.is_empty(), c"g2.IsEmpty()");
    }
}

pub static GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_global_handles_test_phantom_handles_without_callbacks_test_test_info() {
    *GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestPhantomHandlesWithoutCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhantomHandlesWithoutCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                327,
            ),
            UniquePtrGlobalHandlesTestPhantomHandlesWithoutCallbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestPhantomHandlesWithoutCallbacksTest>>(TestFactoryImplVtable::<GlobalHandlesTestPhantomHandlesWithoutCallbacksTest>::new_global_handles_test_phantom_handles_without_callbacks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestPhantomHandlesWithoutCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestPhantomHandlesWithoutCallbacksTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestPhantomHandlesWithoutCallbacksTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestPhantomHandlesWithoutCallbacksTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestPhantomHandlesWithoutCallbacksTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestPhantomHandlesWithoutCallbacksTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestPhantomHandlesWithoutCallbacksTest),
    pub setup:
        unsafe fn(*mut GlobalHandlesTestPhantomHandlesWithoutCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestPhantomHandlesWithoutCallbacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestPhantomHandlesWithoutCallbacksTestVtable {
        destroy: GlobalHandlesTestPhantomHandlesWithoutCallbacksTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestPhantomHandlesWithoutCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestPhantomHandlesWithoutCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        weak_handle_test::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure_2,
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure_2 { _empty: 0 },
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure { this_: this },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_scavenge_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSObjectDiesOnScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                347,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest>::new_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_scavenge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestVtable {
        destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

impl Call for GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        GlobalHandlesTest::traced_reference_test_with_scavenge(
            this as *mut GlobalHandlesTest,
            Some(construct_js_object_plain_traced_reference_wrapper),
            GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestTestBodyClosure { _empty: 0 },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_to_unmodified_js_object_survives_scavenge_test_test_info() {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TracedReferenceToUnmodifiedJSObjectSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                360,
            ),
            UniquePtrGlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest>>(TestFactoryImplVtable::<GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest>::new_global_handles_test_traced_reference_to_unmodified_js_object_survives_scavenge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestTestBodyClosure {
    pub _empty: u8,
}

impl GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestVtable {
        destroy: GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        weak_handle_test::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure_2,
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure_2 { _empty: 0 },
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure { this_: this },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_mark_compact_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest>::new_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_mark_compact_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestVtable {
        destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        weak_handle_test_2::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure,
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
                this_: this,
            },
            GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
                this_: this,
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_object_survives_mark_compact_when_in_handle_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest>::new_global_handles_test_weak_handle_to_unmodified_js_object_survives_mark_compact_when_in_handle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        (*fp).local = Local::<Object>::make_persistent_base(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                (*this).this_ as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw const (*fp).handle.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) = &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_VTABLE:
    rt::Const<(rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestVtable {
            destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest::destroy,
            delete: |p0| unsafe {
                GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, fp: *mut FlagAndHandles);
}

impl Call_2 for GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure::call(
            this, fp,
        )
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_3 for GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        weak_handle_test::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure_2,
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_api_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure_2 { _empty: 0 },
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure { this_: this },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_scavenge_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                390,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_scavenge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestVtable {
        destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let mut weakmap = Factory::new_js_weak_map(isolate::Isolate::factory(isolate));
        GlobalHandlesTest::traced_reference_test_with_scavenge_2(
            this as *mut GlobalHandlesTest,
            Some(construct_js_api_object_plain_traced_reference_wrapper),
            GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestTestBodyClosure {
                this_: this,
                weakmap: &raw mut weakmap,
                isolate,
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_to_js_api_object_with_identity_hash_survives_scavenge_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest>>(TestFactoryImplVtable::<GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest>::new_global_handles_test_traced_reference_to_js_api_object_with_identity_hash_survives_scavenge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest,
    pub weakmap: *mut Handle<JSWeakMap>,
    pub isolate: *mut isolate::Isolate,
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut TracedReferenceWrapper) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                (*this).this_ as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let key = Utils::open_direct_handle_object(Local::<Object>::deref(&BasicTracedReference::<Object>::get(
            &raw const (*fp).handle.base,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                (*this).this_ as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        )));
        let smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(23), (*this).isolate);
        let hash =
            objects::Object::get_or_create_hash(TaggedObject::from_tagged_impl(key.deref().base.base), (*this).isolate)
                .value();
        JSWeakCollection::set(
            DirectHandle::<JSWeakCollection>::from_handle_js_weak_map(*(*this).weakmap),
            DirectHandle::<objects::Object>::from_direct_handle_js_receiver(key),
            DirectHandle::<objects::Object>::from_direct_handle_smi(smi),
            hash,
        );
    }
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) = &raw const GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_VTABLE:
    rt::Const<(rt::VTable<GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestVtable {
            destroy: GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest::destroy,
            delete: |p0| unsafe {
                GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        weak_handle_test_2::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure,
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure_2,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_api_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure {
                this_: this,
            },
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure_2 {
                this_: this,
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_scavenge_when_in_handle_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                426,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_scavenge_when_in_handle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        (*fp).local = Local::<Object>::make_persistent_base(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                (*this).this_ as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw const (*fp).handle.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure_2 {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) = &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_VTABLE:
    rt::Const<(rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestVtable {
            destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest::destroy,
            delete: |p0| unsafe {
                GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call_2 for GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure::call(
            this, fp,
        )
    }
}

impl Call_3 for GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestTestBodyClosure_2::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        weak_handle_test::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure_2,
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_api_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure_2 { _empty: 0 },
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure { this_: this },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_mark_compact_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                437,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                437,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_mark_compact_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestVtable {
        destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        weak_handle_test_2::<
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure,
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2,
        >(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(construct_js_api_object_plain_flag_and_handles),
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
                this_: this,
            },
            GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
                this_: this,
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_mark_compact_when_in_handle_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                449,
            ),
            UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest>>(TestFactoryImplVtable::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_mark_compact_when_in_handle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        (*fp).local = Local::<Object>::make_persistent_base(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                (*this).this_ as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw const (*fp).handle.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
    pub this_: *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest,
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) = &raw const GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest),
    pub tear_down:
        unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest),
    pub test_body:
        unsafe fn(*mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_VTABLE: rt::Const<(rt::VTable<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestVtable { destroy: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest::destroy, delete: |p0| unsafe {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl Call_2 for GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, fp: *mut FlagAndHandles) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure::call(
            this, fp,
        )
    }
}

impl Call_3 for GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestTestBodyClosure_2::call(
            this,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let mut handle = TracedReference::<Object>::new();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // Create an API object which does not have the same map as constructor.
            let function_template = FunctionTemplate::make(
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
            let instance_t =
                FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const function_template));
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const instance_t) as *mut Template,
                isolate,
                c"a".as_ptr(),
                Local::<Data>::from_local_number(Number::make_i32(isolate, 10)),
                NONE,
            );
            let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const function_template),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            let i = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
                Local::<Function>::arrow(&raw const function),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            TracedReference::<Object>::reset(&raw mut handle, isolate, &raw const i);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(!handle.base.base.base.is_empty(), c"!handle.IsEmpty()");
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_to_js_api_object_with_modified_map_survives_scavenge_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                459,
            ),
            UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest>>(TestFactoryImplVtable::<GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest>::new_global_handles_test_traced_reference_to_js_api_object_with_modified_map_survives_scavenge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) = &raw const GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_VTABLE:
    rt::Const<(rt::VTable<GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTestVtable {
            destroy: GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest::destroy,
            delete: |p0| unsafe {
                GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let mut handle = TracedReference::<Object>::new();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // Create an API object which has elements.
            let function_template = FunctionTemplate::make(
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
            let instance_t =
                FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const function_template));
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const instance_t) as *mut Template,
                isolate,
                c"1".as_ptr(),
                Local::<Data>::from_local_number(Number::make_i32(isolate, 10)),
                NONE,
            );
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const instance_t) as *mut Template,
                isolate,
                c"2".as_ptr(),
                Local::<Data>::from_local_number(Number::make_i32(isolate, 10)),
                NONE,
            );
            let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const function_template),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            let i = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
                Local::<Function>::arrow(&raw const function),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            TracedReference::<Object>::reset(&raw mut handle, isolate, &raw const i);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(!handle.base.base.base.is_empty(), c"!handle.IsEmpty()");
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_tojs_api_object_with_elements_survives_scavenge_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrGlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest,
                    >::new_global_handles_test_traced_reference_tojs_api_object_with_elements_survives_scavenge_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest),
    pub setup: unsafe fn(
        *mut GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_VTABLE: rt::Const<
    (rt::VTable<GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTestVtable {
        destroy: GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn force_minor_gc2(data: *const WeakCallbackInfo<FlagAndHandles>) {
    (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).flag = true;
    invoke_minor_gc(<WeakCallbackInfo<FlagAndHandles>>::get_isolate(data) as *mut isolate::Isolate);
}

pub unsafe fn force_minor_gc1(data: *const WeakCallbackInfo<FlagAndHandles>) {
    PersistentBase::<Object>::reset(&raw mut (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).handle.base);
    <WeakCallbackInfo<FlagAndHandles>>::set_second_pass_callback(data, Some(force_minor_gc2));
}

pub unsafe fn force_major_gc2(data: *const WeakCallbackInfo<FlagAndHandles>) {
    (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).flag = true;
    invoke_major_gc(<WeakCallbackInfo<FlagAndHandles>>::get_isolate(data) as *mut isolate::Isolate);
}

pub unsafe fn force_major_gc1(data: *const WeakCallbackInfo<FlagAndHandles>) {
    PersistentBase::<Object>::reset(&raw mut (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).handle.base);
    <WeakCallbackInfo<FlagAndHandles>>::set_second_pass_callback(data, Some(force_major_gc2));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestGCFromWeakCallbacksTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestGCFromWeakCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        if FlagValues::SINGLE_GENERATION.to_bool() {
            rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
            construct_js_api_object_flag_and_handles(isolate, context, &raw mut fp);
            check_implies!(
                !FlagValues::SINGLE_GENERATION.to_bool(),
                !in_young_generation(isolate, &raw const fp.handle),
                c"!v8_flags.single_generation implies !InYoungGeneration(isolate, fp.handle)"
            );
            fp.flag = false;
            PersistentBase::<Object>::set_weak_with_parameter::<FlagAndHandles>(
                &raw mut fp.handle.base,
                &raw mut fp,
                Some(force_major_gc1),
                WeakCallbackType::Parameter,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
            check!(fp.flag, c"fp.flag");
            return;
        }
        let mut gc_forcing_callback: [Option<unsafe fn(*const WeakCallbackInfo<FlagAndHandles>)>;
            NUMBER_OF_GC_TYPES as usize] = [
            Some(force_minor_gc1 as unsafe fn(*const WeakCallbackInfo<FlagAndHandles>)),
            Some(force_major_gc1 as unsafe fn(*const WeakCallbackInfo<FlagAndHandles>)),
        ];
        let mut invoke_gc = rt::room!([function_6; NUMBER_OF_GC_TYPES as usize]);
        function_6::construct::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure>(
            &raw mut invoke_gc as *mut function_6,
            GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure { this_: this },
        );
        function_6::construct::<GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2>(
            (&raw mut invoke_gc as *mut function_6).add(1),
            GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2 { this_: this },
        );
        let _invoke_gc = rt::guard(&raw mut invoke_gc);
        for outer_gc in 0..NUMBER_OF_GC_TYPES {
            for inner_gc in 0..NUMBER_OF_GC_TYPES {
                rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
                construct_js_api_object_flag_and_handles(isolate, context, &raw mut fp);
                check!(in_young_generation(isolate, &raw const fp.handle), c"InYoungGeneration(isolate, fp.handle)");
                fp.flag = false;
                PersistentBase::<Object>::set_weak_with_parameter::<FlagAndHandles>(
                    &raw mut fp.handle.base,
                    &raw mut fp,
                    *(&raw mut gc_forcing_callback as *mut Option<unsafe fn(*const WeakCallbackInfo<FlagAndHandles>)>)
                        .offset(inner_gc as isize),
                    WeakCallbackType::Parameter,
                );
                function_6::call((&raw mut invoke_gc as *mut function_6).offset(outer_gc as isize));
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::empty_message_queues(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
                check!(fp.flag, c"fp.flag");
            }
        }
    }
}

pub static GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_gc_from_weak_callbacks_test_test_info() {
    *GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestGCFromWeakCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GCFromWeakCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrGlobalHandlesTestGCFromWeakCallbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestGCFromWeakCallbacksTest>>(TestFactoryImplVtable::<GlobalHandlesTestGCFromWeakCallbacksTest>::new_global_handles_test_gc_from_weak_callbacks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const NUMBER_OF_GC_TYPES: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure {
    pub this_: *mut GlobalHandlesTestGCFromWeakCallbacksTest,
}

impl GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2 {
    pub this_: *mut GlobalHandlesTestGCFromWeakCallbacksTest,
}

impl GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

impl GlobalHandlesTestGCFromWeakCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestGCFromWeakCallbacksTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestGCFromWeakCallbacksTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestGCFromWeakCallbacksTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestGCFromWeakCallbacksTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestGCFromWeakCallbacksTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestGCFromWeakCallbacksTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestGCFromWeakCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestGCFromWeakCallbacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestGCFromWeakCallbacksTestVtable {
        destroy: GlobalHandlesTestGCFromWeakCallbacksTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestGCFromWeakCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestGCFromWeakCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl roundtrip_command::Call for GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure::call(this) }
}

impl roundtrip_command::Call for GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { GlobalHandlesTestGCFromWeakCallbacksTestTestBodyClosure_2::call(this) }
}

pub unsafe fn second_pass_callback(data: *const WeakCallbackInfo<FlagAndHandles>) {
    (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).flag = true;
}

pub unsafe fn first_pass_callback(data: *const WeakCallbackInfo<FlagAndHandles>) {
    PersistentBase::<Object>::reset(&raw mut (*<WeakCallbackInfo<FlagAndHandles>>::get_parameter(data)).handle.base);
    <WeakCallbackInfo<FlagAndHandles>>::set_second_pass_callback(data, Some(second_pass_callback));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestSecondPassPhantomCallbacksTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestSecondPassPhantomCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
        construct_js_api_object_flag_and_handles(isolate, context, &raw mut fp);
        fp.flag = false;
        PersistentBase::<Object>::set_weak_with_parameter::<FlagAndHandles>(
            &raw mut fp.handle.base,
            &raw mut fp,
            Some(first_pass_callback),
            WeakCallbackType::Parameter,
        );
        check!(!fp.flag, c"!fp.flag");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(fp.flag, c"fp.flag");
    }
}

pub static GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_global_handles_test_second_pass_phantom_callbacks_test_test_info() {
    *GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestSecondPassPhantomCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SecondPassPhantomCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                587,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                587,
            ),
            UniquePtrGlobalHandlesTestSecondPassPhantomCallbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestSecondPassPhantomCallbacksTest>>(TestFactoryImplVtable::<GlobalHandlesTestSecondPassPhantomCallbacksTest>::new_global_handles_test_second_pass_phantom_callbacks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestSecondPassPhantomCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestSecondPassPhantomCallbacksTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestSecondPassPhantomCallbacksTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestSecondPassPhantomCallbacksTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestSecondPassPhantomCallbacksTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestSecondPassPhantomCallbacksTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestSecondPassPhantomCallbacksTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestSecondPassPhantomCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestSecondPassPhantomCallbacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestSecondPassPhantomCallbacksTestVtable {
        destroy: GlobalHandlesTestSecondPassPhantomCallbacksTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestSecondPassPhantomCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestSecondPassPhantomCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestMoveStrongGlobalTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestMoveStrongGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()) as *mut Global<Object>, Global::<Object>::new());
        construct_js_object(isolate, global);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        rt::object!(global2 = Global::<Object>::construct_move(global));
        if !global.is_null() {
            Global::<Object>::destroy(global);
            rt::operator_delete(global as *mut rt::c_void);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

pub static GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_move_strong_global_test_test_info() {
    *GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestMoveStrongGlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveStrongGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                604,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                604,
            ),
            UniquePtrGlobalHandlesTestMoveStrongGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestMoveStrongGlobalTest>>(TestFactoryImplVtable::<GlobalHandlesTestMoveStrongGlobalTest>::new_global_handles_test_move_strong_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestMoveStrongGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestMoveStrongGlobalTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestMoveStrongGlobalTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestMoveStrongGlobalTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestMoveStrongGlobalTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestMoveStrongGlobalTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestMoveStrongGlobalTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestMoveStrongGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestMoveStrongGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestMoveStrongGlobalTestVtable {
        destroy: GlobalHandlesTestMoveStrongGlobalTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestMoveStrongGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestMoveStrongGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestMoveWeakGlobalTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestMoveWeakGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()) as *mut Global<Object>, Global::<Object>::new());
        construct_js_object(isolate, global);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        PersistentBase::<Object>::set_weak(global as *mut PersistentBase<Object>);
        rt::object!(global2 = Global::<Object>::construct_move(global));
        if !global.is_null() {
            Global::<Object>::destroy(global);
            rt::operator_delete(global as *mut rt::c_void);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

pub static GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_move_weak_global_test_test_info() {
    *GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestMoveWeakGlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveWeakGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                616,
            ),
            UniquePtrGlobalHandlesTestMoveWeakGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestMoveWeakGlobalTest>>(TestFactoryImplVtable::<GlobalHandlesTestMoveWeakGlobalTest>::new_global_handles_test_move_weak_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestMoveWeakGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestMoveWeakGlobalTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestMoveWeakGlobalTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestMoveWeakGlobalTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestMoveWeakGlobalTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestMoveWeakGlobalTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestMoveWeakGlobalTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestMoveWeakGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestMoveWeakGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestMoveWeakGlobalTestVtable {
        destroy: GlobalHandlesTestMoveWeakGlobalTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestMoveWeakGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestMoveWeakGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTotalSizeRegularNodeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestTotalSizeRegularNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        // This is not necessarily zero, if the implementation of tests uses global
        // handles.
        let initial_total = GlobalHandles::total_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let initial_used = GlobalHandles::used_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()) as *mut Global<Object>, Global::<Object>::new());
        check_eq_3!(
            GlobalHandles::total_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            initial_total,
            c"i_isolate()->global_handles()->TotalSize() == initial_total"
        );
        check_eq_3!(
            GlobalHandles::used_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            initial_used,
            c"i_isolate()->global_handles()->UsedSize() == initial_used"
        );
        construct_js_object(isolate, global);
        check_ge_2!(
            GlobalHandles::total_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            initial_total,
            c"i_isolate()->global_handles()->TotalSize() >= initial_total"
        );
        check_gt_2!(
            GlobalHandles::used_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            initial_used,
            c"i_isolate()->global_handles()->UsedSize() > initial_used"
        );
        if !global.is_null() {
            Global::<Object>::destroy(global);
            rt::operator_delete(global as *mut rt::c_void);
        }
        check_ge_2!(
            GlobalHandles::total_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            initial_total,
            c"i_isolate()->global_handles()->TotalSize() >= initial_total"
        );
        check_eq_3!(
            GlobalHandles::used_size(isolate::Isolate::global_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            initial_used,
            c"i_isolate()->global_handles()->UsedSize() == initial_used"
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_total_size_regular_node_test_test_info() {
    *GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestTotalSizeRegularNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TotalSizeRegularNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                629,
            ),
            UniquePtrGlobalHandlesTestTotalSizeRegularNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestTotalSizeRegularNodeTest>>(TestFactoryImplVtable::<GlobalHandlesTestTotalSizeRegularNodeTest>::new_global_handles_test_total_size_regular_node_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestTotalSizeRegularNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTotalSizeRegularNodeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestTotalSizeRegularNodeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestTotalSizeRegularNodeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestTotalSizeRegularNodeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestTotalSizeRegularNodeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestTotalSizeRegularNodeTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestTotalSizeRegularNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestTotalSizeRegularNodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestTotalSizeRegularNodeTestVtable {
        destroy: GlobalHandlesTestTotalSizeRegularNodeTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestTotalSizeRegularNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestTotalSizeRegularNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTotalSizeTracedNodeTest {
    pub base: GlobalHandlesTest,
}

impl GlobalHandlesTestTotalSizeTracedNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let handle = rt::new_at(
            rt::operator_new(size_of::<TracedReference<Object>>()) as *mut TracedReference<Object>,
            TracedReference::<Object>::new(),
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            TracedHandles::total_size_bytes(isolate::Isolate::traced_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"i_isolate()->traced_handles()->total_size_bytes() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            TracedHandles::used_size_bytes(isolate::Isolate::traced_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"i_isolate()->traced_handles()->used_size_bytes() == 0");
        construct_js_object_traced_reference(isolate, handle);
        check_gt_3!(
            TracedHandles::total_size_bytes(isolate::Isolate::traced_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            0,
            c"i_isolate()->traced_handles()->total_size_bytes() > 0"
        );
        check_gt_3!(
            TracedHandles::used_size_bytes(isolate::Isolate::traced_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            0,
            c"i_isolate()->traced_handles()->used_size_bytes() > 0"
        );
        if !handle.is_null() {
            rt::operator_delete(handle as *mut rt::c_void);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_gt_3!(
            TracedHandles::total_size_bytes(isolate::Isolate::traced_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            0,
            c"i_isolate()->traced_handles()->total_size_bytes() > 0"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            TracedHandles::used_size_bytes(isolate::Isolate::traced_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"i_isolate()->traced_handles()->used_size_bytes() == 0");
    }
}

pub static GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_total_size_traced_node_test_test_info() {
    *GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalHandlesTestTotalSizeTracedNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TotalSizeTracedNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_global_handles_test(),
            SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                649,
            ),
            SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-handles-unittest.cc".as_ptr(),
                649,
            ),
            UniquePtrGlobalHandlesTestTotalSizeTracedNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalHandlesTestTotalSizeTracedNodeTest>>(TestFactoryImplVtable::<GlobalHandlesTestTotalSizeTracedNodeTest>::new_global_handles_test_total_size_traced_node_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalHandlesTestTotalSizeTracedNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GlobalHandlesTest::construct(this as *mut GlobalHandlesTest);
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GlobalHandlesTest::destroy(this as *mut GlobalHandlesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTotalSizeTracedNodeTestVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesTestTotalSizeTracedNodeTest),
    pub delete: unsafe fn(*mut GlobalHandlesTestTotalSizeTracedNodeTest),
    pub set_up: unsafe fn(*mut GlobalHandlesTestTotalSizeTracedNodeTest),
    pub tear_down: unsafe fn(*mut GlobalHandlesTestTotalSizeTracedNodeTest),
    pub test_body: unsafe fn(*mut GlobalHandlesTestTotalSizeTracedNodeTest),
    pub setup: unsafe fn(*mut GlobalHandlesTestTotalSizeTracedNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesTestTotalSizeTracedNodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesTestTotalSizeTracedNodeTestVtable {
        destroy: GlobalHandlesTestTotalSizeTracedNodeTest::destroy,
        delete: |p0| unsafe {
            GlobalHandlesTestTotalSizeTracedNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalHandlesTestTotalSizeTracedNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
