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

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Eternal, Global, Persistent};
use crate::include::v8_primitive::{Integer, Number};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase, eq};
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
    UniquePtrGlobalHandlesTestWeakPersistentSmiTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_3, check_ge, check_gt, check_gt_2, check_implies};
use crate::src::common::globals::AllocationType;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::objects;
use crate::src::objects::heap_object::{is_heap_number, is_string};
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_global_handles_test;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, in_young_generation, invoke_major_gc, invoke_memory_reducing_major_gcs, invoke_minor_gc,
    is_new_object_in_correct_generation_isolate_global, is_new_object_in_correct_generation_isolate_traced_reference,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithContext, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceWrapper {
    pub handle: TracedReference<Object>,
}

impl TracedReferenceWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle: TracedReference::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonRootingEmbedderRootsHandler {
    pub base: EmbedderRootsHandler,
    pub wrappers: vector<Ptr<TracedReferenceWrapper>, allocator<Ptr<TracedReferenceWrapper>>>,
}

rt::derives!(NonRootingEmbedderRootsHandler, base: EmbedderRootsHandler);

impl NonRootingEmbedderRootsHandler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.wrappers.destroy();
        EmbedderRootsHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: EmbedderRootsHandler::new(), wrappers: vector::new() };
        this.vptr = Ptr::new(rt::table!(NON_ROOTING_EMBEDDER_ROOTS_HANDLER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reset_root(&self, handle: Ptr<TracedReference<Value>>) {
        for wrapper in rt::values(self.wrappers.begin_mut().__i, self.wrappers.end_mut().__i) {
            if eq(wrapper.handle.base.base, handle.base.base.p()) {
                TracedReferenceBase::reset(&wrapper.handle);
            }
        }
    }

    #[inline]
    pub unsafe fn register(&self, wrapper: Ptr<TracedReferenceWrapper>) { self.wrappers.push_back_copy(wrapper); }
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
    unsafe fn destroy(this: *mut NonRootingEmbedderRootsHandler) { NonRootingEmbedderRootsHandler::destroy(&*this) }
}

pub static NON_ROOTING_EMBEDDER_ROOTS_HANDLER_VTABLE: rt::Const<(rt::VTable<NonRootingEmbedderRootsHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NonRootingEmbedderRootsHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reset_root: |p0, p1| unsafe { (*p0).reset_root(Ptr::new(p1)) },
            try_reset_root: |p0, p1| unsafe { Ptr::new(p0 as *mut EmbedderRootsHandler).try_reset_root(Ptr::new(p1)) },
        },
    },));

pub unsafe fn simple_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(isolate, 0));
}

pub unsafe fn simple_callback_plain(p0: *const FunctionCallbackInfo<Value>) { simple_callback(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagAndHandles {
    pub flag: bool,
    pub handle: Global<Object>,
    pub local: Local<Object>,
}

impl FlagAndHandles {
    #[inline]
    pub unsafe fn new() -> Self { Self { flag: false, handle: Global::new(), local: Local::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.handle.destroy(); }
}

impl rt::Destroy for FlagAndHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagAndHandles) { FlagAndHandles::destroy(&*this) }
}

pub unsafe fn reset_handle_and_set_flag(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().handle.reset();
    data.get_parameter().m().flag = true;
}

pub unsafe fn reset_handle_and_set_flag_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) {
    reset_handle_and_set_flag(Ptr::new(p0))
}

