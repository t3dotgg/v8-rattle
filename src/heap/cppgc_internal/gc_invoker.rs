// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-invoker.cc, src/heap/cppgc-internal/gc-invoker.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{Heap_StackSupport, heap_marking_type, heap_stack_support, heap_sweeping_type};
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{Task, TaskRunner, TaskRunner_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_GCInvokerImpl};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::{__Cr_source_location___impl_value_40104, source_location};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_GCInvokerImpl_0;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollector_vtable};
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::task_handle::{SingleThreadedHandle, SingleThreadedHandle_NonEmptyTag};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvoker_GCInvokerImpl_vtable {
    pub CollectGarbage: unsafe fn(*mut GCInvoker_GCInvokerImpl, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut GCInvoker_GCInvokerImpl, GCConfig),
    pub RetryAllocate: unsafe fn(*mut GCInvoker_GCInvokerImpl, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GCInvoker_GCInvokerImpl) -> usize,
    pub overridden_stack_state: unsafe fn(*const GCInvoker_GCInvokerImpl) -> __Cr_optional_15d95<i32>,
    pub set_override_stack_state: unsafe fn(*mut GCInvoker_GCInvokerImpl, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut GCInvoker_GCInvokerImpl),
    pub UpdateAllocationTimeout: unsafe fn(*mut GCInvoker_GCInvokerImpl) -> __Cr_optional_15d95<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvoker_GCInvokerImpl {
    pub base: GarbageCollector,
    pub collector_: *mut GarbageCollector,
    pub platform_: *mut Platform,
    pub stack_support_: Heap_StackSupport,
    pub gc_task_handle_: SingleThreadedHandle,
}

pub static GCInvoker_GCInvokerImpl_VTABLE: rt::Const<(rt::VTable<GCInvoker_GCInvokerImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCInvoker_GCInvokerImpl_vtable {
            CollectGarbage: GCInvoker_GCInvokerImpl::CollectGarbage,
            StartIncrementalGarbageCollection: GCInvoker_GCInvokerImpl::StartIncrementalGarbageCollection,
            RetryAllocate: GCInvoker_GCInvokerImpl::RetryAllocate,
            epoch: GCInvoker_GCInvokerImpl::epoch,
            overridden_stack_state: GCInvoker_GCInvokerImpl::overridden_stack_state,
            set_override_stack_state: GCInvoker_GCInvokerImpl::set_override_stack_state,
            clear_overridden_stack_state: GCInvoker_GCInvokerImpl::clear_overridden_stack_state,
            UpdateAllocationTimeout: GCInvoker_GCInvokerImpl::UpdateAllocationTimeout,
        },
    },));

impl GCInvoker_GCInvokerImpl {
    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).epoch)((*this).collector_)
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> __Cr_optional_15d95<i32> {
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).overridden_stack_state)((*this).collector_)
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).set_override_stack_state)(
            (*this).collector_,
            state,
        );
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).clear_overridden_stack_state)(
            (*this).collector_,
        );
    }

    #[inline]
    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> __Cr_optional_15d95<i32> {
        __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvoker_GCInvokerImpl_GCTask {
    pub base: Task,
    pub collector_: *mut GarbageCollector,
    pub config_: GCConfig,
    pub handle_: SingleThreadedHandle,
    pub saved_epoch_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvoker_GCInvokerImpl_GCTask_vtable {
    pub destroy: unsafe fn(*mut GCInvoker_GCInvokerImpl_GCTask),
    pub delete: unsafe fn(*mut GCInvoker_GCInvokerImpl_GCTask),
    pub Run: unsafe fn(*mut GCInvoker_GCInvokerImpl_GCTask),
}

pub static GCInvoker_GCInvokerImpl_GCTask_VTABLE: rt::Const<(rt::VTable<GCInvoker_GCInvokerImpl_GCTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCInvoker_GCInvokerImpl_GCTask_vtable {
            destroy: GCInvoker_GCInvokerImpl_GCTask::dtor,
            delete: |p0| unsafe {
                GCInvoker_GCInvokerImpl_GCTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: GCInvoker_GCInvokerImpl_GCTask::Run,
        },
    },));

impl GCInvoker_GCInvokerImpl_GCTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SingleThreadedHandle::dtor(&raw mut (*this).handle_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Post(
        collector: *mut GarbageCollector,
        runner: *mut TaskRunner,
        config: GCConfig,
    ) -> SingleThreadedHandle {
        let mut task = make_unique_T_712::<Self>(Self::new(collector, config));
        let _task = rt::guard(&raw mut task);
        let mut handle = Self::GetHandle(task.op_arrow());
        let _handle = rt::guard(&raw mut handle);
        TaskRunner::PostNonNestableTask(
            runner,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<Self>(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_40104.p() }),
        );
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn new(collector: *mut GarbageCollector, config: GCConfig) -> Self {
        let mut this = Self {
            base: Task::new(),
            collector_: collector,
            config_: config,
            handle_: SingleThreadedHandle::new_NonEmptyTag(SingleThreadedHandle_NonEmptyTag { _empty: 0 }),
            saved_epoch_: ((**(collector as *const *const GarbageCollector_vtable)).epoch)(collector),
        };
        this.base.vptr = &raw const GCInvoker_GCInvokerImpl_GCTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        if (*this).handle_.IsCanceled()
            || ((**((*this).collector_ as *const *const GarbageCollector_vtable)).epoch)((*this).collector_)
                != (*this).saved_epoch_
        {
            return;
        }
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).set_override_stack_state)(
            (*this).collector_,
            embedder_stack_state::kNoHeapPointers,
        );
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).CollectGarbage)(
            (*this).collector_,
            (*this).config_,
        );
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).clear_overridden_stack_state)(
            (*this).collector_,
        );
        SingleThreadedHandle::Cancel(&raw mut (*this).handle_);
    }

    #[inline]
    pub unsafe fn GetHandle(this: *mut Self) -> SingleThreadedHandle {
        SingleThreadedHandle::new_SingleThreadedHandle_ref((*this).handle_)
    }
}

