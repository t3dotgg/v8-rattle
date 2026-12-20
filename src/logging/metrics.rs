// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h

use crate::include::{v8_isolate, v8_metrics};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_metrics::{RecorderContextId, WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    Construct_2, Delete, default_delete, enable_shared_from_this, eq_x, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::queue::QueueDelayedEventBase;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_401_VALUE, source_location};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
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

rt::forward!(Recorder as Construct_2<0>: construct(this: *mut Self) = Self::construct);
rt::forward!(Recorder as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEventBase {
    pub vptr: *const rt::Table,
}

impl DelayedEventBase {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DelayedEventBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        ((**(this as *const *const DelayedEventBaseVtable)).run)(this, recorder)
    }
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
        this.base.vptr = rt::table!(DELAYED_EVENT_WASM_MODULE_COMPILED_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event::<WasmModuleCompiled>(
            (*recorder).arrow(),
            &raw const (*this).event,
            (*this).id,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DelayedEventBase::destroy(this as *mut DelayedEventBase); }
}

impl DelayedEvent<WasmModuleInstantiated> {
    #[inline]
    pub unsafe fn new(event: *const WasmModuleInstantiated, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.base.vptr = rt::table!(DELAYED_EVENT_WASM_MODULE_INSTANTIATED_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event::<WasmModuleInstantiated>(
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
pub struct DelayedEventVtable<T> {
    pub destroy: unsafe fn(*mut DelayedEvent<T>),
    pub delete: unsafe fn(*mut DelayedEvent<T>),
    pub run: unsafe fn(*mut DelayedEvent<T>, *const shared_ptr<Recorder>),
}

impl Recorder {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add_main_thread_event<T: Copy>(this: *mut Self, event: *const T, id: RecorderContextId)
    where
        v8_metrics::Recorder: DynAddMainThreadEvent<T>,
    {
        if (*this).embedder_recorder.to_bool() {
            <v8_metrics::Recorder as DynAddMainThreadEvent<T>>::dyn_add_main_thread_event(
                (*this).embedder_recorder.arrow(),
                event,
                id,
            );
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
            &mut rt::scoped(unique_ptr::<DelayedEventBase, default_delete<DelayedEventBase>>::from_unique_ptr::<
                unique_ptr<DelayedEvent<T>, default_delete<DelayedEvent<T>>>,
                DelayedEvent<T>,
            >(
                &mut rt::scoped(make_unique::<
                    DelayedEvent<T>,
                    unique_ptr<DelayedEvent<T>, default_delete<DelayedEvent<T>>>,
                >(<DelayedEvent<T> as New<T>>::new(event, id)))
                .0,
            ))
            .0,
        );
    }
}

impl DelayedEventBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(DELAYED_EVENT_BASE_VTABLE) } }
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

impl<T: Copy> DelayedEvent<T> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DelayedEventVtable<T>)).delete)(this) }
}

pub static DELAYED_EVENT_WASM_MODULE_COMPILED_VTABLE: rt::Const<(rt::VTable<DelayedEventVtable<WasmModuleCompiled>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedEventVtable::<WasmModuleCompiled> {
            destroy: DelayedEvent::<WasmModuleCompiled>::destroy,
            delete: |p0| unsafe {
                DelayedEvent::<WasmModuleCompiled>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DelayedEvent::<WasmModuleCompiled>::run,
        },
    },));