pub unsafe fn construct_js_object_context_flag_and_handles(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    flag_and_persistent: Ptr<FlagAndHandles>,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.is_empty(), c"!object.IsEmpty()");
    flag_and_persistent.handle.reset_with_isolate(isolate, object.p());
    check!(!flag_and_persistent.handle.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_object_plain_flag_and_handles(p0: *mut Isolate, p1: usize, p2: *mut FlagAndHandles) {
    construct_js_object_context_flag_and_handles(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn construct_js_object_context_traced_reference_wrapper(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    flag_and_persistent: Ptr<TracedReferenceWrapper>,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.is_empty(), c"!object.IsEmpty()");
    flag_and_persistent.handle.reset(isolate, object.p());
    check!(!flag_and_persistent.handle.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_object_plain_traced_reference_wrapper(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReferenceWrapper,
) {
    construct_js_object_context_traced_reference_wrapper(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn construct_js_object(isolate: Ptr<Isolate>, global: Ptr<Global<Object>>) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.is_empty(), c"!object.IsEmpty()");
    global.assign(Ptr::to(&mut rt::scoped(Global::with_isolate(isolate, object)).0));
    check!(!global.is_empty(), c"!global->IsEmpty()");
}

pub unsafe fn construct_js_object_traced_reference(isolate: Ptr<Isolate>, handle: Ptr<TracedReference<Object>>) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    check!(!object.base.is_empty(), c"!object.IsEmpty()");
    {
        rt::local!(t, TracedReference<Object>);
        handle.assign_move({
            t.construct_with_isolate(isolate, object);
            t
        });
    }
    check!(!handle.is_empty(), c"!handle->IsEmpty()");
}

pub unsafe fn construct_js_api_object_flag_and_handles(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    flag_and_persistent: Ptr<FlagAndHandles>,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let fun = FunctionTemplate::make(
        isolate,
        Some(simple_callback_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let object = Ptr::to(&mut Ptr::to(&mut fun.get_function(context)).to_local_checked().new_instance(context))
        .to_local_checked();
    check!(!object.base.is_empty(), c"!object.IsEmpty()");
    flag_and_persistent.handle.reset_with_isolate(isolate, object.p());
    check!(!flag_and_persistent.handle.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_api_object_plain_flag_and_handles(p0: *mut Isolate, p1: usize, p2: *mut FlagAndHandles) {
    construct_js_api_object_flag_and_handles(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn construct_js_api_object_traced_reference_wrapper(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    flag_and_persistent: Ptr<TracedReferenceWrapper>,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let fun = FunctionTemplate::make(
        isolate,
        Some(simple_callback_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let object = Ptr::to(&mut Ptr::to(&mut fun.get_function(context)).to_local_checked().new_instance(context))
        .to_local_checked();
    check!(!object.base.is_empty(), c"!object.IsEmpty()");
    flag_and_persistent.handle.reset(isolate, object.p());
    check!(!flag_and_persistent.handle.is_empty(), c"!flag_and_persistent->handle.IsEmpty()");
}

pub unsafe fn construct_js_api_object_plain_traced_reference_wrapper(
    p0: *mut Isolate,
    p1: usize,
    p2: *mut TracedReferenceWrapper,
) {
    construct_js_api_object_traced_reference_wrapper(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SurvivalMode {
    Survives,
    Dies,
}

pub unsafe fn weak_handle_test(
    isolate: Ptr<Isolate>,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: impl Fn(Ptr<FlagAndHandles>) + Copy,
    gc_function: impl Fn() + Copy,
    survives: SurvivalMode,
) {
    rt::object!(manual_gc_scope = ManualGCScope::construct(isolate.cast()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
    rt::known(construct_function)(isolate.raw(), rt::same_bytes(context), fp.p().raw());
    check!(
        is_new_object_in_correct_generation_isolate_global(isolate, fp.handle.p()),
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    fp.handle.set_weak_with_parameter::<FlagAndHandles>(
        fp.p(),
        Some(reset_handle_and_set_flag_plain),
        WeakCallbackType::Parameter,
    );
    fp.flag = false;
    gc_function();
    check_implies!(
        matches!(survives, SurvivalMode::Survives),
        !fp.flag,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    check_implies!(matches!(survives, SurvivalMode::Dies), fp.flag, c"survives == SurvivalMode::kDies implies fp.flag");
}

pub unsafe fn weak_handle_test_2(
    isolate: Ptr<Isolate>,
    construct_function: Option<unsafe fn(*mut Isolate, usize, *mut FlagAndHandles)>,
    modifier_function: impl Fn(Ptr<FlagAndHandles>) + Copy,
    gc_function: impl Fn() + Copy,
    survives: SurvivalMode,
) {
    rt::object!(manual_gc_scope = ManualGCScope::construct(isolate.cast()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
    rt::known(construct_function)(isolate.raw(), rt::same_bytes(context), fp.p().raw());
    check!(
        is_new_object_in_correct_generation_isolate_global(isolate, fp.handle.p()),
        c"IsNewObjectInCorrectGeneration(isolate, fp.handle)"
    );
    fp.handle.set_weak_with_parameter::<FlagAndHandles>(
        fp.p(),
        Some(reset_handle_and_set_flag_plain),
        WeakCallbackType::Parameter,
    );
    fp.flag = false;
    modifier_function(fp.p());
    gc_function();
    check_implies!(
        matches!(survives, SurvivalMode::Survives),
        !fp.flag,
        c"survives == SurvivalMode::kSurvives implies !fp.flag"
    );
    check_implies!(matches!(survives, SurvivalMode::Dies), fp.flag, c"survives == SurvivalMode::kDies implies fp.flag");
}

pub unsafe fn empty_weak_callback(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {}

pub unsafe fn empty_weak_callback_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
    empty_weak_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTest {
    pub base: TestWithContext,
}

rt::derives!(GlobalHandlesTest, base: TestWithContext);

impl GlobalHandlesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn traced_reference_test_with_scavenge(
        &self,
        construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReferenceWrapper)>,
        modifier_function: impl Fn(Ptr<TracedReferenceWrapper>) + Copy,
        survives: SurvivalMode,
    ) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::scoped!(NonRootingEmbedderRootsHandler, roots_handler = NonRootingEmbedderRootsHandler::new());
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .set_embedder_roots_handler(roots_handler.p().cast());
        rt::scoped!(unique_ptr<TracedReferenceWrapper, default_delete<TracedReferenceWrapper>>, fp = make_unique::<_, unique_ptr<TracedReferenceWrapper, default_delete<TracedReferenceWrapper>>>(TracedReferenceWrapper::new()));
        roots_handler.register(fp.get());
        rt::known(construct_function)(isolate.raw(), rt::same_bytes(context), fp.get().raw());
        check!(
            is_new_object_in_correct_generation_isolate_traced_reference(isolate, fp.handle.p()),
            c"IsNewObjectInCorrectGeneration(isolate, fp->handle)"
        );
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        // Scavenge clear properly resets the original handle, so we can check the
        // handle directly here.
        check_implies!(
            matches!(survives, SurvivalMode::Survives),
            !fp.handle.is_empty(),
            c"survives == SurvivalMode::kSurvives implies !fp->handle.IsEmpty()"
        );
        check_implies!(
            matches!(survives, SurvivalMode::Dies),
            fp.handle.is_empty(),
            c"survives == SurvivalMode::kDies implies fp->handle.IsEmpty()"
        );
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .set_embedder_roots_handler(Ptr::null());
    }

    #[inline]
    pub unsafe fn traced_reference_test_with_scavenge_2(
        &self,
        construct_function: Option<unsafe fn(*mut Isolate, usize, *mut TracedReferenceWrapper)>,
        modifier_function: impl Fn(Ptr<TracedReferenceWrapper>) + Copy,
        survives: SurvivalMode,
    ) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::scoped!(NonRootingEmbedderRootsHandler, roots_handler = NonRootingEmbedderRootsHandler::new());
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .set_embedder_roots_handler(roots_handler.p().cast());
        rt::scoped!(unique_ptr<TracedReferenceWrapper, default_delete<TracedReferenceWrapper>>, fp = make_unique::<_, unique_ptr<TracedReferenceWrapper, default_delete<TracedReferenceWrapper>>>(TracedReferenceWrapper::new()));
        roots_handler.register(fp.get());
        rt::known(construct_function)(isolate.raw(), rt::same_bytes(context), fp.get().raw());
        check!(
            is_new_object_in_correct_generation_isolate_traced_reference(isolate, fp.handle.p()),
            c"IsNewObjectInCorrectGeneration(isolate, fp->handle)"
        );
        modifier_function(fp.get());
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        // Scavenge clear properly resets the original handle, so we can check the
        // handle directly here.
        check_implies!(
            matches!(survives, SurvivalMode::Survives),
            !fp.handle.is_empty(),
            c"survives == SurvivalMode::kSurvives implies !fp->handle.IsEmpty()"
        );
        check_implies!(
            matches!(survives, SurvivalMode::Dies),
            fp.handle.is_empty(),
            c"survives == SurvivalMode::kDies implies fp->handle.IsEmpty()"
        );
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .set_embedder_roots_handler(Ptr::null());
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
        type_info: ptr::null(),
        slots: GlobalHandlesTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestEternalHandlesTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestEternalHandlesTest, base: GlobalHandlesTest);

impl GlobalHandlesTestEternalHandlesTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let v8_isolate = isolate.cast::<Isolate>();
        let eternal_handles = isolate.eternal_handles();
        // Create a number of handles that will not be on a block boundary
        let array_length: i32 = 2048 - 1;
        rt::local!(indices, [i32; 2047]);
        rt::local!(eternals, [Eternal<Value>; 2047]);
        rt::construct_array(eternals.cast::<Eternal<Value>>(), rt::len(eternals), |e_1| {
            *e_1.m() = Eternal::<Value>::new()
        });
        check_eq_2!(0, eternal_handles.handles_count(), c"0 == eternal_handles->handles_count()");
        for i in 0..array_length {
            *indices.cast::<i32>().offset(i as isize).m() = -1;
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let object = Object::make(v8_isolate);
            Ptr::to(&mut object.set_u32(
                v8_isolate.get_current_context(),
                i as u32,
                Local::from_local_integer(Integer::make(v8_isolate, i)),
            ))
            .from_just_move();
            // Create with internal api
            eternal_handles.create(
                isolate,
                TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(object.deref()).deref().base.base),
                indices.cast::<i32>().offset(i as isize),
            );
            // Create with external api
            check!(eternals.cast::<Eternal<Value>>().offset(i as isize).is_empty(), c"eternals[i].IsEmpty()");
            eternals.cast::<Eternal<Value>>().offset(i as isize).set(v8_isolate, object);
            check!(!eternals.cast::<Eternal<Value>>().offset(i as isize).is_empty(), c"!eternals[i].IsEmpty()");
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(isolate.heap_mut())
            );
            invoke_memory_reducing_major_gcs(isolate);
        }
        for i in 0..array_length {
            for j in 0..2i32 {
                let _scope = rt::scoped(handles::HandleScope::new(isolate));
                let local: Local<Value> = if j == 0 {
                    // Test internal api
                    Utils::to_local::<objects::Object, _, Value>(
                        eternal_handles.get(*indices.cast::<i32>().offset(i as isize)),
                    )
                } else {
                    // Test external api
                    eternals.cast::<Eternal<Value>>().offset(i as isize).get(v8_isolate)
                };
                let object = Local::<Object>::cast(local);
                let value = Ptr::to(&mut object.get_u32(v8_isolate.get_current_context(), i as u32)).to_local_checked();
                check!(value.is_int32(), c"value->IsInt32()");
                check_eq!(
                    i,
                    Ptr::to(&mut value.int32_value(v8_isolate.get_current_context())).from_just_move(),
                    c"i == value->Int32Value(v8_isolate->GetCurrentContext()).FromJust()"
                );
            }
        }
        check_eq_2!(
            2 * array_length,
            eternal_handles.handles_count(),
            c"2 * kArrayLength == eternal_handles->handles_count()"
        );
        // Create an eternal via the constructor
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let object = Object::make(v8_isolate);
            rt::local!(eternal = Eternal::<Object>::construct(v8_isolate, object));
            check!(!eternal.is_empty(), c"!eternal.IsEmpty()");
            check!(object.eq(Ptr::to(&mut eternal.get(v8_isolate))), c"object == eternal.Get(v8_isolate)");
        }
        check_eq_2!(
            2 * array_length + 1,
            eternal_handles.handles_count(),
            c"2 * kArrayLength + 1 == eternal_handles->handles_count()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"EternalHandles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 191), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestEternalHandlesTest>(TestFactoryImpl::<GlobalHandlesTestEternalHandlesTest>::new_global_handles_test_eternal_handles_test())).0).release().cast())
    };
}

impl GlobalHandlesTestEternalHandlesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_ETERNAL_HANDLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestEternalHandlesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestStrongGlobalHandlesTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestStrongGlobalHandlesTest, base: GlobalHandlesTest);

impl GlobalHandlesTestStrongGlobalHandlesTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let global_handles = isolate.global_handles();
        let h1: Handle<objects::Object>;
        let h2: Handle<objects::Object>;
        let h3: Handle<objects::Object>;
        let h4: Handle<objects::Object>;
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let i = DirectHandle::<objects::Object, Handle<objects::Object>>::from_handle_string(
                factory.new_string_from_static_chars::<5>(Ptr::new(rt::literal(b"fisk\0")), AllocationType::Young),
            );
            let u = DirectHandle::<objects::Object, Handle<objects::Object>>::from_handle_number(
                factory.new_number_young(1.12344),
            );
            h1 = global_handles.create_object(i.deref_object());
            h2 = global_handles.create_object(u.deref_object());
            h3 = global_handles.create_object(i.deref_object());
            h4 = global_handles.create_object(u.deref_object());
        }
        // After GC, objects should survive.
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        expect_true!(
            is_string(h1.deref_object()),
            c"../../test/unittests/heap/global-handles-unittest.cc",
            c"IsString(*h1)",
            286
        );
        expect_true!(
            is_heap_number(h2.deref_object()),
            c"../../test/unittests/heap/global-handles-unittest.cc",
            c"IsHeapNumber(*h2)",
            287
        );
        expect_true!(
            is_string(h3.deref_object()),
            c"../../test/unittests/heap/global-handles-unittest.cc",
            c"IsString(*h3)",
            288
        );
        expect_true!(
            is_heap_number(h4.deref_object()),
            c"../../test/unittests/heap/global-handles-unittest.cc",
            c"IsHeapNumber(*h4)",
            289
        );
        expect_eq!(
            Ptr::to(&mut h3.deref_object()),
            Ptr::to(&mut h1.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*h3",
            c"*h1",
            c"../../test/unittests/heap/global-handles-unittest.cc",
            291
        );
        GlobalHandles::destroy_with_location(h1.location());
        GlobalHandles::destroy_with_location(h3.location());
        expect_eq!(
            Ptr::to(&mut h4.deref_object()),
            Ptr::to(&mut h2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*h4",
            c"*h2",
            c"../../test/unittests/heap/global-handles-unittest.cc",
            295
        );
        GlobalHandles::destroy_with_location(h2.location());
        GlobalHandles::destroy_with_location(h4.location());
    }
}

pub static GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_strong_global_handles_test_test_info() {
    *GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrongGlobalHandles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 261), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestStrongGlobalHandlesTest>(TestFactoryImpl::<GlobalHandlesTestStrongGlobalHandlesTest>::new_global_handles_test_strong_global_handles_test())).0).release().cast())
    };
}

impl GlobalHandlesTestStrongGlobalHandlesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_STRONG_GLOBAL_HANDLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestStrongGlobalHandlesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestPersistentBaseGetLocalTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestPersistentBaseGetLocalTest, base: GlobalHandlesTest);

impl GlobalHandlesTestPersistentBaseGetLocalTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let o = Object::make(isolate);
        check!(!o.base.is_empty(), c"!o.IsEmpty()");
        rt::scoped!(Persistent<Object>, p = Persistent::with_isolate(isolate, o));
        check!(o.eq(Ptr::to(&mut p.get(isolate))), c"o == p.Get(isolate)");
        check!(
            Local::make_persistent_base(isolate, p.base.p()).eq(Ptr::to(&mut p.get(isolate))),
            c"v8::Local<v8::Object>::New(isolate, p) == p.Get(isolate)"
        );
        rt::scoped!(Global<Object>, g = Global::with_isolate(isolate, o));
        check!(o.eq(Ptr::to(&mut g.get(isolate))), c"o == g.Get(isolate)");
        check!(
            Local::make_persistent_base(isolate, g.base.p()).eq(Ptr::to(&mut g.get(isolate))),
            c"v8::Local<v8::Object>::New(isolate, g) == g.Get(isolate)"
        );
    }
}