impl GCInvoker_GCInvokerImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        collector: *mut GarbageCollector,
        platform: *mut Platform,
        stack_support: Heap_StackSupport,
    ) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const GCInvoker_GCInvokerImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector_ = collector;
        (*this).platform_ = platform;
        (*this).stack_support_ = stack_support;
        (*this).gc_task_handle_ = SingleThreadedHandle::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).gc_task_handle_.to_bool() {
            SingleThreadedHandle::Cancel(&raw mut (*this).gc_task_handle_);
        }
        SingleThreadedHandle::dtor(&raw mut (*this).gc_task_handle_);
    }

    pub unsafe fn CollectGarbage(this: *mut Self, mut config: GCConfig) {
        if config.stack_state == embedder_stack_state::kNoHeapPointers
            || (*this).stack_support_ == heap_stack_support::kSupportsConservativeStackScan
        {
            ((**((*this).collector_ as *const *const GarbageCollector_vtable)).CollectGarbage)(
                (*this).collector_,
                config,
            );
        } else if {
            rt::temp!(t_2, shared_ptr<TaskRunner, *mut TaskRunner>);
            rt::temp!(t_3, shared_ptr<TaskRunner, *mut TaskRunner>);
            *t_2.p() = Platform::GetForegroundTaskRunner((*this).platform_);
            (*t_2.live()).__Cr_to_bool_const_8afed() && {
                *t_3.p() = Platform::GetForegroundTaskRunner((*this).platform_);
                let this_1 = (*t_3.live()).op_arrow() as *const TaskRunner;
                ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1)
            }
        } {
            if !(*this).gc_task_handle_.to_bool() {
                // Force a precise GC since it will run in a non-nestable task.
                config.stack_state = embedder_stack_state::kNoHeapPointers;
                SingleThreadedHandle::op_assign(
                    &raw mut (*this).gc_task_handle_,
                    &mut rt::scoped(GCInvoker_GCInvokerImpl_GCTask::Post(
                        (*this).collector_,
                        rt::scoped(Platform::GetForegroundTaskRunner((*this).platform_)).0.get(),
                        config,
                    ))
                    .0,
                );
            }
        }
    }

    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, config: GCConfig) {
        if {
            rt::temp!(t_2, shared_ptr<TaskRunner, *mut TaskRunner>);
            rt::temp!(t_3, shared_ptr<TaskRunner, *mut TaskRunner>);
            (*this).stack_support_ != heap_stack_support::kSupportsConservativeStackScan
                && (!(*{
                    *t_2.p() = Platform::GetForegroundTaskRunner((*this).platform_);
                    t_2.live()
                })
                .__Cr_to_bool_const_8afed()
                    || !{
                        *t_3.p() = Platform::GetForegroundTaskRunner((*this).platform_);
                        let this_1 = (*t_3.live()).op_arrow() as *const TaskRunner;
                        ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1)
                    })
        } {
            // In this configuration the GC finalization can only be triggered through
            // ForceGarbageCollectionSlow. If incremental GC is started, there is no
            // way to know how long it will remain enabled (and the write barrier with
            // it). For that reason, we do not support running incremental GCs in this
            // configuration.
            return;
        }
        // No need to postpone starting incremental GC since the stack is not scanned
        // until GC finalization.
        ((**((*this).collector_ as *const *const GarbageCollector_vtable)).StartIncrementalGarbageCollection)(
            (*this).collector_,
            config,
        );
    }

    pub unsafe fn RetryAllocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        for _ in 0..2i32 {
            Self::CollectGarbage(
                this,
                GCConfig {
                    collection_type: collection_type::kMajor,
                    stack_state: embedder_stack_state::kMayContainHeapPointers,
                    marking_type: heap_marking_type::kAtomic,
                    sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
                    free_memory_handling: free_memory_handling::kReleaseMemory,
                    is_forced_gc: marking_config_is_forced_gc::kNotForced,
                },
            );
            let result = allocate.call();
            if result {
                return true;
            }
        }
        false
    }
}

