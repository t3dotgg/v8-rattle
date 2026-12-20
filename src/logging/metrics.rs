// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h

use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullCycle, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, Recorder_ContextId, Recorder_vtable,
    WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated,
};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, enable_shared_from_this, shared_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_DelayedEventBase};
use crate::lib::queue::queue_unique_ptr_DelayedEventBase;
use crate::lib::source_location::{__Cr_source_location___impl_value_263b4, source_location};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::V8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_Task {
    pub base: Task,
    pub recorder_: shared_ptr<Recorder, *mut Recorder>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_Task_vtable {
    pub destroy: unsafe fn(*mut Recorder_Task),
    pub delete: unsafe fn(*mut Recorder_Task),
    pub Run: unsafe fn(*mut Recorder_Task),
}

pub static Recorder_Task_VTABLE: rt::Const<(rt::VTable<Recorder_Task_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_Task_vtable {
        destroy: Recorder_Task::dtor,
        delete: |p0| unsafe {
            Recorder_Task::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_Task::Run,
    },
},));

impl Recorder_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Recorder_Task_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr::<Recorder, *mut Recorder>::dtor(&raw mut (*this).recorder_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(recorder: shared_ptr<Recorder, *mut Recorder>) -> Self {
        let mut this =
            Self { base: Task::new(), recorder_: shared_ptr::<Recorder, *mut Recorder>::__Cr_new_T_d58d3(recorder) };
        this.base.vptr = &raw const Recorder_Task_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut delayed_events = queue_unique_ptr_DelayedEventBase::new();
        let _delayed_events = rt::guard(&raw mut delayed_events);
        {
            let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).recorder_.op_arrow()).lock_));
            queue_unique_ptr_DelayedEventBase::swap(
                &raw mut delayed_events,
                &raw mut (*(*this).recorder_.op_arrow()).delayed_events_,
            );
        }
        while !queue_unique_ptr_DelayedEventBase::__Cr_empty_const_db18b(&raw const delayed_events) {
            let this_1 =
                (*queue_unique_ptr_DelayedEventBase::__Cr_front_b235f::<64>(&raw mut delayed_events)).op_arrow();
            ((**(this_1 as *const *const Recorder_DelayedEventBase_vtable)).Run)(this_1, &raw const (*this).recorder_);
            queue_unique_ptr_DelayedEventBase::__Cr_pop_e7720(&raw mut delayed_events);
        }
    }
}