pub static GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_persistent_base_get_local_test_test_info() {
    *GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PersistentBaseGetLocal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 300)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 300), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 300), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestPersistentBaseGetLocalTest>(TestFactoryImpl::<GlobalHandlesTestPersistentBaseGetLocalTest>::new_global_handles_test_persistent_base_get_local_test())).0).release().cast())
    };
}

impl GlobalHandlesTestPersistentBaseGetLocalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_PERSISTENT_BASE_GET_LOCAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestPersistentBaseGetLocalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakPersistentSmiTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakPersistentSmiTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakPersistentSmiTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let n = Number::make_i32(isolate, 0);
        rt::scoped!(Global<Number>, g = Global::with_isolate(isolate, n));
        // Should not crash.
        g.set_weak_with_parameter_void(Ptr::null(), Some(empty_weak_callback_plain), WeakCallbackType::Parameter);
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_persistent_smi_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakPersistentSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 315)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 315), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakPersistentSmiTest>(TestFactoryImpl::<GlobalHandlesTestWeakPersistentSmiTest>::new_global_handles_test_weak_persistent_smi_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakPersistentSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_WEAK_PERSISTENT_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestWeakPersistentSmiTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestPhantomHandlesWithoutCallbacksTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestPhantomHandlesWithoutCallbacksTest, base: GlobalHandlesTest);

