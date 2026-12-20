// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-invoker.cc, src/heap/cppgc-internal/gc-invoker.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType, StackSupport};
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{Task, TaskRunner, TaskRunnerVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrGCInvokerImpl, UniquePtrGCTask, UniquePtrTask, make_unique, shared_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_692_VALUE, source_location};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::copies::lib::memory::make_unique_gc_invoker_impl;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollectorVtable};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};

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
pub struct GCInvoker {
    pub base: GarbageCollector,
    pub impl_: UniquePtrGCInvokerImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerVtable {
    pub collect_garbage: unsafe fn(*mut GCInvoker, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut GCInvoker, GCConfig),
    pub retry_allocate: unsafe fn(*mut GCInvoker, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GCInvoker) -> usize,
    pub overridden_stack_state: unsafe fn(*const GCInvoker) -> optional<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut GCInvoker, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut GCInvoker),
    pub update_allocation_timeout: unsafe fn(*mut GCInvoker) -> optional<i32>,
}

impl rt::Destroy for GCInvoker {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCInvoker) { GCInvoker::destroy(this) }
}

pub static GC_INVOKER_VTABLE: rt::Const<(rt::VTable<GCInvokerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerVtable {
        collect_garbage: GCInvoker::collect_garbage,
        start_incremental_garbage_collection: GCInvoker::start_incremental_garbage_collection,
        retry_allocate: GCInvoker::retry_allocate,
        epoch: GCInvoker::epoch,
        overridden_stack_state: GCInvoker::overridden_stack_state,
        set_override_stack_state: |p0, p1| unsafe {
            GCInvoker::set_override_stack_state(p0, EmbedderStackState::embedder_stack_state(p1))
        },
        clear_overridden_stack_state: GCInvoker::clear_overridden_stack_state,
        update_allocation_timeout: GCInvoker::update_allocation_timeout,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImpl {
    pub base: GarbageCollector,
    pub collector: *mut GarbageCollector,
    pub platform: *mut Platform,
    pub stack_support: StackSupport,
    pub gc_task_handle: SingleThreadedHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplGCTask {
    pub base: Task,
    pub collector: *mut GarbageCollector,
    pub config: GCConfig,
    pub handle: SingleThreadedHandle,
    pub saved_epoch: usize,
}

impl GCInvokerImplGCTask {
    #[inline]
    pub unsafe fn post(
        collector: *mut GarbageCollector,
        runner: *mut TaskRunner,
        config: GCConfig,
    ) -> SingleThreadedHandle {
        rt::scoped!(UniquePtrGCTask, task = make_unique::<Self>(Self::new(collector, config)));
        let mut handle = Self::get_handle(task.arrow());
        let _handle = rt::guard(&raw mut handle);
        TaskRunner::post_non_nestable_task(
            runner,
            UniquePtrTask::from_unique_ptr::<UniquePtrGCTask, Self>(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_692_VALUE.p() }),
        );
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn new(collector: *mut GarbageCollector, config: GCConfig) -> Self {
        let mut this = Self {
            base: Task::new(),
            collector,
            config,
            handle: SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 }),
            saved_epoch: ((**(collector as *const *const GarbageCollectorVtable)).epoch)(collector),
        };
        this.base.vptr = &raw const GC_INVOKER_IMPL_GC_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        if (*this).handle.is_canceled()
            || ((**((*this).collector as *const *const GarbageCollectorVtable)).epoch)((*this).collector)
                != (*this).saved_epoch
        {
            return;
        }
        ((**((*this).collector as *const *const GarbageCollectorVtable)).set_override_stack_state)(
            (*this).collector,
            EmbedderStackState::NoHeapPointers as i32,
        );
        ((**((*this).collector as *const *const GarbageCollectorVtable)).collect_garbage)(
            (*this).collector,
            (*this).config,
        );
        ((**((*this).collector as *const *const GarbageCollectorVtable)).clear_overridden_stack_state)(
            (*this).collector,
        );
        SingleThreadedHandle::cancel(&raw mut (*this).handle);
    }

    #[inline]
    pub unsafe fn get_handle(this: *mut Self) -> SingleThreadedHandle { SingleThreadedHandle::new_copy((*this).handle) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplGCTaskVtable {
    pub destroy: unsafe fn(*mut GCInvokerImplGCTask),
    pub delete: unsafe fn(*mut GCInvokerImplGCTask),
    pub run: unsafe fn(*mut GCInvokerImplGCTask),
}

impl GCInvokerImpl {
    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        ((**((*this).collector as *const *const GarbageCollectorVtable)).epoch)((*this).collector)
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        ((**((*this).collector as *const *const GarbageCollectorVtable)).overridden_stack_state)((*this).collector)
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        ((**((*this).collector as *const *const GarbageCollectorVtable)).set_override_stack_state)(
            (*this).collector,
            state as i32,
        );
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        ((**((*this).collector as *const *const GarbageCollectorVtable)).clear_overridden_stack_state)(
            (*this).collector,
        );
    }

    #[inline]
    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

impl GCInvokerImplGCTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SingleThreadedHandle::destroy(&raw mut (*this).handle);
        Task::destroy(this as *mut Task);
    }
}

pub static GC_INVOKER_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<GCInvokerImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCInvokerImplGCTaskVtable {
            destroy: GCInvokerImplGCTask::destroy,
            delete: |p0| unsafe {
                GCInvokerImplGCTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: GCInvokerImplGCTask::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplVtable {
    pub collect_garbage: unsafe fn(*mut GCInvokerImpl, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut GCInvokerImpl, GCConfig),
    pub retry_allocate: unsafe fn(*mut GCInvokerImpl, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GCInvokerImpl) -> usize,
    pub overridden_stack_state: unsafe fn(*const GCInvokerImpl) -> optional<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut GCInvokerImpl, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut GCInvokerImpl),
    pub update_allocation_timeout: unsafe fn(*mut GCInvokerImpl) -> optional<i32>,
}

pub static GC_INVOKER_IMPL_VTABLE: rt::Const<(rt::VTable<GCInvokerImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerImplVtable {
        collect_garbage: GCInvokerImpl::collect_garbage,
        start_incremental_garbage_collection: GCInvokerImpl::start_incremental_garbage_collection,
        retry_allocate: GCInvokerImpl::retry_allocate,
        epoch: GCInvokerImpl::epoch,
        overridden_stack_state: GCInvokerImpl::overridden_stack_state,
        set_override_stack_state: |p0, p1| unsafe {
            GCInvokerImpl::set_override_stack_state(p0, EmbedderStackState::embedder_stack_state(p1))
        },
        clear_overridden_stack_state: GCInvokerImpl::clear_overridden_stack_state,
        update_allocation_timeout: GCInvokerImpl::update_allocation_timeout,
    },
},));

