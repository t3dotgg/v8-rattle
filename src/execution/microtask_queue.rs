// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/microtask-queue.cc, src/execution/microtask-queue.h

use crate::include::{v8_isolate, v8_microtask_queue};
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_internal::{MICROTASK_CALLBACK_DATA_TAG, MICROTASK_CALLBACK_TAG};
use crate::include::v8_isolate::SuppressMicrotaskExecutionScope;
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotasksScopeType;
use crate::lib::algorithm::find_ptr_wrap_iter_3;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::optional::{OptionalFnPair, OptionalMicrotasksScope, __optional_destruct_base, __optional_storage_base};
use crate::lib::vector::VectorFn_3;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::common::globals::AllocationType;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::EnteredContextRewindScope;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_async_resume_task_heap_object, is_callable_task, is_js_bound_function, is_js_function,
    is_js_generator_object, is_promise_reaction_job_task_heap_object, is_script_heap_object,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::promise::PromiseReactionJobTask;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueue {
    pub base: v8_microtask_queue::MicrotaskQueue,
    /// A ring buffer to hold Microtask instances.
    /// ring_buffer[(start + i) % capacity] contains |i|th Microtask for each
    /// |i| in [0, size).
    pub size: isize,
    pub capacity: isize,
    pub start: isize,
    pub ring_buffer: Ptr<usize>,
    /// The number of finished microtask.
    pub finished_microtask_count: isize,
    pub microtasks_depth: i32,
    pub microtasks_suppressions: i32,
    pub microtasks_policy: MicrotasksPolicy,
    pub is_running_microtasks: bool,
    pub is_running_completed_callbacks: bool,
    pub microtasks_completed_callbacks: VectorFn_3,
    pub microtasks_completed_callbacks_cow: OptionalFnPair,
}

rt::derives!(MicrotaskQueue, base: v8_microtask_queue::MicrotaskQueue);

impl MicrotaskQueue {
    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { c"MicrotaskQueue".p() }

