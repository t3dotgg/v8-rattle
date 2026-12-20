// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::{v8_isolate, v8_metrics};
use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullCycle, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, RecorderContextId, RecorderVtable,
    WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated,
};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrDelayedEventBase, UniquePtrRecorderTask, UniquePtrTask, default_delete, enable_shared_from_this, eq_x,
    make_unique, shared_ptr, unique_ptr,
};
use crate::lib::queue::QueueDelayedEventBase;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_399_VALUE, source_location};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::Construct_3;
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::V8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder {
    pub base: enable_shared_from_this<Recorder>,
    pub lock: Mutex,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
    pub embedder_recorder: shared_ptr<v8_metrics::Recorder>,
    pub delayed_events: QueueDelayedEventBase,
}

impl Recorder {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut enable_shared_from_this<Self>) = enable_shared_from_this::<Self>::new();
        Mutex::construct(&raw mut (*this).lock);
        (*this).foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        (*this).embedder_recorder = <shared_ptr<v8_metrics::Recorder>>::new();
        (*this).delayed_events = QueueDelayedEventBase::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QueueDelayedEventBase::destroy(&raw mut (*this).delayed_events);
        <shared_ptr<v8_metrics::Recorder>>::destroy(&raw mut (*this).embedder_recorder);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
        Mutex::destroy(&raw mut (*this).lock);
        enable_shared_from_this::<Self>::destroy(this as *mut enable_shared_from_this<Self>);
    }
}

impl Construct_3 for Recorder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Recorder::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for Recorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Recorder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEventBase {
    pub vptr: *const rt::Table,
}

impl DelayedEventBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEventBaseVtable {
    pub destroy: unsafe fn(*mut DelayedEventBase),
    pub delete: unsafe fn(*mut DelayedEventBase),
    pub run: unsafe fn(*mut DelayedEventBase, *const shared_ptr<Recorder>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEvent<T> {
    pub base: DelayedEventBase,
    pub event: T,
    pub id: RecorderContextId,
}

impl DelayedEvent<WasmModuleCompiled> {
    #[inline]
    pub unsafe fn new(event: *const WasmModuleCompiled, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.base.vptr = &raw const DELAYED_EVENT_WASM_MODULE_COMPILED_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event_wasm_module_compiled((*recorder).arrow(), &raw const (*this).event, (*this).id);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DelayedEventBase::destroy(this as *mut DelayedEventBase); }
}

impl DelayedEvent<WasmModuleInstantiated> {
    #[inline]
    pub unsafe fn new(event: *const WasmModuleInstantiated, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.base.vptr = &raw const DELAYED_EVENT_WASM_MODULE_INSTANTIATED_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event_wasm_module_instantiated(
            (*recorder).arrow(),
            &raw const (*this).event,
            (*this).id,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DelayedEventBase::destroy(this as *mut DelayedEventBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEvent_2<T> {
    pub destroy: unsafe fn(*mut DelayedEvent<T>),
    pub delete: unsafe fn(*mut DelayedEvent<T>),
    pub run: unsafe fn(*mut DelayedEvent<T>, *const shared_ptr<Recorder>),
}

impl Recorder {
    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
        this: *mut Self,
        event: *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_3)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        this: *mut Self,
        event: *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_5)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_cycle(
        this: *mut Self,
        event: *const GarbageCollectionFullCycle,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_young_cycle(
        this: *mut Self,
        event: *const GarbageCollectionYoungCycle,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_6)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_compiled(
        this: *mut Self,
        event: *const WasmModuleCompiled,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_8)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_decoded(
        this: *mut Self,
        event: *const WasmModuleDecoded,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_7)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_instantiated(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_9)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn delay_main_thread_event<T: Copy>(this: *mut Self, event: *const T, id: RecorderContextId)
    where
        unique_ptr<DelayedEvent<T>, default_delete<DelayedEvent<T>>>: rt::Destroy,
        DelayedEvent<T>: New<T>,
    {
        if !(*this).embedder_recorder.to_bool() {
            return;
        }
        Self::delay(
            this,
            &mut rt::scoped(UniquePtrDelayedEventBase::from_unique_ptr::<
                unique_ptr<DelayedEvent<T>, default_delete<DelayedEvent<T>>>,
                DelayedEvent<T>,
            >(
                &mut rt::scoped(make_unique::<DelayedEvent<T>>(<DelayedEvent<T> as New<T>>::new(event, id))).0,
            ))
            .0,
        );
    }
}

impl DelayedEventBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const DELAYED_EVENT_BASE_VTABLE.0.0.slots as *const rt::Table } }
}

pub static DELAYED_EVENT_BASE_VTABLE: rt::Const<(rt::VTable<DelayedEventBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedEventBaseVtable {
        destroy: DelayedEventBase::destroy,
        delete: |p0| unsafe {
            DelayedEventBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| rt::pure_virtual(),
    },
},));

pub static DELAYED_EVENT_WASM_MODULE_COMPILED_VTABLE: rt::Const<(rt::VTable<DelayedEvent_2<WasmModuleCompiled>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedEvent_2::<WasmModuleCompiled> {
            destroy: DelayedEvent::<WasmModuleCompiled>::destroy,
            delete: |p0| unsafe {
                DelayedEvent::<WasmModuleCompiled>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DelayedEvent::<WasmModuleCompiled>::run,
        },
    },));

