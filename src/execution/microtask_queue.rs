// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/microtask-queue.cc, src/execution/microtask-queue.h

use crate::include::v8_microtask_queue;
use crate::include::cppgc::allocation::Construct;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_internal::{MICROTASK_CALLBACK_DATA_TAG, MICROTASK_CALLBACK_TAG};
use crate::include::v8_isolate::{Isolate, SuppressMicrotaskExecutionScope};
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotasksScopeType;
use crate::lib::algorithm::find_wrap_iter_3;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::UniquePtrArray_2;
use crate::lib::optional::{OptionalFnPair, OptionalMicrotasksScope, __optional_destruct_base, __optional_storage_base};
use crate::lib::vector::VectorFn_3;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handle_scope_implementer::EnteredContextRewindScope;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    HeapObject, is_async_resume_task_heap_object, is_callable_task, is_js_bound_function, is_js_function,
    is_js_generator_object, is_promise_reaction_job_task_heap_object, is_script_heap_object,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::promise::PromiseReactionJobTask;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation::{CanContainMixins, make_garbage_collected_allocation_handle_3};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;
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
    pub ring_buffer: *mut usize,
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

impl MicrotaskQueue {
    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { c"MicrotaskQueue".as_ptr() }

    #[inline]
    pub unsafe fn perform_checkpoint(this: *mut Self, isolate: *mut Isolate) {
        if !Self::should_perform_checkpoint(this, isolate) {
            return;
        }
        Self::perform_checkpoint_internal(this, isolate);
    }

    #[inline]
    pub unsafe fn is_running_microtasks(this: *const Self) -> bool { (*this).is_running_microtasks }