    pub unsafe fn call_enqueue_microtask_plain(p0: *mut Isolate, p1: isize, p2: usize) -> usize {
        Self::call_enqueue_microtask(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn perform_checkpoint(&self, isolate: Ptr<v8_isolate::Isolate>) {
        if !self.should_perform_checkpoint(isolate) {
            return;
        }
        self.perform_checkpoint_internal(isolate);
    }

    #[inline]
    pub unsafe fn is_running_microtasks(&self) -> bool { self.is_running_microtasks }

    /// Microtasks scope depth represents nested scopes controlling microtasks
    /// invocation, which happens when depth reaches zero.
    #[inline]
    pub unsafe fn increment_microtasks_scope_depth(&self) {
        self.m().microtasks_depth = self.microtasks_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn decrement_microtasks_scope_depth(&self) {
        self.m().microtasks_depth = self.microtasks_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn get_microtasks_scope_depth(&self) -> i32 { self.microtasks_depth }

    /// Possibly nested microtasks suppression scopes prevent microtasks
    /// from running.
    #[inline]
    pub unsafe fn increment_microtasks_suppressions(&self) {
        self.m().microtasks_suppressions = self.microtasks_suppressions.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn decrement_microtasks_suppressions(&self) {
        self.m().microtasks_suppressions = self.microtasks_suppressions.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn has_microtasks_suppressions(&self) -> bool { self.microtasks_suppressions != 0 }

    #[inline]
    pub unsafe fn set_microtasks_policy(&self, microtasks_policy: MicrotasksPolicy) {
        self.m().microtasks_policy = microtasks_policy;
    }

    #[inline]
    pub unsafe fn microtasks_policy(&self) -> MicrotasksPolicy { self.microtasks_policy }

    /// v8::MicrotaskQueue implementation of the above.
    #[inline]
    pub unsafe fn set_microtasks_policy_2(&self, policy: MicrotasksPolicy) { self.set_microtasks_policy(policy); }

    #[inline]
    pub unsafe fn get_microtasks_policy(&self) -> MicrotasksPolicy { self.microtasks_policy() }

    #[inline]
    pub unsafe fn capacity(&self) -> isize { self.capacity }

    #[inline]
    pub unsafe fn size(&self) -> isize { self.size }

    #[inline]
    pub unsafe fn start(&self) -> isize { self.start }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueue),
    pub delete: unsafe fn(*mut MicrotaskQueue),
    pub get_human_readable_name: unsafe fn(*const MicrotaskQueue) -> *const i8,
    pub trace: unsafe fn(*const MicrotaskQueue, *mut Visitor),
    pub enqueue_microtask: unsafe fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate, usize),
    pub enqueue_microtask_2:
        unsafe fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub enqueue_microtask_3: unsafe fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate, Option<unsafe fn(usize)>, usize),
    pub add_microtasks_completed_callback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub remove_microtasks_completed_callback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub perform_checkpoint: unsafe fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate),
    pub is_running_microtasks: unsafe fn(*const MicrotaskQueue) -> bool,
    pub get_microtasks_scope_depth: unsafe fn(*const MicrotaskQueue) -> i32,
    pub set_microtasks_policy: unsafe fn(*mut MicrotaskQueue, i32),
    pub get_microtasks_policy: unsafe fn(*const MicrotaskQueue) -> i32,
}

#[cfg(not(feature = "libv8.so"))]
pub static MICROTASK_QUEUE_VTABLE: rt::Const<(rt::VTable<MicrotaskQueueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MicrotaskQueueVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<v8_microtask_queue::MicrotaskQueue>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        enqueue_microtask: |p0, p1, p2| unsafe { (*p0).enqueue_microtask_isolate(Ptr::new(p1), rt::same_bytes(p2)) },
        enqueue_microtask_2: |p0, p1, p2, p3| unsafe {
            (*p0).enqueue_microtask_isolate_fn(Ptr::new(p1), p2, Ptr::new(p3))
        },
        enqueue_microtask_3: |p0, p1, p2, p3| unsafe {
            (*p0).enqueue_microtask_isolate_fn_data(Ptr::new(p1), p2, rt::same_bytes(p3))
        },
        add_microtasks_completed_callback: |p0, p1, p2| unsafe {
            (*p0).add_microtasks_completed_callback(p1, Ptr::new(p2))
        },
        remove_microtasks_completed_callback: |p0, p1, p2| unsafe {
            (*p0).remove_microtasks_completed_callback(p1, Ptr::new(p2))
        },
        perform_checkpoint: |p0, p1| unsafe { (*p0).perform_checkpoint(Ptr::new(p1)) },
        is_running_microtasks: |p0| unsafe { (*p0).is_running_microtasks() },
        get_microtasks_scope_depth: |p0| unsafe { (*p0).get_microtasks_scope_depth() },
        set_microtasks_policy: |p0, p1| unsafe { (*p0).set_microtasks_policy_2(MicrotasksPolicy::from_raw(p1)) },
        get_microtasks_policy: |p0| unsafe { (*p0).get_microtasks_policy() as i32 },
    },
},));

pub static RING_BUFFER_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, ring_buffer));

pub static CAPACITY_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, capacity));

pub static SIZE_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, size));

pub static START_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(MicrotaskQueue, start));

pub static FINISHED_MICROTASK_COUNT_OFFSET: rt::Const<usize> =
    rt::Const::new(offset_of!(MicrotaskQueue, finished_microtask_count));

pub static MINIMUM_CAPACITY: rt::Const<isize> = rt::Const::new(8);

impl MicrotaskQueue {
    pub unsafe fn set_up_default_microtask_queue(isolate: Ptr<Isolate>) {
        rt::dcheck!(isolate.default_microtask_queue().is_null());
        let handle = isolate.heap_mut().cpp_heap().get_allocation_handle();
        let microtask_queue = make_garbage_collected::<Self>(handle);
        isolate.register_microtask_queue(microtask_queue);
        isolate.set_default_microtask_queue(microtask_queue);
    }