impl GlobalHandlesTestPhantomHandlesWithoutCallbacksTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        rt::scoped!(Global<Object>, g1 = Global::<Object>::new());
        rt::scoped!(Global<Object>, g2 = Global::<Object>::new());
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            g1.reset_with_isolate(isolate, Ptr::to(&mut Object::make(isolate)));
            g1.set_weak();
            g2.reset_with_isolate(isolate, Ptr::to(&mut Object::make(isolate)));
            g2.set_weak();
        }
        check!(!g1.is_empty(), c"!g1.IsEmpty()");
        check!(!g2.is_empty(), c"!g2.IsEmpty()");
        invoke_memory_reducing_major_gcs(TestWithIsolate::i_isolate(self));
        check!(g1.is_empty(), c"g1.IsEmpty()");
        check!(g2.is_empty(), c"g2.IsEmpty()");
    }
}

pub static GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_global_handles_test_phantom_handles_without_callbacks_test_test_info() {
    *GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhantomHandlesWithoutCallbacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 327), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestPhantomHandlesWithoutCallbacksTest>(TestFactoryImpl::<GlobalHandlesTestPhantomHandlesWithoutCallbacksTest>::new_global_handles_test_phantom_handles_without_callbacks_test())).0).release().cast())
    };
}

impl GlobalHandlesTestPhantomHandlesWithoutCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_PHANTOM_HANDLES_WITHOUT_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestPhantomHandlesWithoutCallbacksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        weak_handle_test(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_object_plain_flag_and_handles),
            |fp: Ptr<FlagAndHandles>| {},
            move || {
                TestWithIsolate::invoke_minor_gc(self, Ptr::null());
            },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_scavenge_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSObjectDiesOnScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 347), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest>::new_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_scavenge_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_SCAVENGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnScavengeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(manual_gc = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        self.traced_reference_test_with_scavenge(
            Some(construct_js_object_plain_traced_reference_wrapper),
            |fp: Ptr<TracedReferenceWrapper>| {},
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_to_unmodified_js_object_survives_scavenge_test_test_info() {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceToUnmodifiedJSObjectSurvivesScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 360)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 360), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 360), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest>(TestFactoryImpl::<GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest>::new_global_handles_test_traced_reference_to_unmodified_js_object_survives_scavenge_test())).0).release().cast())
    };
}

