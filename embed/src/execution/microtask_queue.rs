// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/microtask-queue.cc, src/execution/microtask-queue.h
// What libv8.so has in another form than src/execution/microtask_queue.rs, or alone.

use super::*;
use crate::include::cppgc::allocation::make_garbage_collected_7;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::v8_platform::TracingControllerVtable;
use crate::lib::utility::PairFn_3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueVtable {
    pub destroy: unsafe extern "C" fn(*mut MicrotaskQueue),
    pub delete: unsafe extern "C" fn(*mut MicrotaskQueue),
    pub get_human_readable_name: unsafe extern "C" fn(*const MicrotaskQueue) -> *const i8,
    pub trace: unsafe extern "C" fn(*const MicrotaskQueue, *mut Visitor),
    pub enqueue_microtask: unsafe extern "C" fn(*mut MicrotaskQueue, *mut Isolate, usize),
    pub enqueue_microtask_2: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        *mut Isolate,
        Option<unsafe extern "C" fn(*mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub enqueue_microtask_3:
        unsafe extern "C" fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe extern "C" fn(usize)>, usize),
    pub add_microtasks_completed_callback: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub remove_microtasks_completed_callback: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub perform_checkpoint: unsafe extern "C" fn(*mut MicrotaskQueue, *mut Isolate),
    pub is_running_microtasks: unsafe extern "C" fn(*const MicrotaskQueue) -> bool,
    pub get_microtasks_scope_depth: unsafe extern "C" fn(*const MicrotaskQueue) -> i32,
    pub set_microtasks_policy: unsafe extern "C" fn(*mut MicrotaskQueue, i32),
    pub get_microtasks_policy: unsafe extern "C" fn(*const MicrotaskQueue) -> i32,
}

unsafe extern "C" fn microtask_queue_vtable_destroy(p0: *mut MicrotaskQueue) { MicrotaskQueue::destroy(p0) }