    pub unsafe fn make(isolate: Ptr<Isolate>) -> Ptr<Self> {
        rt::dcheck!(!isolate.default_microtask_queue().is_null());
        let handle = isolate.heap_mut().cpp_heap().get_allocation_handle();
        let microtask_queue = make_garbage_collected::<Self>(handle);
        isolate.register_microtask_queue(microtask_queue);
        microtask_queue
    }

    pub unsafe fn construct(&self) {
        *self.p().cast::<v8_microtask_queue::MicrotaskQueue>().m() = v8_microtask_queue::MicrotaskQueue::new();
        self.m().vptr = Ptr::new(rt::table!(MICROTASK_QUEUE_VTABLE));
        self.m().size = 0;
        self.m().capacity = 0;
        self.m().start = 0;
        self.m().ring_buffer = Ptr::null();
        self.m().finished_microtask_count = 0;
        self.m().microtasks_depth = 0;
        self.m().microtasks_suppressions = 0;
        self.m().microtasks_policy = MicrotasksPolicy::Auto;
        self.m().is_running_microtasks = false;
        self.m().is_running_completed_callbacks = false;
        self.m().microtasks_completed_callbacks = VectorFn_3::new();
        self.m().microtasks_completed_callbacks_cow = OptionalFnPair::new();
    }