impl GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_SCAVENGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestTracedReferenceToUnmodifiedJSObjectSurvivesScavengeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest {
    pub unsafe fn test_body(&self) {
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        weak_handle_test(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_object_plain_flag_and_handles),
            |fp: Ptr<FlagAndHandles>| {},
            move || {
                TestWithIsolate::invoke_major_gc(self, Ptr::null());
            },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_mark_compact_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSObjectDiesOnMarkCompact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 369), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest>::new_global_handles_test_weak_handle_to_unmodified_js_object_dies_on_mark_compact_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_DIES_ON_MARK_COMPACT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectDiesOnMarkCompactTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest {
    pub unsafe fn test_body(&self) {
        weak_handle_test_2(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_object_plain_flag_and_handles),
            move |fp: Ptr<FlagAndHandles>| {
                fp.m().local = Local::make_persistent_base(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    fp.handle.base.p(),
                );
            },
            move || {
                TestWithIsolate::invoke_major_gc(self, Ptr::null());
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_object_survives_mark_compact_when_in_handle_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 381), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest>::new_global_handles_test_weak_handle_to_unmodified_js_object_survives_mark_compact_when_in_handle_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GlobalHandlesTestWeakHandleToUnmodifiedJSObjectSurvivesMarkCompactWhenInHandleTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        weak_handle_test(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_api_object_plain_flag_and_handles),
            |fp: Ptr<FlagAndHandles>| {},
            move || {
                TestWithIsolate::invoke_minor_gc(self, Ptr::null());
            },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_scavenge_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSApiObjectDiesOnScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 390)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 390), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 390), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_scavenge_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_SCAVENGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnScavengeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(manual_gc = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let weakmap = isolate.factory().new_js_weak_map();
        self.traced_reference_test_with_scavenge_2(
            Some(construct_js_api_object_plain_traced_reference_wrapper),
            move |fp: Ptr<TracedReferenceWrapper>| {
                let _scope_2 = rt::scoped(HandleScope::new(WithIsolateMixin::<
                    TestWithPlatform,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(self)));
                let key = Utils::open_direct_handle_object(
                    fp.handle
                        .get(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                            self,
                        ))
                        .deref(),
                );
                let smi = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(23), isolate);
                let hash =
                    objects::Object::get_or_create_hash(TaggedObject::from_tagged_impl(key.deref().base.base), isolate)
                        .value();
                JSWeakCollection::set(
                    <DirectHandle<JSWeakCollection>>::from_handle_js_weak_map(weakmap),
                    DirectHandle::from_direct_handle_js_receiver(key),
                    DirectHandle::from_direct_handle_smi(smi),
                    hash,
                );
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_to_js_api_object_with_identity_hash_survives_scavenge_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceToJSApiObjectWithIdentityHashSurvivesScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 404), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest>(TestFactoryImpl::<GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest>::new_global_handles_test_traced_reference_to_js_api_object_with_identity_hash_survives_scavenge_test())).0).release().cast())
    };
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_IDENTITY_HASH_SURVIVES_SCAVENGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GlobalHandlesTestTracedReferenceToJSApiObjectWithIdentityHashSurvivesScavengeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        weak_handle_test_2(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_api_object_plain_flag_and_handles),
            move |fp: Ptr<FlagAndHandles>| {
                fp.m().local = Local::make_persistent_base(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    fp.handle.base.p(),
                );
            },
            move || {
                TestWithIsolate::invoke_minor_gc(self, Ptr::null());
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_scavenge_when_in_handle_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 426)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 426), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_scavenge_when_in_handle_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_SCAVENGE_WHEN_IN_HANDLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesScavengeWhenInHandleTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest {
    pub unsafe fn test_body(&self) {
        // We need to invoke GC without stack, otherwise the object may survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        weak_handle_test(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_api_object_plain_flag_and_handles),
            |fp: Ptr<FlagAndHandles>| {},
            move || {
                TestWithIsolate::invoke_major_gc(self, Ptr::null());
            },
            SurvivalMode::Dies,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_mark_compact_test_test_info() {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 437)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 437), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 437), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_dies_on_mark_compact_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_DIES_ON_MARK_COMPACT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectDiesOnMarkCompactTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest, base: GlobalHandlesTest);

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest {
    pub unsafe fn test_body(&self) {
        weak_handle_test_2(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Some(construct_js_api_object_plain_flag_and_handles),
            move |fp: Ptr<FlagAndHandles>| {
                fp.m().local = Local::make_persistent_base(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    fp.handle.base.p(),
                );
            },
            move || {
                TestWithIsolate::invoke_major_gc(self, Ptr::null());
            },
            SurvivalMode::Survives,
        );
    }
}

