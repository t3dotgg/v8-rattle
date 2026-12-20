// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h

use crate::include::v8_metrics::{
    GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionYoungCycle, Recorder_ContextId,
    Recorder_vtable, WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated,
};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_Recorder_1edf9, __Cr_shared_ptr_Recorder_807f7, enable_shared_from_this_Recorder, op_eq_Recorder,
    shared_ptr_TaskRunner,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_263b4, source_location};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_526c, make_unique_7a45, make_unique_Task_shared_ptr_Recorder_0,
    unique_ptr_DelayedEventBase,
};
use crate::src::copies::lib::queue::queue_unique_ptr_DelayedEventBase;
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::V8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_Task {
    pub base: Task,
    pub recorder_: __Cr_shared_ptr_Recorder_807f7,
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
        __Cr_shared_ptr_Recorder_807f7::dtor(&raw mut (*this).recorder_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(recorder: __Cr_shared_ptr_Recorder_807f7) -> Self {
        let mut this = Self {
            base: Task::new(),
            recorder_: __Cr_shared_ptr_Recorder_807f7::__Cr_new_shared_ptr_Recorder_ref_eeebe(recorder),
        };
        this.base.vptr = &raw const Recorder_Task_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut delayed_events = queue_unique_ptr_DelayedEventBase::new();
        let _delayed_events = rt::guard(&raw mut delayed_events);
        {
            let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*(*this).recorder_.op_arrow()).lock_));
            queue_unique_ptr_DelayedEventBase::swap(
                &raw mut delayed_events,
                &raw mut (*(*this).recorder_.op_arrow()).delayed_events_,
            );
        }
        while !queue_unique_ptr_DelayedEventBase::empty(&raw const delayed_events) {
            let this_1 = (*queue_unique_ptr_DelayedEventBase::front(&raw mut delayed_events)).op_arrow();
            ((**(this_1 as *const *const Recorder_DelayedEventBase_vtable)).Run)(this_1, &raw const (*this).recorder_);
            queue_unique_ptr_DelayedEventBase::pop(&raw mut delayed_events);
        }
    }
}

