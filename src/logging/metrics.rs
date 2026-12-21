// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h

use std::ptr;
use crate::include::v8_metrics;
use crate::include::v8_metrics::{RecorderContextId, WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    default_delete, enable_shared_from_this, eq_value_ptrrtcvoid, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::queue::QueueDelayedEventBase;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_545_VALUE, source_location};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::V8;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder {
    pub base: enable_shared_from_this<Recorder>,
    pub lock: Mutex,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
    pub embedder_recorder: shared_ptr<v8_metrics::Recorder>,
    pub delayed_events: QueueDelayedEventBase,
}

rt::derives!(Recorder, base: enable_shared_from_this<Recorder>);

impl Recorder {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<enable_shared_from_this<Self>>().m() = enable_shared_from_this::new();
        self.lock.construct();
        self.m().foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        self.m().embedder_recorder = <shared_ptr<v8_metrics::Recorder>>::new();
        self.m().delayed_events = QueueDelayedEventBase::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.delayed_events.destroy::<64, 64>();
        self.embedder_recorder.destroy();
        self.foreground_task_runner.destroy();
        self.lock.destroy();
        enable_shared_from_this::<Self>::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEventBase {
    pub vptr: Ptr<rt::Table>,
}

impl DelayedEventBase {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DelayedEventBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn run(&self, recorder: Ptr<shared_ptr<Recorder>>) {
        ((*self.p().cast::<Ptr<DelayedEventBaseVtable>>()).run)(self.p().raw(), recorder.raw())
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

rt::derives!([T: Copy] DelayedEvent<T>, base: DelayedEventBase);

impl DelayedEvent<WasmModuleCompiled> {
    #[inline]
    pub unsafe fn new(event: Ptr<WasmModuleCompiled>, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.vptr = Ptr::new(rt::table!(DELAYED_EVENT_WASM_MODULE_COMPILED_VTABLE));
        this
    }
}

impl DelayedEvent<WasmModuleInstantiated> {
    #[inline]
    pub unsafe fn new(event: Ptr<WasmModuleInstantiated>, id: RecorderContextId) -> Self {
        let mut this = Self { base: DelayedEventBase::new(), event: *event, id };
        this.vptr = Ptr::new(rt::table!(DELAYED_EVENT_WASM_MODULE_INSTANTIATED_VTABLE));
        this
    }
}

impl<T: Copy> DelayedEvent<T> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, recorder: Ptr<shared_ptr<Recorder>>)
    where
        v8_metrics::Recorder: DynAddMainThreadEvent<T>,
    {
        recorder.add_main_thread_event(self.event.p(), self.id);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DelayedEventVtable<T>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DelayedEventBase::destroy(self); }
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
    pub unsafe fn add_main_thread_event<T: Copy>(&self, event: Ptr<T>, id: RecorderContextId)
    where
        v8_metrics::Recorder: DynAddMainThreadEvent<T>,
    {
        if self.embedder_recorder.to_bool() {
            <v8_metrics::Recorder as DynAddMainThreadEvent<T>>::dyn_add_main_thread_event(
                &self.embedder_recorder,
                event,
                id,
            );
        }
    }

    #[inline]
    pub unsafe fn delay_main_thread_event<T: Copy>(&self, event: Ptr<T>, id: RecorderContextId)
    where
        unique_ptr<DelayedEvent<T>, default_delete<DelayedEvent<T>>>: rt::Destroy,
        DelayedEvent<T>: New<T>,
    {
        if !self.embedder_recorder.to_bool() {
            return;
        }
        self.delay(Ptr::to(
            &mut rt::scoped(unique_ptr::<DelayedEventBase, default_delete<DelayedEventBase>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<DelayedEvent<T>, default_delete<DelayedEvent<T>>>>(
                        <DelayedEvent<T> as New<T>>::new(event, id),
                    ))
                    .0,
                ),
            ))
            .0,
        ));
    }
}

impl DelayedEventBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(DELAYED_EVENT_BASE_VTABLE)) } }
}