pub static GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_mark_compact_when_in_handle_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 449)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 449), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 449), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest>(TestFactoryImpl::<GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest>::new_global_handles_test_weak_handle_to_unmodified_js_api_object_survives_mark_compact_when_in_handle_test())).0).release().cast())
    };
}

impl GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_WEAK_HANDLE_TO_UNMODIFIED_JS_API_OBJECT_SURVIVES_MARK_COMPACT_WHEN_IN_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: GlobalHandlesTestWeakHandleToUnmodifiedJSApiObjectSurvivesMarkCompactWhenInHandleTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let handle = TracedReference::<Object>::new();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // Create an API object which does not have the same map as constructor.
            let function_template = FunctionTemplate::make(
                isolate,
                None,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            );
            let instance_t = function_template.instance_template();
            instance_t.set_isolate(isolate, c"a".p(), Local::from_local_number(Number::make_i32(isolate, 10)), NONE);
            let function = Ptr::to(&mut function_template.get_function(self.v8_context())).to_local_checked();
            let i = Ptr::to(&mut function.new_instance(self.v8_context())).to_local_checked();
            handle.reset(isolate, i.p());
        }
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        check!(!handle.is_empty(), c"!handle.IsEmpty()");
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_to_js_api_object_with_modified_map_survives_scavenge_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceToJSApiObjectWithModifiedMapSurvivesScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 459)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 459), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 459), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest>(TestFactoryImpl::<GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest>::new_global_handles_test_traced_reference_to_js_api_object_with_modified_map_survives_scavenge_test())).0).release().cast())
    };
}

impl GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TO_JS_API_OBJECT_WITH_MODIFIED_MAP_SURVIVES_SCAVENGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GlobalHandlesTestTracedReferenceToJSApiObjectWithModifiedMapSurvivesScavengeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let handle = TracedReference::<Object>::new();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // Create an API object which has elements.
            let function_template = FunctionTemplate::make(
                isolate,
                None,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            );
            let instance_t = function_template.instance_template();
            instance_t.set_isolate(isolate, c"1".p(), Local::from_local_number(Number::make_i32(isolate, 10)), NONE);
            instance_t.set_isolate(isolate, c"2".p(), Local::from_local_number(Number::make_i32(isolate, 10)), NONE);
            let function = Ptr::to(&mut function_template.get_function(self.v8_context())).to_local_checked();
            let i = Ptr::to(&mut function.new_instance(self.v8_context())).to_local_checked();
            handle.reset(isolate, i.p());
        }
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        check!(!handle.is_empty(), c"!handle.IsEmpty()");
    }
}

pub static GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_traced_reference_tojs_api_object_with_elements_survives_scavenge_test_test_info()
 {
    *GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceTOJsApiObjectWithElementsSurvivesScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 481), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest>(TestFactoryImpl::<GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest>::new_global_handles_test_traced_reference_tojs_api_object_with_elements_survives_scavenge_test())).0).release().cast())
    };
}

impl GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_HANDLES_TEST_TRACED_REFERENCE_TOJS_API_OBJECT_WITH_ELEMENTS_SURVIVES_SCAVENGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestTracedReferenceTOJsApiObjectWithElementsSurvivesScavengeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn force_minor_gc2(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().m().flag = true;
    invoke_minor_gc(data.get_isolate().cast());
}

pub unsafe fn force_minor_gc2_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) { force_minor_gc2(Ptr::new(p0)) }

pub unsafe fn force_minor_gc1(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().handle.reset();
    data.set_second_pass_callback(Some(force_minor_gc2_plain));
}

pub unsafe fn force_minor_gc1_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) { force_minor_gc1(Ptr::new(p0)) }

pub unsafe fn force_major_gc2(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().m().flag = true;
    invoke_major_gc(data.get_isolate().cast());
}

pub unsafe fn force_major_gc2_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) { force_major_gc2(Ptr::new(p0)) }

pub unsafe fn force_major_gc1(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().handle.reset();
    data.set_second_pass_callback(Some(force_major_gc2_plain));
}