pub static DELAYED_EVENT_WASM_MODULE_INSTANTIATED_VTABLE: rt::Const<(
    rt::VTable<DelayedEvent_2<WasmModuleInstantiated>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedEvent_2::<WasmModuleInstantiated> {
        destroy: DelayedEvent::<WasmModuleInstantiated>::destroy,
        delete: |p0| unsafe {
            DelayedEvent::<WasmModuleInstantiated>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DelayedEvent::<WasmModuleInstantiated>::run,
    },
},));

pub trait AddMainThreadEvent<T, T_2>: Sized {
    unsafe fn add_main_thread_event(this: *mut Recorder, event: *const T_2, id: RecorderContextId);
}

impl
    AddMainThreadEvent<
        GarbageCollectionFullMainThreadIncrementalMark,
        GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
    > for Recorder
{
    #[inline(always)]
    unsafe fn add_main_thread_event(
        this: *mut Self,
        event: *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
        id: RecorderContextId,
    ) {
        Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(this, event, id)
    }
}

impl
    AddMainThreadEvent<
        GarbageCollectionFullMainThreadIncrementalSweep,
        GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
    > for Recorder
{
    #[inline(always)]
    unsafe fn add_main_thread_event(
        this: *mut Self,
        event: *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
        id: RecorderContextId,
    ) {
        Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(this, event, id)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(event: *const T, id: RecorderContextId) -> Self;
}

impl New<WasmModuleCompiled> for DelayedEvent<WasmModuleCompiled> {
    #[inline(always)]
    unsafe fn new(event: *const WasmModuleCompiled, id: RecorderContextId) -> Self {
        DelayedEvent::<WasmModuleCompiled>::new(event, id)
    }
}

#[cfg(feature = "cctest")]
impl New<WasmModuleDecoded> for DelayedEvent<WasmModuleDecoded> {
    #[inline(always)]
    unsafe fn new(event: *const WasmModuleDecoded, id: RecorderContextId) -> Self {
        DelayedEvent::<WasmModuleDecoded>::new(event, id)
    }
}

impl New<WasmModuleInstantiated> for DelayedEvent<WasmModuleInstantiated> {
    #[inline(always)]
    unsafe fn new(event: *const WasmModuleInstantiated, id: RecorderContextId) -> Self {
        DelayedEvent::<WasmModuleInstantiated>::new(event, id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTask {
    pub base: Task,
    pub recorder: shared_ptr<Recorder>,
}

impl RecorderTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const RECORDER_TASK_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<Recorder>>::destroy(&raw mut (*this).recorder);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(recorder: shared_ptr<Recorder>) -> Self {
        let mut this = Self { base: Task::new(), recorder: <shared_ptr<Recorder>>::new_copy(recorder) };
        this.base.vptr = &raw const RECORDER_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(QueueDelayedEventBase, delayed_events = QueueDelayedEventBase::new());
        {
            let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).recorder.arrow()).lock));
            QueueDelayedEventBase::swap(&raw mut delayed_events, &raw mut (*(*this).recorder.arrow()).delayed_events);
        }
        while !QueueDelayedEventBase::empty(&raw const delayed_events) {
            let object = (*QueueDelayedEventBase::front::<64>(&raw mut delayed_events)).arrow();
            ((**(object as *const *const DelayedEventBaseVtable)).run)(object, &raw const (*this).recorder);
            QueueDelayedEventBase::pop_3(&raw mut delayed_events);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTaskVtable {
    pub destroy: unsafe fn(*mut RecorderTask),
    pub delete: unsafe fn(*mut RecorderTask),
    pub run: unsafe fn(*mut RecorderTask),
}

pub static RECORDER_TASK_VTABLE: rt::Const<(rt::VTable<RecorderTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecorderTaskVtable {
        destroy: RecorderTask::destroy,
        delete: |p0| unsafe {
            RecorderTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: RecorderTask::run,
    },
},));

impl Recorder {
    pub unsafe fn set_embedder_recorder(
        this: *mut Self,
        isolate: *mut Isolate,
        embedder_recorder: *const shared_ptr<v8_metrics::Recorder>,
    ) {
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).foreground_task_runner,
            &mut rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                isolate as *mut v8_isolate::Isolate,
            ))
            .0,
        );
        rt::check!(
            eq_x::<v8_metrics::Recorder>((*this).embedder_recorder, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(embedder_recorder_) == nullptr"
        );
        <shared_ptr<v8_metrics::Recorder>>::assign(&raw mut (*this).embedder_recorder, *embedder_recorder);
    }

    pub unsafe fn has_embedder_recorder(this: *const Self) -> bool { !(*this).embedder_recorder.get().is_null() }

    pub unsafe fn notify_isolate_disposal(this: *mut Self) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).notify_isolate_disposal)(object);
        }
    }

    pub unsafe fn delay(this: *mut Self, event: *mut UniquePtrDelayedEventBase) {
        let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        let was_empty = QueueDelayedEventBase::empty(&raw const (*this).delayed_events);
        QueueDelayedEventBase::push_move(&raw mut (*this).delayed_events, event);
        if was_empty {
            TaskRunner::post_delayed_task(
                (*this).foreground_task_runner.arrow(),
                UniquePtrTask::from_unique_ptr::<UniquePtrRecorderTask, RecorderTask>(
                    &mut rt::scoped(make_unique::<RecorderTask>(RecorderTask::new(
                        rt::scoped(enable_shared_from_this::<Self>::shared_from_this(
                            this as *mut enable_shared_from_this<Self>,
                        ))
                        .0,
                    )))
                    .0,
                ),
                1.0,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() }),
            );
        }
    }
}