impl GCInvoker {
    pub unsafe fn ctor(
        this: *mut Self,
        collector: *mut GarbageCollector,
        platform: *mut Platform,
        stack_support: Heap_StackSupport,
    ) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const GCInvoker_VTABLE.0.0.slots as *const rt::Table;
        (*this).impl_ = make_unique_GCInvokerImpl_0(collector, platform, stack_support);
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_GCInvokerImpl::__Cr_dtor_b149e(&raw mut (*this).impl_); }

    pub unsafe fn CollectGarbage(this: *mut Self, config: GCConfig) {
        GCInvoker_GCInvokerImpl::CollectGarbage((*this).impl_.op_arrow(), config);
    }

    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, config: GCConfig) {
        GCInvoker_GCInvokerImpl::StartIncrementalGarbageCollection((*this).impl_.op_arrow(), config);
    }

    pub unsafe fn RetryAllocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        GCInvoker_GCInvokerImpl::RetryAllocate((*this).impl_.op_arrow(), allocate)
    }

    pub unsafe fn epoch(this: *const Self) -> usize { GCInvoker_GCInvokerImpl::epoch((*this).impl_.op_arrow()) }

    pub unsafe fn overridden_stack_state(this: *const Self) -> __Cr_optional_15d95<i32> {
        GCInvoker_GCInvokerImpl::overridden_stack_state((*this).impl_.op_arrow())
    }

    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        GCInvoker_GCInvokerImpl::set_override_stack_state((*this).impl_.op_arrow(), state);
    }

    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        GCInvoker_GCInvokerImpl::clear_overridden_stack_state((*this).impl_.op_arrow());
    }

    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> __Cr_optional_15d95<i32> {
        GCInvoker_GCInvokerImpl::UpdateAllocationTimeout((*this).impl_.op_arrow())
    }
}

/// GC invoker that dispatches GC depending on StackSupport and StackState:
/// 1. If StackState specifies no stack scan needed the GC is invoked
///    synchronously.
/// 2. If StackState specifies conservative GC and StackSupport prohibits stack
///    scanning: Delay GC until it can be invoked without accessing the stack.
///    To do so, a precise GC without stack scan is scheduled using the platform
///    if non-nestable tasks are supported, and otherwise no operation is carried
///    out. This means that the heuristics allows to arbitrary go over the limit
///    in case non-nestable tasks are not supported and only conservative GCs are
///    requested.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvoker_vtable {
    pub CollectGarbage: unsafe fn(*mut GCInvoker, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut GCInvoker, GCConfig),
    pub RetryAllocate: unsafe fn(*mut GCInvoker, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GCInvoker) -> usize,
    pub overridden_stack_state: unsafe fn(*const GCInvoker) -> __Cr_optional_15d95<i32>,
    pub set_override_stack_state: unsafe fn(*mut GCInvoker, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut GCInvoker),
    pub UpdateAllocationTimeout: unsafe fn(*mut GCInvoker) -> __Cr_optional_15d95<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvoker {
    pub base: GarbageCollector,
    pub impl_: unique_ptr_GCInvokerImpl,
}

impl rt::Destroy for GCInvoker {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCInvoker) { GCInvoker::dtor(this) }
}

pub static GCInvoker_VTABLE: rt::Const<(rt::VTable<GCInvoker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvoker_vtable {
        CollectGarbage: GCInvoker::CollectGarbage,
        StartIncrementalGarbageCollection: GCInvoker::StartIncrementalGarbageCollection,
        RetryAllocate: GCInvoker::RetryAllocate,
        epoch: GCInvoker::epoch,
        overridden_stack_state: GCInvoker::overridden_stack_state,
        set_override_stack_state: GCInvoker::set_override_stack_state,
        clear_overridden_stack_state: GCInvoker::clear_overridden_stack_state,
        UpdateAllocationTimeout: GCInvoker::UpdateAllocationTimeout,
    },
},));