    pub unsafe fn destroy(&self) {
        if !self.ring_buffer.is_null() {
            rt::operator_delete_array(self.ring_buffer.cast::<rt::c_void>());
        }
        self.microtasks_completed_callbacks_cow.destroy();
        self.microtasks_completed_callbacks.destroy();
        v8_microtask_queue::MicrotaskQueue::destroy(self);
    }

    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}

    /// Uses raw Address values because it's called via ExternalReference.
    /// {raw_microtask} is a tagged Microtask pointer.
    /// Returns Smi::kZero due to call_c_function.
    pub unsafe fn call_enqueue_microtask(
        isolate: Ptr<Isolate>,
        microtask_queue_pointer: isize,
        raw_microtask: usize,
    ) -> usize {
        let microtask = cast::<Microtask, Object, _, Tagged<Microtask>>(TaggedObject::with_usize(raw_microtask));
        Ptr::new(microtask_queue_pointer as usize as *mut Self).enqueue_microtask(microtask);
        Smi::zero().ptr()
    }

    /// v8::MicrotaskQueue implementations.
    pub unsafe fn enqueue_microtask_isolate(&self, v8_isolate: Ptr<v8_isolate::Isolate>, function: Local<Function>) {
        let isolate = v8_isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = isolate.factory().new_callable_task(
            Utils::open_direct_handle_function(function.deref()),
            DirectHandle::from_handle(isolate.native_context()),
        );
        self.enqueue_microtask(Tagged::from_tagged(microtask.deref()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enqueue_microtask_isolate_fn(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let isolate = v8_isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = isolate.factory().new_callback_task(
            DirectHandle::from_handle(
                isolate
                    .factory()
                    .new_foreign::<{ MICROTASK_CALLBACK_TAG }>(rt::fn_address(callback), AllocationType::Young),
            ),
            DirectHandle::from_handle_foreign(
                isolate
                    .factory()
                    .new_foreign::<{ MICROTASK_CALLBACK_DATA_TAG }>(data.raw() as usize, AllocationType::Young),
            ),
        );
        self.enqueue_microtask(Tagged::from_tagged(microtask.deref()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enqueue_microtask_isolate_fn_data(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe fn(usize)>,
        data: Local<Data>,
    ) {
        let isolate = v8_isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = isolate.factory().new_callback_task(
            DirectHandle::from_handle(
                isolate
                    .factory()
                    .new_foreign::<{ MICROTASK_CALLBACK_TAG }>(rt::fn_address(callback), AllocationType::Young),
            ),
            Utils::open_direct_handle_data(data.deref()),
        );
        self.enqueue_microtask(Tagged::from_tagged(microtask.deref()));
    }

    pub unsafe fn enqueue_microtask(&self, microtask: Tagged<Microtask>) {
        if self.size == self.capacity {
            // Keep the capacity of |ring_buffer| power of 2, so that the JIT
            // implementation can calculate the modulo easily.
            let new_capacity = (*MINIMUM_CAPACITY.p()).max(self.capacity << 1);
            self.resize_buffer(new_capacity);
        }
        rt::dcheck!(self.size < self.capacity);
        *self.ring_buffer.offset(rt::rem(self.start.wrapping_add(self.size), self.capacity)).m() =
            microtask.base.base.ptr();
        self.m().size = self.size.wrapping_add(1);
    }

    pub unsafe fn should_perform_checkpoint(&self, v8_isolate: Ptr<v8_isolate::Isolate>) -> bool {
        let isolate = v8_isolate.cast::<Isolate>();
        !self.is_running_microtasks()
            && self.get_microtasks_scope_depth() == 0
            && !self.has_microtasks_suppressions()
            && isolate.is_javascript_execution_allowed()
    }

    pub unsafe fn perform_checkpoint_internal(&self, mut v8_isolate: Ptr<v8_isolate::Isolate>) {
        rt::dcheck!(self.should_perform_checkpoint(v8_isolate));
        // DCHECK(!microtasks_completed_callbacks_cow.has_value());
        let isolate = v8_isolate.cast::<Isolate>();
        // Fast path: Checkpoints occur frequently when exiting script or microtask
        // scopes. If there are no microtasks to drain, no completion callbacks to
        // notify, and no kept objects from FinalizationRegistry / WeakRefs to clear,
        // we can bail out immediately and avoid artificial MicrotasksScope setup and
        // run_microtasks overhead.
        if self.size() == 0
            && self.microtasks_completed_callbacks.empty()
            && isolate.heap_mut().weak_refs_keep_during_job().base.eq(ReadOnlyRoots::from_isolate(isolate)
                .undefined_value()
                .base
                .base
                .base)
        {
            return;
        }
        rt::scoped!(OptionalMicrotasksScope, microtasks_scope = OptionalMicrotasksScope::new());
        if matches!(self.microtasks_policy, MicrotasksPolicy::Scoped) {
            // If we're using microtask scopes to schedule microtask execution, V8
            // API calls will check that there's always a microtask scope on the
            // stack. As the microtasks we're about to execute could invoke embedder
            // callbacks which then calls back into V8, we create an artificial
            // microtask scope here to avoid running into the CallDepthScope check.
            microtasks_scope.emplace_with_3_args::<Ptr<Self>, MicrotasksScopeType, v8_isolate::Isolate, Ptr<Self>, MicrotasksScopeType, Ptr<v8_isolate::Isolate>>(v8_isolate.p(), Ptr::to(&mut { self.p() }), Ptr::to(&mut MicrotasksScopeType::DoNotRunMicrotasks));
        }
        self.run_microtasks(isolate);
        isolate.clear_kept_objects();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIsRunningMicrotasks {
    pub flag: Ptr<bool>,
}

impl SetIsRunningMicrotasks {
    #[inline]
    pub unsafe fn new(flag: Ptr<bool>) -> Self {
        let this = Self { flag };
        rt::dcheck!(!*this.flag);
        *this.flag.m() = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(*self.flag);
        *self.flag.m() = false;
    }
}

impl rt::Destroy for SetIsRunningMicrotasks {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIsRunningMicrotasks) { SetIsRunningMicrotasks::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskAttribution {
    pub script_id: i32,
    pub start_pos: i32,
    pub end_pos: i32,
    pub func_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
}

impl MicrotaskAttribution {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id: -1, start_pos: -1, end_pos: -1, func_name: UniquePtrArray::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.func_name.destroy(); }
}

impl rt::Destroy for MicrotaskAttribution {
    #[inline(always)]
    unsafe fn destroy(this: *mut MicrotaskAttribution) { MicrotaskAttribution::destroy(&*this) }
}

pub unsafe fn extract_microtask_attribution(task: Tagged<Microtask>) -> MicrotaskAttribution {
    let mut attr = MicrotaskAttribution::new();
    let _attr = rt::guard(attr.p());
    let mut sfi = <Tagged<SharedFunctionInfo>>::new();
    if is_async_resume_task_heap_object(task.base) {
        sfi = cast::<AsyncResumeTask, Microtask, _, Tagged<AsyncResumeTask>>(task).generator().function().shared();
    } else {
        let target = TaggedObject::new();
        if is_callable_task(task.base) {
            target.assign(cast::<CallableTask, Microtask, _, Tagged<CallableTask>>(task).callable().base.base);
        } else if is_promise_reaction_job_task_heap_object(task.base) {
            target.assign(
                cast::<PromiseReactionJobTask, Microtask, _, Tagged<PromiseReactionJobTask>>(task).handler().base.base,
            );
            if is_js_generator_object(target) {
                sfi = cast::<JSGeneratorObject, Object, _, Tagged<JSGeneratorObject>>(target).function().shared();
            }
        } else {
            core::mem::forget(_attr);
            return attr;
        }
        if sfi.base.is_null() {
            while is_js_bound_function(target) {
                target.assign(
                    cast::<JSBoundFunction, Object, _, Tagged<JSBoundFunction>>(target)
                        .bound_target_function()
                        .base
                        .base,
                );
            }
            if !is_js_function(target) {
                core::mem::forget(_attr);
                return attr;
            }
            sfi = cast::<JSFunction, Object, _, Tagged<JSFunction>>(target).shared();
        }
    }
    attr.func_name.assign_move(Ptr::to(&mut rt::scoped(sfi.debug_name_c_str()).0));
    attr.start_pos = sfi.start_position();
    attr.end_pos = sfi.end_position();
    if is_script_heap_object(sfi.script()) {
        attr.script_id = cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()).id();
    }
    core::mem::forget(_attr);
    attr
}

#[cfg(not(feature = "libv8.so"))]
impl MicrotaskQueue {
    /// Runs all queued Microtasks.
    /// Returns -1 if the execution is terminating, otherwise, returns the number
    /// of microtasks that ran in this round.
    pub unsafe fn run_microtasks(&self, isolate: Ptr<Isolate>) -> i32 {
        let _scope = rt::scoped(SetIsRunningMicrotasks::new(self.is_running_microtasks.p()));
        rt::object!(suppress = SuppressMicrotaskExecutionScope::construct(isolate.cast(), self.p().cast()));
        if self.size() == 0 {
            self.on_completed(isolate);
            return 0;
        }
        // We should not enter V8 if it's marked for termination.
        // DCHECK_IMPLIES(v8_flags.strict_termination_checks, !isolate->is_execution_terminating());
        rt::dcheck!(isolate.is_javascript_execution_allowed());
        let base_count = self.finished_microtask_count;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let continuation_preserved_embedder_data = DirectHandle::<Object, Handle<Object>>::with_object_object(
            isolate.isolate_data_mut().continuation_preserved_embedder_data(),
            isolate,
        );
        isolate.isolate_data_mut().set_continuation_preserved_embedder_data(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let maybe_result: MaybeDirectHandle<Object>;
        let processed_microtask_count: i32;
        {
            let _rewind_scope = rt::scoped(EnteredContextRewindScope::new(isolate.handle_scope_implementer()));
            let mut trace_microtasks = false;
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC270.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                    .dyn_get_category_group_enabled(c"disabled-by-default-devtools.v8-source-rundown".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC270.p().raw(),
                    trace_event_unique_category_group_enabled.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                trace_microtasks = true;
            } else {
                trace_microtasks = false;
            }
            if trace_microtasks {
                let mut i: isize = 0;
                while i < self.size {
                    {
                        let raw_task = *self.ring_buffer.offset(rt::rem(self.start.wrapping_add(i), self.capacity));
                        rt::scoped!(
                            MicrotaskAttribution,
                            parts = extract_microtask_attribution(cast::<Microtask, Object, _, _>(
                                TaggedObject::with_usize(raw_task)
                            ))
                        );
                    }
                    i += 1;
                }
            }
            maybe_result = Execution::try_run_microtasks(isolate, self.p());
            processed_microtask_count = self.finished_microtask_count.wrapping_sub(base_count) as i32;
        }
        isolate
            .isolate_data_mut()
            .set_continuation_preserved_embedder_data(continuation_preserved_embedder_data.deref_object());
        if isolate.is_execution_terminating() {
            rt::dcheck!(isolate.has_exception());
            // DCHECK(maybe_result.is_null());
            if !self.ring_buffer.is_null() {
                rt::operator_delete_array(self.ring_buffer.cast::<rt::c_void>());
            }
            self.m().ring_buffer = Ptr::null();
            self.m().capacity = 0;
            self.m().size = 0;
            self.m().start = 0;
            isolate.on_termination_during_run_microtasks();
            self.on_completed(isolate);
            return -1;
        }
        rt::dcheck!(0 == self.size());
        self.on_completed(isolate);
        processed_microtask_count
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC270: rt::Global<isize> = rt::Global::new(0);

impl MicrotaskQueue {
    /// Iterate all pending Microtasks in this queue as strong roots, so that
    /// builtins can update the queue directly without the write barrier.
    pub unsafe fn iterate_microtasks(&self, visitor: Ptr<RootVisitor>) {
        if self.size != 0 {
            // Iterate pending Microtasks as root objects to avoid the write barrier for
            // all single Microtask. If this hurts the GC performance, use a FixedArray.
            visitor.visit_root_pointers(
                Root::MicroTasks,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(self.ring_buffer.offset(self.start)),
                FullObjectSlot::with_ptr_ptr(
                    self.ring_buffer.offset(self.start.wrapping_add(self.size).min(self.capacity)),
                ),
            );
            visitor.visit_root_pointers(
                Root::MicroTasks,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(self.ring_buffer),
                FullObjectSlot::with_ptr_ptr(
                    self.ring_buffer.offset(self.start.wrapping_add(self.size).wrapping_sub(self.capacity).max(0)),
                ),
            );
        }
        if self.capacity <= *MINIMUM_CAPACITY.p() {
            return;
        }
        let mut new_capacity = self.capacity;
        while new_capacity > 2isize.wrapping_mul(self.size) {
            new_capacity >>= 1;
        }
        new_capacity = new_capacity.max(*MINIMUM_CAPACITY.p());
        if new_capacity < self.capacity {
            self.resize_buffer(new_capacity);
        }
    }

    /// Clears the queue by discarding all queued Microtasks.
    pub unsafe fn clear_microtasks(&self) {
        if !self.ring_buffer.is_null() {
            rt::operator_delete_array(self.ring_buffer.cast::<rt::c_void>());
        }
        self.m().ring_buffer = Ptr::null();
        self.m().capacity = 0;
        self.m().size = 0;
        self.m().start = 0;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_microtasks_completed_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let mut microtasks_completed_callbacks = self.microtasks_completed_callbacks.p();
        if self.is_running_completed_callbacks {
            if !__optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::has_value(
                &self.microtasks_completed_callbacks_cow.base,
            ) {
                self.microtasks_completed_callbacks_cow
                    .emplace_with_arg::<Ptr<VectorFn_3>, VectorFn_3, ()>(self.microtasks_completed_callbacks.p());
            }
            // Use the COW vector if we are iterating the callbacks right now.
            microtasks_completed_callbacks = self.microtasks_completed_callbacks_cow.value_mut();
        }
        let callback_with_data =
            pair::<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>::with_u1(
                callback, data,
            );
        let pos = find_ptr_wrap_iter_3(
            microtasks_completed_callbacks.begin_mut(),
            microtasks_completed_callbacks.end_mut(),
            callback_with_data.p(),
        );
        if !eq_wrap_iter(pos, microtasks_completed_callbacks.end_mut()) {
            return;
        }
        microtasks_completed_callbacks.push_back_copy(callback_with_data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_microtasks_completed_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let mut microtasks_completed_callbacks = self.microtasks_completed_callbacks.p();
        if self.is_running_completed_callbacks {
            if !__optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::has_value(
                &self.microtasks_completed_callbacks_cow.base,
            ) {
                self.microtasks_completed_callbacks_cow
                    .emplace_with_arg::<Ptr<VectorFn_3>, VectorFn_3, ()>(self.microtasks_completed_callbacks.p());
            }
            // Use the COW vector if we are iterating the callbacks right now.
            microtasks_completed_callbacks = self.microtasks_completed_callbacks_cow.value_mut();
        }
        let callback_with_data =
            pair::<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>::with_u1(
                callback, data,
            );
        let pos = find_ptr_wrap_iter_3(
            microtasks_completed_callbacks.begin_mut(),
            microtasks_completed_callbacks.end_mut(),
            callback_with_data.p(),
        );
        if eq_wrap_iter(pos, microtasks_completed_callbacks.end_mut()) {
            return;
        }
        microtasks_completed_callbacks.erase_pair(__wrap_iter::from_ptr(pos));
    }

    pub unsafe fn on_completed(&self, isolate: Ptr<Isolate>) {
        // DCHECK_IMPLIES(microtasks_completed_callbacks.empty(), !microtasks_completed_callbacks_cow.has_value());
        if self.microtasks_completed_callbacks.empty() {
            return;
        }
        self.m().is_running_completed_callbacks = true;
        for callback in rt::each(
            self.microtasks_completed_callbacks.begin_mut().__i,
            self.microtasks_completed_callbacks.end_mut().__i,
        ) {
            rt::known(callback.first)(isolate.raw() as *mut v8_isolate::Isolate, callback.second.raw());
        }
        self.m().is_running_completed_callbacks = false;
        if __optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::has_value(
            &self.microtasks_completed_callbacks_cow.base,
        ) {
            self.microtasks_completed_callbacks.assign_move(self.microtasks_completed_callbacks_cow.value_mut());
            __optional_destruct_base::<VectorFn_3>::reset_2(&self.microtasks_completed_callbacks_cow.base);
        }
    }

    pub unsafe fn get(&self, index: isize) -> Tagged<Microtask> {
        rt::dcheck!(index < self.size);
        let microtask =
            TaggedObject::with_usize(*self.ring_buffer.offset(rt::rem(index.wrapping_add(self.start), self.capacity)));
        cast::<Microtask, Object, _, _>(microtask)
    }

    pub unsafe fn resize_buffer(&self, new_capacity: isize) {
        rt::dcheck!(self.size <= new_capacity);
        let new_ring_buffer = rt::operator_new_array(rt::array_size::<usize>(new_capacity as usize, 0)).cast::<usize>();
        let mut i: isize = 0;
        while i < self.size {
            *new_ring_buffer.offset(i).m() =
                *self.ring_buffer.offset(rt::rem(self.start.wrapping_add(i), self.capacity));
            i += 1;
        }
        if !self.ring_buffer.is_null() {
            rt::operator_delete_array(self.ring_buffer.cast::<rt::c_void>());
        }
        self.m().ring_buffer = new_ring_buffer;
        self.m().capacity = new_capacity;
        self.m().start = 0;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/microtask_queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