impl Recorder {
    pub unsafe fn SetEmbedderRecorder(
        this: *mut Self,
        isolate: *mut Isolate,
        embedder_recorder: *const shared_ptr<
            crate::include::v8_metrics::Recorder,
            *mut crate::include::v8_metrics::Recorder,
        >,
    ) {
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).foreground_task_runner_,
            &mut rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                isolate as *mut crate::include::v8_isolate::Isolate,
            ))
            .0,
        );
        rt::check!(
            __Cr_op_eq_T_mutrtcvoid_1005_5d793::<crate::include::v8_metrics::Recorder>(
                (*this).embedder_recorder_,
                std::ptr::null_mut::<rt::c_void>()
            ),
            V8_Fatal,
            c"(embedder_recorder_) == nullptr"
        );
        shared_ptr::<crate::include::v8_metrics::Recorder, *mut crate::include::v8_metrics::Recorder>::__Cr_op_assign_T_ad9e7(&raw mut (*this).embedder_recorder_, *embedder_recorder);
    }

    pub unsafe fn HasEmbedderRecorder(this: *const Self) -> bool { !(*this).embedder_recorder_.get().is_null() }

    pub unsafe fn NotifyIsolateDisposal(this: *mut Self) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).NotifyIsolateDisposal)(this_1);
        }
    }

    pub unsafe fn Delay(this: *mut Self, event: *mut unique_ptr_DelayedEventBase) {
        let _lock_scope = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        let was_empty = queue_unique_ptr_DelayedEventBase::__Cr_empty_const_db18b(&raw const (*this).delayed_events_);
        queue_unique_ptr_DelayedEventBase::__Cr_push_T_ea41d(&raw mut (*this).delayed_events_, event);
        if was_empty {
            TaskRunner::PostDelayedTask(
                (*this).foreground_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<Recorder_Task>(
                    &mut rt::scoped(make_unique_T_712::<Recorder_Task>(Recorder_Task::new(
                        rt::scoped(enable_shared_from_this::<Self>::shared_from_this(
                            this as *mut enable_shared_from_this<Self>,
                        ))
                        .0,
                    )))
                    .0,
                ),
                1.0,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_263b4.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder {
    pub base: enable_shared_from_this<Recorder>,
    pub lock_: Mutex,
    pub foreground_task_runner_: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub embedder_recorder_: shared_ptr<crate::include::v8_metrics::Recorder, *mut crate::include::v8_metrics::Recorder>,
    pub delayed_events_: queue_unique_ptr_DelayedEventBase,
}

impl Recorder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut enable_shared_from_this<Self>) = enable_shared_from_this::<Self>::new();
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).foreground_task_runner_ = shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_2f63b();
        (*this).embedder_recorder_ = shared_ptr::<
            crate::include::v8_metrics::Recorder,
            *mut crate::include::v8_metrics::Recorder,
        >::__Cr_new_2f63b();
        (*this).delayed_events_ = queue_unique_ptr_DelayedEventBase::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        queue_unique_ptr_DelayedEventBase::__Cr_dtor_00890(&raw mut (*this).delayed_events_);
        shared_ptr::<crate::include::v8_metrics::Recorder, *mut crate::include::v8_metrics::Recorder>::dtor(
            &raw mut (*this).embedder_recorder_,
        );
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).foreground_task_runner_);
        Mutex::dtor(&raw mut (*this).lock_);
        enable_shared_from_this::<Self>::dtor(this as *mut enable_shared_from_this<Self>);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_4cdc(
        this: *mut Self,
        event: *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_3)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_fa42(
        this: *mut Self,
        event: *const GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_5)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionFullCycle(
        this: *mut Self,
        event: *const GarbageCollectionFullCycle,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionYoungCycle(
        this: *mut Self,
        event: *const GarbageCollectionYoungCycle,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_6)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleCompiled(
        this: *mut Self,
        event: *const WasmModuleCompiled,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_8)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleDecoded(
        this: *mut Self,
        event: *const WasmModuleDecoded,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_7)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleInstantiated(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_9)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn DelayMainThreadEvent_WasmModuleCompiled(
        this: *mut Self,
        event: *const WasmModuleCompiled,
        id: Recorder_ContextId,
    ) {
        if !(*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            return;
        }
        Self::Delay(
            this,
            &mut rt::scoped(unique_ptr_DelayedEventBase::__Cr_new_T_192_5224d::<
                Recorder_DelayedEvent<WasmModuleCompiled>,
            >(
                &mut rt::scoped(make_unique_T_712::<Recorder_DelayedEvent<WasmModuleCompiled>>(
                    Recorder_DelayedEvent::<WasmModuleCompiled>::new_WasmModuleCompiled_ref(event, id),
                ))
                .0,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn DelayMainThreadEvent_WasmModuleInstantiated(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: Recorder_ContextId,
    ) {
        if !(*this).embedder_recorder_.__Cr_to_bool_const_8afed() {
            return;
        }
        Self::Delay(
            this,
            &mut rt::scoped(unique_ptr_DelayedEventBase::__Cr_new_T_192_5224d::<
                Recorder_DelayedEvent<WasmModuleInstantiated>,
            >(
                &mut rt::scoped(make_unique_T_712::<Recorder_DelayedEvent<WasmModuleInstantiated>>(
                    Recorder_DelayedEvent::<WasmModuleInstantiated>::new_WasmModuleInstantiated_ref(event, id),
                ))
                .0,
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEventBase_vtable {
    pub destroy: unsafe fn(*mut Recorder_DelayedEventBase),
    pub delete: unsafe fn(*mut Recorder_DelayedEventBase),
    pub Run: unsafe fn(*mut Recorder_DelayedEventBase, *const shared_ptr<Recorder, *mut Recorder>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEventBase {
    pub vptr: *const rt::Table,
}

pub static Recorder_DelayedEventBase_VTABLE: rt::Const<(rt::VTable<Recorder_DelayedEventBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Recorder_DelayedEventBase_vtable {
            destroy: Recorder_DelayedEventBase::dtor,
            delete: |p0| unsafe {
                Recorder_DelayedEventBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Recorder_DelayedEventBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Recorder_DelayedEventBase_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent<T> {
    pub base: Recorder_DelayedEventBase,
    pub event_: T,
    pub id_: Recorder_ContextId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent_vtable<T> {
    pub destroy: unsafe fn(*mut Recorder_DelayedEvent<T>),
    pub delete: unsafe fn(*mut Recorder_DelayedEvent<T>),
    pub Run: unsafe fn(*mut Recorder_DelayedEvent<T>, *const shared_ptr<Recorder, *mut Recorder>),
}

pub static Recorder_DelayedEvent_WasmModuleCompiled_VTABLE: rt::Const<(
    rt::VTable<Recorder_DelayedEvent_vtable<WasmModuleCompiled>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_DelayedEvent_vtable::<WasmModuleCompiled> {
        destroy: Recorder_DelayedEvent::<WasmModuleCompiled>::metrics_dtor_bbd39,
        delete: |p0| unsafe {
            Recorder_DelayedEvent::<WasmModuleCompiled>::metrics_dtor_bbd39(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_DelayedEvent::<WasmModuleCompiled>::metrics_Run_shared_ptr_Recorder_ref_b1275,
    },
},));

impl Recorder_DelayedEvent<WasmModuleCompiled> {
    #[inline]
    pub unsafe fn metrics_dtor_bbd39(this: *mut Self) {
        Recorder_DelayedEventBase::dtor(this as *mut Recorder_DelayedEventBase);
    }

    #[inline]
    pub unsafe fn new_WasmModuleCompiled_ref(event: *const WasmModuleCompiled, id: Recorder_ContextId) -> Self {
        let mut this = Self { base: Recorder_DelayedEventBase::new(), event_: *event, id_: id };
        this.base.vptr = &raw const Recorder_DelayedEvent_WasmModuleCompiled_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn metrics_Run_shared_ptr_Recorder_ref_b1275(
        this: *mut Self,
        recorder: *const shared_ptr<Recorder, *mut Recorder>,
    ) {
        Recorder::AddMainThreadEvent_WasmModuleCompiled((*recorder).op_arrow(), &raw const (*this).event_, (*this).id_);
    }
}

pub static Recorder_DelayedEvent_WasmModuleInstantiated_VTABLE: rt::Const<(
    rt::VTable<Recorder_DelayedEvent_vtable<WasmModuleInstantiated>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_DelayedEvent_vtable::<WasmModuleInstantiated> {
        destroy: Recorder_DelayedEvent::<WasmModuleInstantiated>::metrics_dtor_0e1be,
        delete: |p0| unsafe {
            Recorder_DelayedEvent::<WasmModuleInstantiated>::metrics_dtor_0e1be(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_DelayedEvent::<WasmModuleInstantiated>::metrics_Run_shared_ptr_Recorder_ref_982ce,
    },
},));

impl Recorder_DelayedEvent<WasmModuleInstantiated> {
    #[inline]
    pub unsafe fn metrics_dtor_0e1be(this: *mut Self) {
        Recorder_DelayedEventBase::dtor(this as *mut Recorder_DelayedEventBase);
    }

    #[inline]
    pub unsafe fn new_WasmModuleInstantiated_ref(event: *const WasmModuleInstantiated, id: Recorder_ContextId) -> Self {
        let mut this = Self { base: Recorder_DelayedEventBase::new(), event_: *event, id_: id };
        this.base.vptr = &raw const Recorder_DelayedEvent_WasmModuleInstantiated_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn metrics_Run_shared_ptr_Recorder_ref_982ce(
        this: *mut Self,
        recorder: *const shared_ptr<Recorder, *mut Recorder>,
    ) {
        Recorder::AddMainThreadEvent_WasmModuleInstantiated(
            (*recorder).op_arrow(),
            &raw const (*this).event_,
            (*this).id_,
        );
    }
}