impl Recorder {
    pub unsafe fn SetEmbedderRecorder(
        this: *mut Self,
        isolate: *mut Isolate,
        embedder_recorder: *const __Cr_shared_ptr_Recorder_1edf9,
    ) {
        shared_ptr_TaskRunner::op_assign(
            &raw mut (*this).foreground_task_runner_,
            &mut rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                isolate as *mut crate::include::v8_isolate::Isolate,
            ))
            .0,
        );
        rt::check!(
            op_eq_Recorder((*this).embedder_recorder_, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(embedder_recorder_) == nullptr"
        );
        __Cr_shared_ptr_Recorder_1edf9::op_assign(&raw mut (*this).embedder_recorder_, *embedder_recorder);
    }

    pub unsafe fn HasEmbedderRecorder(this: *const Self) -> bool { !(*this).embedder_recorder_.get().is_null() }

    pub unsafe fn NotifyIsolateDisposal(this: *mut Self) {
        if (*this).embedder_recorder_.to_bool() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).NotifyIsolateDisposal)(this_1);
        }
    }

    pub unsafe fn Delay(this: *mut Self, event: *mut unique_ptr_DelayedEventBase) {
        let _lock_scope = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        let was_empty = queue_unique_ptr_DelayedEventBase::empty(&raw const (*this).delayed_events_);
        queue_unique_ptr_DelayedEventBase::push(&raw mut (*this).delayed_events_, event);
        if was_empty {
            TaskRunner::PostDelayedTask(
                (*this).foreground_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_Task_4bab(
                    &mut rt::scoped(make_unique_Task_shared_ptr_Recorder_0(
                        rt::scoped(enable_shared_from_this_Recorder::shared_from_this(
                            this as *mut enable_shared_from_this_Recorder,
                        ))
                        .0,
                    ))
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
    pub base: enable_shared_from_this_Recorder,
    pub lock_: Mutex,
    pub foreground_task_runner_: shared_ptr_TaskRunner,
    pub embedder_recorder_: __Cr_shared_ptr_Recorder_1edf9,
    pub delayed_events_: queue_unique_ptr_DelayedEventBase,
}

impl Recorder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut enable_shared_from_this_Recorder) = enable_shared_from_this_Recorder::new();
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).foreground_task_runner_ = shared_ptr_TaskRunner::new();
        (*this).embedder_recorder_ = __Cr_shared_ptr_Recorder_1edf9::new();
        (*this).delayed_events_ = queue_unique_ptr_DelayedEventBase::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        queue_unique_ptr_DelayedEventBase::dtor(&raw mut (*this).delayed_events_);
        __Cr_shared_ptr_Recorder_1edf9::dtor(&raw mut (*this).embedder_recorder_);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).foreground_task_runner_);
        Mutex::dtor(&raw mut (*this).lock_);
        enable_shared_from_this_Recorder::dtor(this as *mut enable_shared_from_this_Recorder);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_4cdc(
        this: *mut Self,
        event: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.to_bool() {
            let this_1 = (*this).embedder_recorder_.op_arrow();
            ((**(this_1 as *const *const Recorder_vtable)).AddMainThreadEvent_3)(this_1, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_fa42(
        this: *mut Self,
        event: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
        id: Recorder_ContextId,
    ) {
        if (*this).embedder_recorder_.to_bool() {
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
        if (*this).embedder_recorder_.to_bool() {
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
        if (*this).embedder_recorder_.to_bool() {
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
        if (*this).embedder_recorder_.to_bool() {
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
        if (*this).embedder_recorder_.to_bool() {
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
        if (*this).embedder_recorder_.to_bool() {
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
        if !(*this).embedder_recorder_.to_bool() {
            return;
        }
        Self::Delay(
            this,
            &mut rt::scoped(unique_ptr_DelayedEventBase::new_baf9(&mut rt::scoped(make_unique_526c(event, id)).0)).0,
        );
    }

    #[inline]
    pub unsafe fn DelayMainThreadEvent_WasmModuleInstantiated(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: Recorder_ContextId,
    ) {
        if !(*this).embedder_recorder_.to_bool() {
            return;
        }
        Self::Delay(
            this,
            &mut rt::scoped(unique_ptr_DelayedEventBase::new_a384(&mut rt::scoped(make_unique_7a45(event, id)).0)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEventBase_vtable {
    pub destroy: unsafe fn(*mut Recorder_DelayedEventBase),
    pub delete: unsafe fn(*mut Recorder_DelayedEventBase),
    pub Run: unsafe fn(*mut Recorder_DelayedEventBase, *const __Cr_shared_ptr_Recorder_807f7),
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
pub struct Recorder_DelayedEvent_WasmModuleCompiled {
    pub base: Recorder_DelayedEventBase,
    pub event_: WasmModuleCompiled,
    pub id_: Recorder_ContextId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent_WasmModuleCompiled_vtable {
    pub destroy: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleCompiled),
    pub delete: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleCompiled),
    pub Run: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleCompiled, *const __Cr_shared_ptr_Recorder_807f7),
}

pub static Recorder_DelayedEvent_WasmModuleCompiled_VTABLE: rt::Const<(
    rt::VTable<Recorder_DelayedEvent_WasmModuleCompiled_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_DelayedEvent_WasmModuleCompiled_vtable {
        destroy: Recorder_DelayedEvent_WasmModuleCompiled::dtor,
        delete: |p0| unsafe {
            Recorder_DelayedEvent_WasmModuleCompiled::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_DelayedEvent_WasmModuleCompiled::Run,
    },
},));

impl Recorder_DelayedEvent_WasmModuleCompiled {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Recorder_DelayedEventBase::dtor(this as *mut Recorder_DelayedEventBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent_WasmModuleInstantiated {
    pub base: Recorder_DelayedEventBase,
    pub event_: WasmModuleInstantiated,
    pub id_: Recorder_ContextId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_DelayedEvent_WasmModuleInstantiated_vtable {
    pub destroy: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleInstantiated),
    pub delete: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleInstantiated),
    pub Run: unsafe fn(*mut Recorder_DelayedEvent_WasmModuleInstantiated, *const __Cr_shared_ptr_Recorder_807f7),
}

pub static Recorder_DelayedEvent_WasmModuleInstantiated_VTABLE: rt::Const<(
    rt::VTable<Recorder_DelayedEvent_WasmModuleInstantiated_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_DelayedEvent_WasmModuleInstantiated_vtable {
        destroy: Recorder_DelayedEvent_WasmModuleInstantiated::dtor,
        delete: |p0| unsafe {
            Recorder_DelayedEvent_WasmModuleInstantiated::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Recorder_DelayedEvent_WasmModuleInstantiated::Run,
    },
},));

impl Recorder_DelayedEvent_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Recorder_DelayedEventBase::dtor(this as *mut Recorder_DelayedEventBase); }
}

impl Recorder_DelayedEvent_WasmModuleCompiled {
    #[inline]
    pub unsafe fn new(event: *const WasmModuleCompiled, id: Recorder_ContextId) -> Self {
        let mut this = Self { base: Recorder_DelayedEventBase::new(), event_: *event, id_: id };
        this.base.vptr = &raw const Recorder_DelayedEvent_WasmModuleCompiled_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl Recorder_DelayedEvent_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn new(event: *const WasmModuleInstantiated, id: Recorder_ContextId) -> Self {
        let mut this = Self { base: Recorder_DelayedEventBase::new(), event_: *event, id_: id };
        this.base.vptr = &raw const Recorder_DelayedEvent_WasmModuleInstantiated_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl Recorder_DelayedEvent_WasmModuleCompiled {
    #[inline]
    pub unsafe fn Run(this: *mut Self, recorder: *const __Cr_shared_ptr_Recorder_807f7) {
        Recorder::AddMainThreadEvent_WasmModuleCompiled((*recorder).op_arrow(), &raw const (*this).event_, (*this).id_);
    }
}

impl Recorder_DelayedEvent_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn Run(this: *mut Self, recorder: *const __Cr_shared_ptr_Recorder_807f7) {
        Recorder::AddMainThreadEvent_WasmModuleInstantiated(
            (*recorder).op_arrow(),
            &raw const (*this).event_,
            (*this).id_,
        );
    }
}