pub unsafe fn force_major_gc1_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) { force_major_gc1(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestGCFromWeakCallbacksTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestGCFromWeakCallbacksTest, base: GlobalHandlesTest);

impl GlobalHandlesTestGCFromWeakCallbacksTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        if FlagValues::SINGLE_GENERATION.to_value() {
            rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
            construct_js_api_object_flag_and_handles(isolate, context, fp.p());
            check_implies!(
                !FlagValues::SINGLE_GENERATION.to_value(),
                !in_young_generation(isolate, fp.handle.p()),
                c"!v8_flags.single_generation implies !InYoungGeneration(isolate, fp.handle)"
            );
            fp.flag = false;
            fp.handle.set_weak_with_parameter::<FlagAndHandles>(
                fp.p(),
                Some(force_major_gc1_plain),
                WeakCallbackType::Parameter,
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
            TestWithIsolate::empty_message_queues(self);
            check!(fp.flag, c"fp.flag");
            return;
        }
        let mut gc_forcing_callback: [Option<unsafe fn(*const WeakCallbackInfo<FlagAndHandles>)>;
            NUMBER_OF_GC_TYPES as usize] = [Some(force_minor_gc1_plain), Some(force_major_gc1_plain)];
        rt::scoped!(
            [function_6; NUMBER_OF_GC_TYPES as usize],
            invoke_gc = [
                rt::function!(move || {
                    TestWithIsolate::invoke_minor_gc(self, Ptr::null());
                }),
                rt::function!(move || {
                    TestWithIsolate::invoke_major_gc(self, Ptr::null());
                })
            ]
        );
        for outer_gc in 0..NUMBER_OF_GC_TYPES {
            for inner_gc in 0..NUMBER_OF_GC_TYPES {
                rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
                construct_js_api_object_flag_and_handles(isolate, context, fp.p());
                check!(in_young_generation(isolate, fp.handle.p()), c"InYoungGeneration(isolate, fp.handle)");
                fp.flag = false;
                fp.handle.set_weak_with_parameter::<FlagAndHandles>(
                    fp.p(),
                    *gc_forcing_callback
                        .p()
                        .cast::<Option<unsafe fn(*const WeakCallbackInfo<FlagAndHandles>)>>()
                        .offset(inner_gc as isize),
                    WeakCallbackType::Parameter,
                );
                invoke_gc.p().cast::<function_6>().offset(outer_gc as isize).call();
                TestWithIsolate::empty_message_queues(self);
                check!(fp.flag, c"fp.flag");
            }
        }
    }
}

pub static GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_gc_from_weak_callbacks_test_test_info() {
    *GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"GCFromWeakCallbacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 528), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestGCFromWeakCallbacksTest>(TestFactoryImpl::<GlobalHandlesTestGCFromWeakCallbacksTest>::new_global_handles_test_gc_from_weak_callbacks_test())).0).release().cast())
    };
}

pub const NUMBER_OF_GC_TYPES: i32 = 2;

impl GlobalHandlesTestGCFromWeakCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_GC_FROM_WEAK_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestGCFromWeakCallbacksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn second_pass_callback(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().m().flag = true;
}

pub unsafe fn second_pass_callback_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) {
    second_pass_callback(Ptr::new(p0))
}

pub unsafe fn first_pass_callback(data: Ptr<WeakCallbackInfo<FlagAndHandles>>) {
    data.get_parameter().handle.reset();
    data.set_second_pass_callback(Some(second_pass_callback_plain));
}

pub unsafe fn first_pass_callback_plain(p0: *const WeakCallbackInfo<FlagAndHandles>) {
    first_pass_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestSecondPassPhantomCallbacksTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestSecondPassPhantomCallbacksTest, base: GlobalHandlesTest);

impl GlobalHandlesTestSecondPassPhantomCallbacksTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::scoped!(FlagAndHandles, fp = FlagAndHandles::new());
        construct_js_api_object_flag_and_handles(isolate, context, fp.p());
        fp.flag = false;
        fp.handle.set_weak_with_parameter::<FlagAndHandles>(
            fp.p(),
            Some(first_pass_callback_plain),
            WeakCallbackType::Parameter,
        );
        check!(!fp.flag, c"!fp.flag");
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check!(fp.flag, c"fp.flag");
    }
}

pub static GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_global_handles_test_second_pass_phantom_callbacks_test_test_info() {
    *GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"SecondPassPhantomCallbacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 587)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 587), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 587), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestSecondPassPhantomCallbacksTest>(TestFactoryImpl::<GlobalHandlesTestSecondPassPhantomCallbacksTest>::new_global_handles_test_second_pass_phantom_callbacks_test())).0).release().cast())
    };
}

impl GlobalHandlesTestSecondPassPhantomCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_SECOND_PASS_PHANTOM_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestSecondPassPhantomCallbacksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestMoveStrongGlobalTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestMoveStrongGlobalTest, base: GlobalHandlesTest);

impl GlobalHandlesTestMoveStrongGlobalTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()).cast::<Global<Object>>(), Global::<Object>::new());
        construct_js_object(isolate, global);
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        rt::object!(global2 = Global::<Object>::construct_move(global));
        if !global.is_null() {
            global.destroy();
            rt::operator_delete(global.cast::<rt::c_void>());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
    }
}

pub static GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_move_strong_global_test_test_info() {
    *GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveStrongGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 604)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 604), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 604), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestMoveStrongGlobalTest>(TestFactoryImpl::<GlobalHandlesTestMoveStrongGlobalTest>::new_global_handles_test_move_strong_global_test())).0).release().cast())
    };
}

impl GlobalHandlesTestMoveStrongGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_MOVE_STRONG_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestMoveStrongGlobalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestMoveWeakGlobalTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestMoveWeakGlobalTest, base: GlobalHandlesTest);