unsafe extern "C" fn microtask_queue_vtable_delete(p0: *mut MicrotaskQueue) {
    MicrotaskQueue::destroy(p0);
    GarbageCollected::<v8_microtask_queue::MicrotaskQueue>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn microtask_queue_vtable_get_human_readable_name(p0: *const MicrotaskQueue) -> *const i8 {
    MicrotaskQueue::get_human_readable_name(p0)
}

unsafe extern "C" fn microtask_queue_vtable_trace(p0: *const MicrotaskQueue, p1: *mut Visitor) {
    MicrotaskQueue::trace(p0, p1)
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask(p0: *mut MicrotaskQueue, p1: *mut Isolate, p2: usize) {
    MicrotaskQueue::enqueue_microtask_isolate(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask_2(
    p0: *mut MicrotaskQueue,
    p1: *mut Isolate,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    p3: *mut rt::c_void,
) {
    MicrotaskQueue::enqueue_microtask_isolate_fn(p0, p1, p2, p3)
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask_3(
    p0: *mut MicrotaskQueue,
    p1: *mut Isolate,
    p2: Option<unsafe extern "C" fn(usize)>,
    p3: usize,
) {
    MicrotaskQueue::enqueue_microtask_isolate_fn_data(p0, p1, p2, rt::same_bytes(p3))
}

unsafe extern "C" fn microtask_queue_vtable_add_microtasks_completed_callback(
    p0: *mut MicrotaskQueue,
    p1: Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
    p2: *mut rt::c_void,
) {
    MicrotaskQueue::add_microtasks_completed_callback(p0, p1, p2)
}

unsafe extern "C" fn microtask_queue_vtable_remove_microtasks_completed_callback(
    p0: *mut MicrotaskQueue,
    p1: Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
    p2: *mut rt::c_void,
) {
    MicrotaskQueue::remove_microtasks_completed_callback(p0, p1, p2)
}

unsafe extern "C" fn microtask_queue_vtable_perform_checkpoint(p0: *mut MicrotaskQueue, p1: *mut Isolate) {
    MicrotaskQueue::perform_checkpoint(p0, p1)
}

unsafe extern "C" fn microtask_queue_vtable_is_running_microtasks(p0: *const MicrotaskQueue) -> bool {
    MicrotaskQueue::is_running_microtasks(p0)
}

unsafe extern "C" fn microtask_queue_vtable_get_microtasks_scope_depth(p0: *const MicrotaskQueue) -> i32 {
    MicrotaskQueue::get_microtasks_scope_depth(p0)
}

unsafe extern "C" fn microtask_queue_vtable_set_microtasks_policy(p0: *mut MicrotaskQueue, p1: i32) {
    MicrotaskQueue::set_microtasks_policy_2(p0, MicrotasksPolicy::from_raw(p1))
}

unsafe extern "C" fn microtask_queue_vtable_get_microtasks_policy(p0: *const MicrotaskQueue) -> i32 {
    MicrotaskQueue::get_microtasks_policy(p0) as i32
}

pub static MICROTASK_QUEUE_VTABLE: rt::Const<(rt::VTable<MicrotaskQueueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MicrotaskQueueVtable {
        destroy: microtask_queue_vtable_destroy,
        delete: microtask_queue_vtable_delete,
        get_human_readable_name: microtask_queue_vtable_get_human_readable_name,
        trace: microtask_queue_vtable_trace,
        enqueue_microtask: microtask_queue_vtable_enqueue_microtask,
        enqueue_microtask_2: microtask_queue_vtable_enqueue_microtask_2,
        enqueue_microtask_3: microtask_queue_vtable_enqueue_microtask_3,
        add_microtasks_completed_callback: microtask_queue_vtable_add_microtasks_completed_callback,
        remove_microtasks_completed_callback: microtask_queue_vtable_remove_microtasks_completed_callback,
        perform_checkpoint: microtask_queue_vtable_perform_checkpoint,
        is_running_microtasks: microtask_queue_vtable_is_running_microtasks,
        get_microtasks_scope_depth: microtask_queue_vtable_get_microtasks_scope_depth,
        set_microtasks_policy: microtask_queue_vtable_set_microtasks_policy,
        get_microtasks_policy: microtask_queue_vtable_get_microtasks_policy,
    },
},));

impl MicrotaskQueue {
    pub unsafe fn set_up_default_microtask_queue(isolate: *mut isolate::Isolate) {
        let handle = CppHeap::get_allocation_handle(Heap::cpp_heap(isolate::Isolate::heap_mut(isolate)));
        let microtask_queue = make_garbage_collected_7::<Self>(handle);
        isolate::Isolate::register_microtask_queue(isolate, microtask_queue);
        isolate::Isolate::set_default_microtask_queue(isolate, microtask_queue);
    }

    pub unsafe fn make(isolate: *mut isolate::Isolate) -> *mut Self {
        let handle = CppHeap::get_allocation_handle(Heap::cpp_heap(isolate::Isolate::heap_mut(isolate)));
        let microtask_queue = make_garbage_collected_7::<Self>(handle);
        isolate::Isolate::register_microtask_queue(isolate, microtask_queue);
        microtask_queue
    }
}

rt::forward!(MicrotaskQueue as Trace: trace(this: *const Self, visitor: *mut Visitor) = Self::trace);

impl MicrotaskQueue {
    pub unsafe fn enqueue_microtask_isolate_fn(
        this: *mut Self,
        v8_isolate: *mut Isolate,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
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

    pub unsafe fn enqueue_microtask_isolate_fn_data(
        this: *mut Self,
        v8_isolate: *mut Isolate,
        callback: Option<unsafe extern "C" fn(usize)>,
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
}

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
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object,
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

impl MicrotaskQueue {
    pub unsafe fn add_microtasks_completed_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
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
            PairFn_3::<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>::with_u1(
                callback, data,
            );
        let pos = find_wrap_iter_3::<
            *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
            PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >(
            VectorFn_3::begin_mut(microtasks_completed_callbacks),
            VectorFn_3::end_mut(microtasks_completed_callbacks),
            &raw const callback_with_data,
        );
        if !eq_wrap_iter::<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>(
            pos,
            VectorFn_3::end_mut(microtasks_completed_callbacks),
        ) {
            return;
        }
        VectorFn_3::push_back_copy(microtasks_completed_callbacks, callback_with_data);
    }

    pub unsafe fn remove_microtasks_completed_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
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
            PairFn_3::<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>::with_u1(
                callback, data,
            );
        let pos = find_wrap_iter_3::<
            *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
            PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >(
            VectorFn_3::begin_mut(microtasks_completed_callbacks),
            VectorFn_3::end_mut(microtasks_completed_callbacks),
            &raw const callback_with_data,
        );
        if eq_wrap_iter::<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>(
            pos,
            VectorFn_3::end_mut(microtasks_completed_callbacks),
        ) {
            return;
        }
        VectorFn_3::erase_pair(microtasks_completed_callbacks, __wrap_iter::<*const PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>::from_ptr(pos));
    }
}