pub static DELAYED_EVENT_WASM_MODULE_INSTANTIATED_VTABLE: rt::Const<(
    rt::VTable<DelayedEventVtable<WasmModuleInstantiated>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedEventVtable::<WasmModuleInstantiated> {
        destroy: DelayedEvent::<WasmModuleInstantiated>::destroy,
        delete: |p0| unsafe {
            DelayedEvent::<WasmModuleInstantiated>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DelayedEvent::<WasmModuleInstantiated>::run,
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub trait DynAddMainThreadEvent<T>: Sized {
    unsafe fn dyn_add_main_thread_event(this: *mut v8_metrics::Recorder, p1: *const T, p2: RecorderContextId);
}

pub trait New<T>: Sized {
    unsafe fn new(event: *const T, id: RecorderContextId) -> Self;
}

rt::forward!(DelayedEventBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl<T: Copy> Delete<(), (), ()> for DelayedEvent<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { DelayedEvent::<T>::delete(this) }
}

rt::forward!(DelayedEvent<WasmModuleCompiled> as New<WasmModuleCompiled>: new(event: *const WasmModuleCompiled, id: RecorderContextId) -> Self = DelayedEvent::<WasmModuleCompiled>::new);
#[cfg(feature = "cctest")]
rt::forward!(DelayedEvent<WasmModuleDecoded> as New<WasmModuleDecoded>: new(event: *const WasmModuleDecoded, id: RecorderContextId) -> Self = DelayedEvent::<WasmModuleDecoded>::new);
rt::forward!(DelayedEvent<WasmModuleInstantiated> as New<WasmModuleInstantiated>: new(event: *const WasmModuleInstantiated, id: RecorderContextId) -> Self = DelayedEvent::<WasmModuleInstantiated>::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTask {
    pub base: Task,
    pub recorder: shared_ptr<Recorder>,
}

impl RecorderTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RecorderTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(RECORDER_TASK_VTABLE);
        <shared_ptr<Recorder>>::destroy(&raw mut (*this).recorder);
        Task::destroy(this as *mut Task);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(RecorderTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RecorderTask {
    #[inline]
    pub unsafe fn new(recorder: shared_ptr<Recorder>) -> Self {
        let mut this = Self { base: Task::new(), recorder: <shared_ptr<Recorder>>::new_copy(recorder) };
        this.base.vptr = rt::table!(RECORDER_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(QueueDelayedEventBase, delayed_events = QueueDelayedEventBase::new());
        {
            let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*(*this).recorder.arrow()).lock));
            QueueDelayedEventBase::swap(&raw mut delayed_events, &raw mut (*(*this).recorder.arrow()).delayed_events);
        }
        while !QueueDelayedEventBase::empty(&raw const delayed_events) {
            DelayedEventBase::run(
                (*QueueDelayedEventBase::front::<64>(&raw mut delayed_events)).arrow(),
                &raw const (*this).recorder,
            );
            QueueDelayedEventBase::pop(&raw mut delayed_events);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTaskVtable {
    pub destroy: unsafe fn(*mut RecorderTask),
    pub delete: unsafe fn(*mut RecorderTask),
    pub run: unsafe fn(*mut RecorderTask),
}

#[cfg(not(feature = "libv8.so"))]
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn notify_isolate_disposal(this: *mut Self) {
        if (*this).embedder_recorder.to_bool() {
            v8_metrics::Recorder::dyn_notify_isolate_disposal((*this).embedder_recorder.arrow());
        }
    }

    pub unsafe fn delay(this: *mut Self, event: *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>) {
        let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
        let was_empty = QueueDelayedEventBase::empty(&raw const (*this).delayed_events);
        QueueDelayedEventBase::push(&raw mut (*this).delayed_events, event);
        if was_empty {
            TaskRunner::post_delayed_task(
                (*this).foreground_task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                    unique_ptr<RecorderTask, default_delete<RecorderTask>>,
                    RecorderTask,
                >(
                    &mut rt::scoped(
                        make_unique::<RecorderTask, unique_ptr<RecorderTask, default_delete<RecorderTask>>>(
                            RecorderTask::new(
                                rt::scoped(enable_shared_from_this::<Self>::shared_from_this(
                                    this as *mut enable_shared_from_this<Self>,
                                ))
                                .0,
                            ),
                        ),
                    )
                    .0,
                ),
                1.0,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_401_VALUE.p() }),
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/logging/metrics.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