pub static DELAYED_EVENT_BASE_VTABLE: rt::Const<(rt::VTable<DelayedEventBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DelayedEventBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| rt::pure_virtual(),
    },
},));

pub static DELAYED_EVENT_WASM_MODULE_COMPILED_VTABLE: rt::Const<(rt::VTable<DelayedEventVtable<WasmModuleCompiled>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DelayedEventVtable::<WasmModuleCompiled> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));

pub static DELAYED_EVENT_WASM_MODULE_INSTANTIATED_VTABLE: rt::Const<(
    rt::VTable<DelayedEventVtable<WasmModuleInstantiated>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DelayedEventVtable::<WasmModuleInstantiated> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub trait DynAddMainThreadEvent<T>: Sized {
    unsafe fn dyn_add_main_thread_event(&self, p1: Ptr<T>, p2: RecorderContextId);
}

pub trait New<T>: Sized {
    unsafe fn new(event: Ptr<T>, id: RecorderContextId) -> Self;
}

rt::forward!(DelayedEvent<WasmModuleCompiled> as New<WasmModuleCompiled>: new(event: Ptr<WasmModuleCompiled>, id: RecorderContextId) -> Self = Self::new);
#[cfg(feature = "cctest")]
rt::forward!(DelayedEvent<WasmModuleDecoded> as New<WasmModuleDecoded>: new(event: Ptr<WasmModuleDecoded>, id: RecorderContextId) -> Self = Self::new);
rt::forward!(DelayedEvent<WasmModuleInstantiated> as New<WasmModuleInstantiated>: new(event: Ptr<WasmModuleInstantiated>, id: RecorderContextId) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTask {
    pub base: Task,
    pub recorder: shared_ptr<Recorder>,
}

rt::derives!(RecorderTask, base: Task);

impl RecorderTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RecorderTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RECORDER_TASK_VTABLE));
        self.recorder.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(recorder: shared_ptr<Recorder>) -> Self {
        let mut this = Self { base: Task::new(), recorder: shared_ptr::new_copy(recorder) };
        this.vptr = Ptr::new(rt::table!(RECORDER_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(QueueDelayedEventBase, delayed_events = QueueDelayedEventBase::new());
        {
            let _lock_scope = rt::scoped(MutexGuard::new(self.recorder.lock.p()));
            delayed_events.swap(self.recorder.delayed_events.p());
        }
        while !delayed_events.empty() {
            delayed_events.front::<64>().run(self.recorder.p());
            delayed_events.pop::<64>();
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
    type_info: ptr::null(),
    slots: RecorderTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

impl Recorder {
    pub unsafe fn set_embedder_recorder(
        &self,
        isolate: Ptr<Isolate>,
        embedder_recorder: Ptr<shared_ptr<v8_metrics::Recorder>>,
    ) {
        self.foreground_task_runner.assign_move(Ptr::to(
            &mut rt::scoped(V8::get_current_platform().get_foreground_task_runner(isolate.cast())).0,
        ));
        rt::check!(
            eq_value_ptrrtcvoid(self.embedder_recorder, Ptr::null()),
            v8_fatal,
            c"(embedder_recorder_) == nullptr"
        );
        self.embedder_recorder.assign(*embedder_recorder);
    }

    pub unsafe fn has_embedder_recorder(&self) -> bool { !self.embedder_recorder.get().is_null() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn notify_isolate_disposal(&self) {
        if self.embedder_recorder.to_bool() {
            self.embedder_recorder.dyn_notify_isolate_disposal();
        }
    }

    pub unsafe fn delay(&self, event: Ptr<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>) {
        let _lock_scope = rt::scoped(MutexGuard::new(self.lock.p()));
        let was_empty = self.delayed_events.empty();
        self.delayed_events.push(event);
        if was_empty {
            self.foreground_task_runner.post_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<RecorderTask, default_delete<RecorderTask>>>(
                        RecorderTask::new(rt::scoped(self.shared_from_this()).0),
                    ))
                    .0,
                )),
                1.0,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_545_VALUE.p() }),
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/logging/metrics.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
