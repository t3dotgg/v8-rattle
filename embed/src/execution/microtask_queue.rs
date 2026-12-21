// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/microtask-queue.cc, src/execution/microtask-queue.h
// What libv8.so has in another form than src/execution/microtask_queue.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;
use crate::lib::utility::PairFn;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueVtable {
    pub destroy: unsafe extern "C" fn(*mut MicrotaskQueue),
    pub delete: unsafe extern "C" fn(*mut MicrotaskQueue),
    pub get_human_readable_name: unsafe extern "C" fn(*const MicrotaskQueue) -> *const i8,
    pub trace: unsafe extern "C" fn(*const MicrotaskQueue, *mut Visitor),
    pub enqueue_microtask: unsafe extern "C" fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate, u64),
    pub enqueue_microtask_2: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        *mut v8_isolate::Isolate,
        Option<unsafe extern "C" fn(*mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub enqueue_microtask_3:
        unsafe extern "C" fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate, Option<unsafe extern "C" fn(u64)>, u64),
    pub add_microtasks_completed_callback: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub remove_microtasks_completed_callback: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub perform_checkpoint: unsafe extern "C" fn(*mut MicrotaskQueue, *mut v8_isolate::Isolate),
    pub is_running_microtasks: unsafe extern "C" fn(*const MicrotaskQueue) -> bool,
    pub get_microtasks_scope_depth: unsafe extern "C" fn(*const MicrotaskQueue) -> i32,
    pub set_microtasks_policy: unsafe extern "C" fn(*mut MicrotaskQueue, i32),
    pub get_microtasks_policy: unsafe extern "C" fn(*const MicrotaskQueue) -> i32,
}

unsafe extern "C" fn microtask_queue_vtable_destroy(p0: *mut MicrotaskQueue) { (*p0).destroy() }

unsafe extern "C" fn microtask_queue_vtable_delete(p0: *mut MicrotaskQueue) {
    (*p0).destroy();
    GarbageCollected::<v8_microtask_queue::MicrotaskQueue>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn microtask_queue_vtable_get_human_readable_name(p0: *const MicrotaskQueue) -> *const i8 {
    (*p0).get_human_readable_name().raw()
}

unsafe extern "C" fn microtask_queue_vtable_trace(p0: *const MicrotaskQueue, p1: *mut Visitor) {
    (*p0).trace(Ptr::new(p1))
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask(
    p0: *mut MicrotaskQueue,
    p1: *mut v8_isolate::Isolate,
    p2: u64,
) {
    (*p0).enqueue_microtask_isolate(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask_2(
    p0: *mut MicrotaskQueue,
    p1: *mut v8_isolate::Isolate,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    p3: *mut rt::c_void,
) {
    (*p0).enqueue_microtask_isolate_fn(Ptr::new(p1), p2, Ptr::new(p3))
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask_3(
    p0: *mut MicrotaskQueue,
    p1: *mut v8_isolate::Isolate,
    p2: Option<unsafe extern "C" fn(u64)>,
    p3: u64,
) {
    (*p0).enqueue_microtask_isolate_fn_data(Ptr::new(p1), p2, rt::same_bytes(p3))
}

unsafe extern "C" fn microtask_queue_vtable_add_microtasks_completed_callback(
    p0: *mut MicrotaskQueue,
    p1: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
    p2: *mut rt::c_void,
) {
    (*p0).add_microtasks_completed_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn microtask_queue_vtable_remove_microtasks_completed_callback(
    p0: *mut MicrotaskQueue,
    p1: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
    p2: *mut rt::c_void,
) {
    (*p0).remove_microtasks_completed_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn microtask_queue_vtable_perform_checkpoint(p0: *mut MicrotaskQueue, p1: *mut v8_isolate::Isolate) {
    (*p0).perform_checkpoint(Ptr::new(p1))
}

unsafe extern "C" fn microtask_queue_vtable_is_running_microtasks(p0: *const MicrotaskQueue) -> bool {
    (*p0).is_running_microtasks()
}

unsafe extern "C" fn microtask_queue_vtable_get_microtasks_scope_depth(p0: *const MicrotaskQueue) -> i32 {
    (*p0).get_microtasks_scope_depth()
}

unsafe extern "C" fn microtask_queue_vtable_set_microtasks_policy(p0: *mut MicrotaskQueue, p1: i32) {
    (*p0).set_microtasks_policy_2(MicrotasksPolicy::from_raw(p1))
}

unsafe extern "C" fn microtask_queue_vtable_get_microtasks_policy(p0: *const MicrotaskQueue) -> i32 {
    (*p0).get_microtasks_policy() as i32
}

pub static MICROTASK_QUEUE_VTABLE: rt::Const<(rt::VTable<MicrotaskQueueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    pub unsafe fn enqueue_microtask_isolate_fn(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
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

    pub unsafe fn enqueue_microtask_isolate_fn_data(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe extern "C" fn(u64)>,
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
}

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
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled =
                    Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
                        object.raw(),
                        c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                    ));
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
        self.on_completed(isolate);
        processed_microtask_count
    }
}

impl MicrotaskQueue {
    pub unsafe fn add_microtasks_completed_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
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
            PairFn::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>::with_u1(callback, data);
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

    pub unsafe fn remove_microtasks_completed_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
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
            PairFn::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>::with_u1(callback, data);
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
}