    /// Microtasks scope depth represents nested scopes controlling microtasks
    /// invocation, which happens when depth reaches zero.
    #[inline]
    pub unsafe fn increment_microtasks_scope_depth(this: *mut Self) {
        (*this).microtasks_depth = (*this).microtasks_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn decrement_microtasks_scope_depth(this: *mut Self) {
        (*this).microtasks_depth = (*this).microtasks_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn get_microtasks_scope_depth(this: *const Self) -> i32 { (*this).microtasks_depth }

    /// Possibly nested microtasks suppression scopes prevent microtasks
    /// from running.
    #[inline]
    pub unsafe fn increment_microtasks_suppressions(this: *mut Self) {
        (*this).microtasks_suppressions = (*this).microtasks_suppressions.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn decrement_microtasks_suppressions(this: *mut Self) {
        (*this).microtasks_suppressions = (*this).microtasks_suppressions.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn has_microtasks_suppressions(this: *const Self) -> bool { (*this).microtasks_suppressions != 0 }

    #[inline]
    pub unsafe fn set_microtasks_policy(this: *mut Self, microtasks_policy: MicrotasksPolicy) {
        (*this).microtasks_policy = microtasks_policy;
    }

    #[inline]
    pub unsafe fn microtasks_policy(this: *const Self) -> MicrotasksPolicy { (*this).microtasks_policy }

    /// v8::MicrotaskQueue implementation of the above.
    #[inline]
    pub unsafe fn set_microtasks_policy_2(this: *mut Self, policy: MicrotasksPolicy) {
        Self::set_microtasks_policy(this, policy);
    }

    #[inline]
    pub unsafe fn get_microtasks_policy(this: *const Self) -> MicrotasksPolicy { Self::microtasks_policy(this) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> isize { (*this).capacity }

    #[inline]
    pub unsafe fn size(this: *const Self) -> isize { (*this).size }

    #[inline]
    pub unsafe fn start(this: *const Self) -> isize { (*this).start }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueue),
    pub delete: unsafe fn(*mut MicrotaskQueue),
    pub get_human_readable_name: unsafe fn(*const MicrotaskQueue) -> *const i8,
    pub trace: unsafe fn(*const MicrotaskQueue, *mut Visitor),
    pub enqueue_microtask: unsafe fn(*mut MicrotaskQueue, *mut Isolate, usize),
    pub enqueue_microtask_2:
        unsafe fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub enqueue_microtask_3: unsafe fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe fn(usize)>, usize),
    pub add_microtasks_completed_callback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub remove_microtasks_completed_callback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub perform_checkpoint: unsafe fn(*mut MicrotaskQueue, *mut Isolate),
    pub is_running_microtasks: unsafe fn(*const MicrotaskQueue) -> bool,
    pub get_microtasks_scope_depth: unsafe fn(*const MicrotaskQueue) -> i32,
    pub set_microtasks_policy: unsafe fn(*mut MicrotaskQueue, i32),
    pub get_microtasks_policy: unsafe fn(*const MicrotaskQueue) -> i32,
}

#[cfg(not(feature = "libv8.so"))]
pub static MICROTASK_QUEUE_VTABLE: rt::Const<(rt::VTable<MicrotaskQueueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MicrotaskQueueVtable {
        destroy: MicrotaskQueue::destroy,
        delete: |p0| unsafe {
            MicrotaskQueue::destroy(p0);
            GarbageCollected::<v8_microtask_queue::MicrotaskQueue>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: MicrotaskQueue::get_human_readable_name,
        trace: MicrotaskQueue::trace,
        enqueue_microtask: |p0, p1, p2| unsafe {
            MicrotaskQueue::enqueue_microtask_isolate(p0, p1, rt::same_bytes(p2))
        },
        enqueue_microtask_2: MicrotaskQueue::enqueue_microtask_isolate_fn,
        enqueue_microtask_3: |p0, p1, p2, p3| unsafe {
            MicrotaskQueue::enqueue_microtask_isolate_fn_data(p0, p1, p2, rt::same_bytes(p3))
        },
        add_microtasks_completed_callback: MicrotaskQueue::add_microtasks_completed_callback,
        remove_microtasks_completed_callback: MicrotaskQueue::remove_microtasks_completed_callback,
        perform_checkpoint: MicrotaskQueue::perform_checkpoint,
        is_running_microtasks: MicrotaskQueue::is_running_microtasks,
        get_microtasks_scope_depth: MicrotaskQueue::get_microtasks_scope_depth,
        set_microtasks_policy: |p0, p1| unsafe {
            MicrotaskQueue::set_microtasks_policy_2(p0, MicrotasksPolicy::from_raw(p1))
        },
        get_microtasks_policy: |p0| unsafe { MicrotaskQueue::get_microtasks_policy(p0) as i32 },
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
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_up_default_microtask_queue(isolate: *mut isolate::Isolate) {
        let handle = CppHeap::get_allocation_handle(Heap::cpp_heap(isolate::Isolate::heap_mut(isolate)));
        let microtask_queue =
            make_garbage_collected_allocation_handle_3::<Self, { CanContainMixins::No as i32 }>(handle);
        isolate::Isolate::register_microtask_queue(isolate, microtask_queue);
        isolate::Isolate::set_default_microtask_queue(isolate, microtask_queue);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make(isolate: *mut isolate::Isolate) -> *mut Self {
        let handle = CppHeap::get_allocation_handle(Heap::cpp_heap(isolate::Isolate::heap_mut(isolate)));
        let microtask_queue =
            make_garbage_collected_allocation_handle_3::<Self, { CanContainMixins::No as i32 }>(handle);
        isolate::Isolate::register_microtask_queue(isolate, microtask_queue);
        microtask_queue
    }

    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut v8_microtask_queue::MicrotaskQueue) = v8_microtask_queue::MicrotaskQueue::new();
        (*this).base.base.vptr = rt::table!(MICROTASK_QUEUE_VTABLE);
        (*this).size = 0;
        (*this).capacity = 0;
        (*this).start = 0;
        (*this).ring_buffer = std::ptr::null_mut::<usize>();
        (*this).finished_microtask_count = 0;
        (*this).microtasks_depth = 0;
        (*this).microtasks_suppressions = 0;
        (*this).microtasks_policy = MicrotasksPolicy::Auto;
        (*this).is_running_microtasks = false;
        (*this).is_running_completed_callbacks = false;
        (*this).microtasks_completed_callbacks = VectorFn_3::new();
        (*this).microtasks_completed_callbacks_cow = OptionalFnPair::new();
    }
}

rt::forward!(MicrotaskQueue as Construct: construct(this: *mut Self) = Self::construct);

impl MicrotaskQueue {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).ring_buffer.is_null() {
            rt::operator_delete_array((*this).ring_buffer as *mut rt::c_void);
        }
        OptionalFnPair::destroy(&raw mut (*this).microtasks_completed_callbacks_cow);
        VectorFn_3::destroy(&raw mut (*this).microtasks_completed_callbacks);
        v8_microtask_queue::MicrotaskQueue::destroy(this as *mut v8_microtask_queue::MicrotaskQueue);
    }
}

rt::forward!(MicrotaskQueue as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

impl MicrotaskQueue {
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}

    /// Uses raw Address values because it's called via ExternalReference.
    /// {raw_microtask} is a tagged Microtask pointer.
    /// Returns Smi::kZero due to call_c_function.
    pub unsafe fn call_enqueue_microtask(
        isolate: *mut isolate::Isolate,
        microtask_queue_pointer: isize,
        raw_microtask: usize,
    ) -> usize {
        let microtask = cast::<TaggedObject, Tagged<Microtask>, Microtask, Object>(TaggedObject::with_o(raw_microtask));
        Self::enqueue_microtask(microtask_queue_pointer as usize as *mut Self, microtask);
        Smi::zero().base.ptr()
    }

    /// v8::MicrotaskQueue implementations.
    pub unsafe fn enqueue_microtask_isolate(this: *mut Self, v8_isolate: *mut Isolate, function: Local<Function>) {
        let isolate = v8_isolate as *mut isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = Factory::new_callable_task(
            isolate::Isolate::factory(isolate),
            Utils::open_direct_handle_function(Local::<Function>::deref(&raw const function)),
            DirectHandle::<NativeContext>::from_handle(isolate::Isolate::native_context(isolate)),
        );
        Self::enqueue_microtask(this, <Tagged<Microtask>>::from_tagged::<CallableTask>(microtask.deref()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enqueue_microtask_isolate_fn(
        this: *mut Self,
        v8_isolate: *mut Isolate,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let isolate = v8_isolate as *mut isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = Factory::new_callback_task(
            isolate::Isolate::factory(isolate),
            DirectHandle::<Foreign>::from_handle(Factory::new_foreign::<{ MICROTASK_CALLBACK_TAG }>(
                isolate::Isolate::factory(isolate),
                rt::fn_address(callback),
                AllocationType::Young,
            )),
            DirectHandle::<Object>::from_handle_foreign(Factory::new_foreign::<{ MICROTASK_CALLBACK_DATA_TAG }>(
                isolate::Isolate::factory(isolate),
                data as usize,
                AllocationType::Young,
            )),
        );
        Self::enqueue_microtask(this, <Tagged<Microtask>>::from_tagged::<CallbackTask>(microtask.deref()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enqueue_microtask_isolate_fn_data(
        this: *mut Self,
        v8_isolate: *mut Isolate,
        callback: Option<unsafe fn(usize)>,
        data: Local<Data>,
    ) {
        let isolate = v8_isolate as *mut isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let microtask = Factory::new_callback_task(
            isolate::Isolate::factory(isolate),
            DirectHandle::<Foreign>::from_handle(Factory::new_foreign::<{ MICROTASK_CALLBACK_TAG }>(
                isolate::Isolate::factory(isolate),
                rt::fn_address(callback),
                AllocationType::Young,
            )),
            Utils::open_direct_handle_data(Local::<Data>::deref(&raw const data)),
        );
        Self::enqueue_microtask(this, <Tagged<Microtask>>::from_tagged::<CallbackTask>(microtask.deref()));
    }

    pub unsafe fn enqueue_microtask(this: *mut Self, microtask: Tagged<Microtask>) {
        if (*this).size == (*this).capacity {
            // Keep the capacity of |ring_buffer| power of 2, so that the JIT
            // implementation can calculate the modulo easily.
            let new_capacity = (*MINIMUM_CAPACITY.p()).max((*this).capacity << 1);
            Self::resize_buffer(this, new_capacity);
        }
        *(*this).ring_buffer.offset(rt::rem((*this).start.wrapping_add((*this).size), (*this).capacity)) =
            microtask.base.base.ptr();
        (*this).size = (*this).size.wrapping_add(1);
    }

    pub unsafe fn should_perform_checkpoint(this: *const Self, v8_isolate: *mut Isolate) -> bool {
        let isolate = v8_isolate as *mut isolate::Isolate;
        !Self::is_running_microtasks(this)
            && Self::get_microtasks_scope_depth(this) == 0
            && !Self::has_microtasks_suppressions(this)
            && isolate::Isolate::is_javascript_execution_allowed(isolate)
    }

    pub unsafe fn perform_checkpoint_internal(this: *mut Self, mut v8_isolate: *mut Isolate) {
        let isolate = v8_isolate as *mut isolate::Isolate;
        // Fast path: Checkpoints occur frequently when exiting script or microtask
        // scopes. If there are no microtasks to drain, no completion callbacks to
        // notify, and no kept objects from FinalizationRegistry / WeakRefs to clear,
        // we can bail out immediately and avoid artificial MicrotasksScope setup and
        // run_microtasks overhead.
        if Self::size(this) == 0
            && VectorFn_3::empty(&raw const (*this).microtasks_completed_callbacks)
            && Heap::weak_refs_keep_during_job(isolate::Isolate::heap_mut(isolate))
                .base
                .eq(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
        {
            return;
        }
        rt::scoped!(OptionalMicrotasksScope, microtasks_scope = OptionalMicrotasksScope::new());
        if matches!((*this).microtasks_policy, MicrotasksPolicy::Scoped) {
            // If we're using microtask scopes to schedule microtask execution, V8
            // API calls will check that there's always a microtask scope on the
            // stack. As the microtasks we're about to execute could invoke embedder
            // callbacks which then calls back into V8, we create an artificial
            // microtask scope here to avoid running into the CallDepthScope check.
            OptionalMicrotasksScope::emplace_2::<
                Isolate,
                *mut Self,
                MicrotasksScopeType,
                *mut Isolate,
                *mut Self,
                MicrotasksScopeType,
            >(
                &raw mut microtasks_scope,
                &raw mut v8_isolate,
                &mut { this },
                &mut MicrotasksScopeType::DoNotRunMicrotasks,
            );
        }
        Self::run_microtasks(this, isolate);
        isolate::Isolate::clear_kept_objects(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIsRunningMicrotasks {
    pub flag: *mut bool,
}

impl SetIsRunningMicrotasks {
    #[inline]
    pub unsafe fn new(flag: *mut bool) -> Self {
        let this = Self { flag };
        *this.flag = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).flag = false; }
}

impl rt::Destroy for SetIsRunningMicrotasks {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIsRunningMicrotasks) { SetIsRunningMicrotasks::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskAttribution {
    pub script_id: i32,
    pub start_pos: i32,
    pub end_pos: i32,
    pub func_name: UniquePtrArray_2<[i8; 0], *mut i8>,
}

impl MicrotaskAttribution {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { script_id: -1, start_pos: -1, end_pos: -1, func_name: UniquePtrArray_2::<[i8; 0], *mut i8>::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray_2::<[i8; 0], *mut i8>::destroy(&raw mut (*this).func_name);
    }
}

impl rt::Destroy for MicrotaskAttribution {
    #[inline(always)]
    unsafe fn destroy(this: *mut MicrotaskAttribution) { MicrotaskAttribution::destroy(this) }
}

pub unsafe fn extract_microtask_attribution(task: Tagged<Microtask>) -> MicrotaskAttribution {
    let mut attr = MicrotaskAttribution::new();
    let _attr = rt::guard(&raw mut attr);
    let mut sfi = <Tagged<SharedFunctionInfo>>::new();
    if is_async_resume_task_heap_object(task.base) {
        sfi = JSFunction::shared(
            JSGeneratorObject::function(
                AsyncResumeTask::generator(
                    cast::<Tagged<Microtask>, Tagged<AsyncResumeTask>, AsyncResumeTask, Microtask>(task).arrow(),
                )
                .arrow(),
            )
            .arrow(),
        );
    } else {
        let mut target = TaggedObject::new();
        if is_callable_task(task.base) {
            TaggedObject::assign(
                &raw mut target,
                CallableTask::callable(
                    cast::<Tagged<Microtask>, Tagged<CallableTask>, CallableTask, Microtask>(task).arrow(),
                )
                .base
                .base,
            );
        } else if is_promise_reaction_job_task_heap_object(task.base) {
            TaggedObject::assign(
                &raw mut target,
                PromiseReactionJobTask::handler(
                    cast::<Tagged<Microtask>, Tagged<PromiseReactionJobTask>, PromiseReactionJobTask, Microtask>(task)
                        .arrow(),
                )
                .base
                .base,
            );
            if is_js_generator_object(target) {
                sfi = JSFunction::shared(
                    JSGeneratorObject::function(
                        cast::<TaggedObject, Tagged<JSGeneratorObject>, JSGeneratorObject, Object>(target).arrow(),
                    )
                    .arrow(),
                );
            }
        } else {
            core::mem::forget(_attr);
            return attr;
        }
        if sfi.base.is_null() {
            while is_js_bound_function(target) {
                TaggedObject::assign(
                    &raw mut target,
                    JSBoundFunction::bound_target_function(
                        cast::<TaggedObject, Tagged<JSBoundFunction>, JSBoundFunction, Object>(target).arrow(),
                    )
                    .base
                    .base,
                );
            }
            if !is_js_function(target) {
                core::mem::forget(_attr);
                return attr;
            }
            sfi = JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(target).arrow());
        }
    }
    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
        &raw mut attr.func_name,
        &mut rt::scoped(SharedFunctionInfo::debug_name_c_str(sfi.arrow())).0,
    );
    attr.start_pos = SharedFunctionInfo::start_position(sfi.arrow());
    attr.end_pos = SharedFunctionInfo::end_position(sfi.arrow());
    if is_script_heap_object(SharedFunctionInfo::script(sfi.arrow())) {
        attr.script_id = Script::id(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(sfi.arrow()))
                .arrow(),
        );
    }
    core::mem::forget(_attr);
    attr
}

#[cfg(not(feature = "libv8.so"))]
impl MicrotaskQueue {
    /// Runs all queued Microtasks.
    /// Returns -1 if the execution is terminating, otherwise, returns the number
    /// of microtasks that ran in this round.
    pub unsafe fn run_microtasks(this: *mut Self, isolate: *mut isolate::Isolate) -> i32 {
        let _scope = rt::scoped(SetIsRunningMicrotasks::new(&raw mut (*this).is_running_microtasks));
        rt::object!(
            suppress = SuppressMicrotaskExecutionScope::construct(
                isolate as *mut Isolate,
                this as *mut v8_microtask_queue::MicrotaskQueue
            )
        );
        if Self::size(this) == 0 {
            Self::on_completed(this, isolate);
            return 0;
        }
        // We should not enter V8 if it's marked for termination.
        let base_count = (*this).finished_microtask_count;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let continuation_preserved_embedder_data = DirectHandle::<Object>::with_object_object(
            IsolateData::continuation_preserved_embedder_data(isolate::Isolate::isolate_data_mut(isolate)),
            isolate,
        );
        IsolateData::set_continuation_preserved_embedder_data(
            isolate::Isolate::isolate_data_mut(isolate),
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        );
        let maybe_result: MaybeDirectHandle<Object>;
        let processed_microtask_count: i32;
        {
            let _rewind_scope =
                rt::scoped(EnteredContextRewindScope::new(isolate::Isolate::handle_scope_implementer(isolate)));
            let mut trace_microtasks = false;
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC270.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                    TraceEventHelper::get_tracing_controller(),
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC270.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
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
                while i < (*this).size {
                    {
                        let raw_task =
                            *(*this).ring_buffer.offset(rt::rem((*this).start.wrapping_add(i), (*this).capacity));
                        rt::scoped!(
                            MicrotaskAttribution,
                            parts =
                                extract_microtask_attribution(
                                    cast::<TaggedObject, Tagged<Microtask>, Microtask, Object>(TaggedObject::with_o(
                                        raw_task
                                    ))
                                )
                        );
                    }
                    i += 1;
                }
            }
            maybe_result = Execution::try_run_microtasks(isolate, this);
            processed_microtask_count = (*this).finished_microtask_count.wrapping_sub(base_count) as i32;
        }
        IsolateData::set_continuation_preserved_embedder_data(
            isolate::Isolate::isolate_data_mut(isolate),
            continuation_preserved_embedder_data.deref_object(),
        );
        if isolate::Isolate::is_execution_terminating(isolate) {
            if !(*this).ring_buffer.is_null() {
                rt::operator_delete_array((*this).ring_buffer as *mut rt::c_void);
            }
            (*this).ring_buffer = std::ptr::null_mut::<usize>();
            (*this).capacity = 0;
            (*this).size = 0;
            (*this).start = 0;
            isolate::Isolate::on_termination_during_run_microtasks(isolate);
            Self::on_completed(this, isolate);
            return -1;
        }
        Self::on_completed(this, isolate);
        processed_microtask_count
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC270: rt::Global<isize> = rt::Global::new(0);

impl MicrotaskQueue {
    /// Iterate all pending Microtasks in this queue as strong roots, so that
    /// builtins can update the queue directly without the write barrier.
    pub unsafe fn iterate_microtasks(this: *mut Self, visitor: *mut RootVisitor) {
        if (*this).size != 0 {
            // Iterate pending Microtasks as root objects to avoid the write barrier for
            // all single Microtask. If this hurts the GC performance, use a FixedArray.
            RootVisitor::visit_root_pointers(
                visitor,
                Root::MicroTasks,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr_ptr((*this).ring_buffer.offset((*this).start)),
                FullObjectSlot::with_ptr_ptr(
                    (*this).ring_buffer.offset((*this).start.wrapping_add((*this).size).min((*this).capacity)),
                ),
            );
            RootVisitor::visit_root_pointers(
                visitor,
                Root::MicroTasks,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr_ptr((*this).ring_buffer),
                FullObjectSlot::with_ptr_ptr(
                    (*this)
                        .ring_buffer
                        .offset((*this).start.wrapping_add((*this).size).wrapping_sub((*this).capacity).max(0)),
                ),
            );
        }
        if (*this).capacity <= *MINIMUM_CAPACITY.p() {
            return;
        }
        let mut new_capacity = (*this).capacity;
        while new_capacity > 2isize.wrapping_mul((*this).size) {
            new_capacity >>= 1;
        }
        new_capacity = new_capacity.max(*MINIMUM_CAPACITY.p());
        if new_capacity < (*this).capacity {
            Self::resize_buffer(this, new_capacity);
        }
    }

    /// Clears the queue by discarding all queued Microtasks.
    pub unsafe fn clear_microtasks(this: *mut Self) {
        if !(*this).ring_buffer.is_null() {
            rt::operator_delete_array((*this).ring_buffer as *mut rt::c_void);
        }
        (*this).ring_buffer = std::ptr::null_mut::<usize>();
        (*this).capacity = 0;
        (*this).size = 0;
        (*this).start = 0;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_microtasks_completed_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let mut microtasks_completed_callbacks = &raw mut (*this).microtasks_completed_callbacks;
        if (*this).is_running_completed_callbacks {
            if !__optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::has_value(
                &raw const (*this).microtasks_completed_callbacks_cow.base.base.base.base.base,
            ) {
                OptionalFnPair::emplace_fn(
                    &raw mut (*this).microtasks_completed_callbacks_cow,
                    &raw mut (*this).microtasks_completed_callbacks,
                );
            }
            // Use the COW vector if we are iterating the callbacks right now.
            microtasks_completed_callbacks =
                OptionalFnPair::value_mut(&raw mut (*this).microtasks_completed_callbacks_cow);
        }
        let callback_with_data =
            pair::<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>::with_u1(callback, data);
        let pos = find_wrap_iter_3::<
            *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
            pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >(
            VectorFn_3::begin_mut(microtasks_completed_callbacks),
            VectorFn_3::end_mut(microtasks_completed_callbacks),
            &raw const callback_with_data,
        );
        if !eq_wrap_iter::<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>(
            pos,
            VectorFn_3::end_mut(microtasks_completed_callbacks),
        ) {
            return;
        }
        VectorFn_3::push_back_copy(microtasks_completed_callbacks, callback_with_data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_microtasks_completed_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let mut microtasks_completed_callbacks = &raw mut (*this).microtasks_completed_callbacks;
        if (*this).is_running_completed_callbacks {
            if !__optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::has_value(
                &raw const (*this).microtasks_completed_callbacks_cow.base.base.base.base.base,
            ) {
                OptionalFnPair::emplace_fn(
                    &raw mut (*this).microtasks_completed_callbacks_cow,
                    &raw mut (*this).microtasks_completed_callbacks,
                );
            }
            // Use the COW vector if we are iterating the callbacks right now.
            microtasks_completed_callbacks =
                OptionalFnPair::value_mut(&raw mut (*this).microtasks_completed_callbacks_cow);
        }
        let callback_with_data =
            pair::<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>::with_u1(callback, data);
        let pos = find_wrap_iter_3::<
            *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
            pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >(
            VectorFn_3::begin_mut(microtasks_completed_callbacks),
            VectorFn_3::end_mut(microtasks_completed_callbacks),
            &raw const callback_with_data,
        );
        if eq_wrap_iter::<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>(
            pos,
            VectorFn_3::end_mut(microtasks_completed_callbacks),
        ) {
            return;
        }
        VectorFn_3::erase_pair(
            microtasks_completed_callbacks,
            __wrap_iter::<*const pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>::from_ptr(
                pos,
            ),
        );
    }

    pub unsafe fn on_completed(this: *mut Self, isolate: *mut isolate::Isolate) {
        if VectorFn_3::empty(&raw const (*this).microtasks_completed_callbacks) {
            return;
        }
        (*this).is_running_completed_callbacks = true;
        for callback in rt::each(
            VectorFn_3::begin_mut(&raw mut (*this).microtasks_completed_callbacks).__i,
            VectorFn_3::end_mut(&raw mut (*this).microtasks_completed_callbacks).__i,
        ) {
            rt::known((*callback).first)(isolate as *mut Isolate, (*callback).second);
        }
        (*this).is_running_completed_callbacks = false;
        if __optional_storage_base::<VectorFn_3, __optional_destruct_base<VectorFn_3>>::has_value(
            &raw const (*this).microtasks_completed_callbacks_cow.base.base.base.base.base,
        ) {
            VectorFn_3::assign_move(
                &raw mut (*this).microtasks_completed_callbacks,
                OptionalFnPair::value_mut(&raw mut (*this).microtasks_completed_callbacks_cow),
            );
            __optional_destruct_base::<VectorFn_3>::reset(
                &raw mut (*this).microtasks_completed_callbacks_cow.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn get(this: *const Self, index: isize) -> Tagged<Microtask> {
        let microtask = TaggedObject::with_o(
            *(*this).ring_buffer.offset(rt::rem(index.wrapping_add((*this).start), (*this).capacity)),
        );
        cast::<TaggedObject, Tagged<Microtask>, Microtask, Object>(microtask)
    }

    pub unsafe fn resize_buffer(this: *mut Self, new_capacity: isize) {
        let new_ring_buffer = rt::operator_new_array(rt::array_size::<usize>(new_capacity as usize, 0)) as *mut usize;
        let mut i: isize = 0;
        while i < (*this).size {
            *new_ring_buffer.offset(i) =
                *(*this).ring_buffer.offset(rt::rem((*this).start.wrapping_add(i), (*this).capacity));
            i += 1;
        }
        if !(*this).ring_buffer.is_null() {
            rt::operator_delete_array((*this).ring_buffer as *mut rt::c_void);
        }
        (*this).ring_buffer = new_ring_buffer;
        (*this).capacity = new_capacity;
        (*this).start = 0;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/microtask_queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