impl GCInvokerImpl {
    pub unsafe fn construct(
        this: *mut Self,
        collector: *mut GarbageCollector,
        platform: *mut Platform,
        stack_support: StackSupport,
    ) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const GC_INVOKER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector = collector;
        (*this).platform = platform;
        (*this).stack_support = stack_support;
        (*this).gc_task_handle = SingleThreadedHandle::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).gc_task_handle.to_bool() {
            SingleThreadedHandle::cancel(&raw mut (*this).gc_task_handle);
        }
        SingleThreadedHandle::destroy(&raw mut (*this).gc_task_handle);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for GCInvokerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCInvokerImpl::destroy(this) }
}

impl GCInvokerImpl {
    pub unsafe fn collect_garbage(this: *mut Self, mut config: GCConfig) {
        if matches!(config.stack_state, EmbedderStackState::NoHeapPointers)
            || matches!((*this).stack_support, StackSupport::SupportsConservativeStackScan)
        {
            ((**((*this).collector as *const *const GarbageCollectorVtable)).collect_garbage)(
                (*this).collector,
                config,
            );
        } else if {
            rt::temp!(t, shared_ptr<TaskRunner>);
            rt::temp!(t_2, shared_ptr<TaskRunner>);
            *t.p() = Platform::get_foreground_task_runner((*this).platform);
            (*t.live()).to_bool() && {
                *t_2.p() = Platform::get_foreground_task_runner((*this).platform);
                let object = (*t_2.live()).arrow() as *const TaskRunner;
                ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
            }
        } {
            if !(*this).gc_task_handle.to_bool() {
                // Force a precise GC since it will run in a non-nestable task.
                config.stack_state = EmbedderStackState::NoHeapPointers;
                SingleThreadedHandle::assign_move(
                    &raw mut (*this).gc_task_handle,
                    &mut rt::scoped(GCInvokerImplGCTask::post(
                        (*this).collector,
                        rt::scoped(Platform::get_foreground_task_runner((*this).platform)).0.get(),
                        config,
                    ))
                    .0,
                );
            }
        }
    }

    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, config: GCConfig) {
        if {
            rt::temp!(t, shared_ptr<TaskRunner>);
            rt::temp!(t_2, shared_ptr<TaskRunner>);
            !matches!((*this).stack_support, StackSupport::SupportsConservativeStackScan)
                && (!(*{
                    *t.p() = Platform::get_foreground_task_runner((*this).platform);
                    t.live()
                })
                .to_bool()
                    || !{
                        *t_2.p() = Platform::get_foreground_task_runner((*this).platform);
                        let object = (*t_2.live()).arrow() as *const TaskRunner;
                        ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
                    })
        } {
            // In this configuration the GC finalization can only be triggered through
            // force_garbage_collection_slow. If incremental GC is started, there is no
            // way to know how long it will remain enabled (and the write barrier with
            // it). For that reason, we do not support running incremental GCs in this
            // configuration.
            return;
        }
        // No need to postpone starting incremental GC since the stack is not scanned
        // until GC finalization.
        ((**((*this).collector as *const *const GarbageCollectorVtable)).start_incremental_garbage_collection)(
            (*this).collector,
            config,
        );
    }

    pub unsafe fn retry_allocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        for _ in 0..2i32 {
            Self::collect_garbage(
                this,
                GCConfig {
                    collection_type: CollectionType::Major,
                    stack_state: EmbedderStackState::MayContainHeapPointers,
                    marking_type: HeapMarkingType::Atomic,
                    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
                    free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                    is_forced_gc: IsForcedGC::NotForced,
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
    pub unsafe fn construct(
        this: *mut Self,
        collector: *mut GarbageCollector,
        platform: *mut Platform,
        stack_support: StackSupport,
    ) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const GC_INVOKER_VTABLE.0.0.slots as *const rt::Table;
        (*this).impl_ = make_unique_gc_invoker_impl(collector, platform, stack_support);
    }

    pub unsafe fn destroy(this: *mut Self) { UniquePtrGCInvokerImpl::destroy_2::<()>(&raw mut (*this).impl_); }

    pub unsafe fn collect_garbage(this: *mut Self, config: GCConfig) {
        GCInvokerImpl::collect_garbage((*this).impl_.arrow(), config);
    }

    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, config: GCConfig) {
        GCInvokerImpl::start_incremental_garbage_collection((*this).impl_.arrow(), config);
    }

    pub unsafe fn retry_allocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        GCInvokerImpl::retry_allocate((*this).impl_.arrow(), allocate)
    }

    pub unsafe fn epoch(this: *const Self) -> usize { GCInvokerImpl::epoch((*this).impl_.arrow()) }

    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        GCInvokerImpl::overridden_stack_state((*this).impl_.arrow())
    }

    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        GCInvokerImpl::set_override_stack_state((*this).impl_.arrow(), state);
    }

    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        GCInvokerImpl::clear_overridden_stack_state((*this).impl_.arrow());
    }

    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        GCInvokerImpl::update_allocation_timeout((*this).impl_.arrow())
    }
}