impl GlobalHandlesTestMoveWeakGlobalTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()).cast::<Global<Object>>(), Global::<Object>::new());
        construct_js_object(isolate, global);
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        global.set_weak();
        rt::object!(global2 = Global::<Object>::construct_move(global));
        if !global.is_null() {
            global.destroy();
            rt::operator_delete(global.cast::<rt::c_void>());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
    }
}

pub static GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_move_weak_global_test_test_info() {
    *GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveWeakGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 616)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 616), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 616), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestMoveWeakGlobalTest>(TestFactoryImpl::<GlobalHandlesTestMoveWeakGlobalTest>::new_global_handles_test_move_weak_global_test())).0).release().cast())
    };
}

impl GlobalHandlesTestMoveWeakGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_MOVE_WEAK_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestMoveWeakGlobalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTotalSizeRegularNodeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestTotalSizeRegularNodeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestTotalSizeRegularNodeTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // This is not necessarily zero, if the implementation of tests uses global
        // handles.
        let initial_total = TestWithIsolate::i_isolate(self).global_handles().total_size();
        let initial_used = TestWithIsolate::i_isolate(self).global_handles().used_size();
        let global =
            rt::new_at(rt::operator_new(size_of::<Global<Object>>()).cast::<Global<Object>>(), Global::<Object>::new());
        check_eq!(
            TestWithIsolate::i_isolate(self).global_handles().total_size(),
            initial_total,
            c"i_isolate()->global_handles()->TotalSize() == initial_total"
        );
        check_eq!(
            TestWithIsolate::i_isolate(self).global_handles().used_size(),
            initial_used,
            c"i_isolate()->global_handles()->UsedSize() == initial_used"
        );
        construct_js_object(isolate, global);
        check_ge!(
            TestWithIsolate::i_isolate(self).global_handles().total_size(),
            initial_total,
            c"i_isolate()->global_handles()->TotalSize() >= initial_total"
        );
        check_gt!(
            TestWithIsolate::i_isolate(self).global_handles().used_size(),
            initial_used,
            c"i_isolate()->global_handles()->UsedSize() > initial_used"
        );
        if !global.is_null() {
            global.destroy();
            rt::operator_delete(global.cast::<rt::c_void>());
        }
        check_ge!(
            TestWithIsolate::i_isolate(self).global_handles().total_size(),
            initial_total,
            c"i_isolate()->global_handles()->TotalSize() >= initial_total"
        );
        check_eq!(
            TestWithIsolate::i_isolate(self).global_handles().used_size(),
            initial_used,
            c"i_isolate()->global_handles()->UsedSize() == initial_used"
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_total_size_regular_node_test_test_info() {
    *GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"TotalSizeRegularNode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 629)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 629), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 629), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestTotalSizeRegularNodeTest>(TestFactoryImpl::<GlobalHandlesTestTotalSizeRegularNodeTest>::new_global_handles_test_total_size_regular_node_test())).0).release().cast())
    };
}

impl GlobalHandlesTestTotalSizeRegularNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_TOTAL_SIZE_REGULAR_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestTotalSizeRegularNodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesTestTotalSizeTracedNodeTest {
    pub base: GlobalHandlesTest,
}

rt::derives!(GlobalHandlesTestTotalSizeTracedNodeTest, base: GlobalHandlesTest);

impl GlobalHandlesTestTotalSizeTracedNodeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        rt::object!(manual_gc = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let handle = rt::new_at(
            rt::operator_new(size_of::<TracedReference<Object>>()).cast::<TracedReference<Object>>(),
            TracedReference::<Object>::new(),
        );
        check_eq_3!(
            TestWithIsolate::i_isolate(self).traced_handles().total_size_bytes(),
            0,
            c"i_isolate()->traced_handles()->total_size_bytes() == 0"
        );
        check_eq_3!(
            TestWithIsolate::i_isolate(self).traced_handles().used_size_bytes(),
            0,
            c"i_isolate()->traced_handles()->used_size_bytes() == 0"
        );
        construct_js_object_traced_reference(isolate, handle);
        check_gt_2!(
            TestWithIsolate::i_isolate(self).traced_handles().total_size_bytes(),
            0,
            c"i_isolate()->traced_handles()->total_size_bytes() > 0"
        );
        check_gt_2!(
            TestWithIsolate::i_isolate(self).traced_handles().used_size_bytes(),
            0,
            c"i_isolate()->traced_handles()->used_size_bytes() > 0"
        );
        if !handle.is_null() {
            rt::operator_delete(handle.cast::<rt::c_void>());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_gt_2!(
            TestWithIsolate::i_isolate(self).traced_handles().total_size_bytes(),
            0,
            c"i_isolate()->traced_handles()->total_size_bytes() > 0"
        );
        check_eq_3!(
            TestWithIsolate::i_isolate(self).traced_handles().used_size_bytes(),
            0,
            c"i_isolate()->traced_handles()->used_size_bytes() == 0"
        );
    }
}

pub static GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_global_handles_test_total_size_traced_node_test_test_info() {
    *GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"TotalSizeTracedNode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/global-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 649)).0), get_type_id_global_handles_test(), SuiteApiResolver::<GlobalHandlesTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 649), SuiteApiResolver::<GlobalHandlesTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/global-handles-unittest.cc".p(), 649), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalHandlesTestTotalSizeTracedNodeTest>(TestFactoryImpl::<GlobalHandlesTestTotalSizeTracedNodeTest>::new_global_handles_test_total_size_traced_node_test())).0).release().cast())
    };
}

impl GlobalHandlesTestTotalSizeTracedNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GlobalHandlesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_HANDLES_TEST_TOTAL_SIZE_TRACED_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GlobalHandlesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalHandlesTestTotalSizeTracedNodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
