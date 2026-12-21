// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-invoker.cc, src/heap/cppgc-internal/gc-invoker.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType, StackSupport};
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_389_VALUE, source_location};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::copies::lib::memory::make_unique_gc_invoker_impl;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};
use rt::{Place as _, Ptr, Text as _};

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
    pub impl_: unique_ptr<GCInvokerImpl, default_delete<GCInvokerImpl>>,
}

rt::derives!(GCInvoker, base: GarbageCollector);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerVtable {
    pub collect_garbage: unsafe fn(*mut GCInvoker, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut GCInvoker, GCConfig),
    pub retry_allocate: unsafe fn(*mut GCInvoker, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GCInvoker) -> usize,
    pub overridden_stack_state: unsafe fn(*const GCInvoker) -> optional_2<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut GCInvoker, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut GCInvoker),
    pub update_allocation_timeout: unsafe fn(*mut GCInvoker) -> optional_2<i32>,
}

impl rt::Destroy for GCInvoker {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCInvoker) { GCInvoker::destroy(&*this) }
}

pub static GC_INVOKER_VTABLE: rt::Const<(rt::VTable<GCInvokerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerVtable {
        collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
        start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
        retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
        epoch: |p0| unsafe { (*p0).epoch() },
        overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
        set_override_stack_state: |p0, p1| unsafe { (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1)) },
        clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
        update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImpl {
    pub base: GarbageCollector,
    pub collector: Ptr<GarbageCollector>,
    pub platform: Ptr<Platform>,
    pub stack_support: StackSupport,
    pub gc_task_handle: SingleThreadedHandle,
}

rt::derives!(GCInvokerImpl, base: GarbageCollector);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplGCTask {
    pub base: Task,
    pub collector: Ptr<GarbageCollector>,
    pub config: GCConfig,
    pub handle: SingleThreadedHandle,
    pub saved_epoch: usize,
}

rt::derives!(GCInvokerImplGCTask, base: Task);

impl GCInvokerImplGCTask {
    #[inline]
    pub unsafe fn post(
        collector: Ptr<GarbageCollector>,
        runner: Ptr<TaskRunner>,
        config: GCConfig,
    ) -> SingleThreadedHandle {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique::<_, unique_ptr<Self, default_delete<Self>>>(Self::new(collector, config)));
        let mut handle = task.get_handle();
        let _handle = rt::guard(handle.p());
        runner.post_non_nestable_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_389_VALUE.p() }),
        );
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn new(collector: Ptr<GarbageCollector>, config: GCConfig) -> Self {
        let mut this = Self {
            base: Task::new(),
            collector,
            config,
            handle: SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 }),
            saved_epoch: collector.epoch(),
        };
        this.vptr = Ptr::new(rt::table!(GC_INVOKER_IMPL_GC_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        if self.handle.is_canceled() || self.collector.epoch() != self.saved_epoch {
            return;
        }
        self.collector.set_override_stack_state(EmbedderStackState::NoHeapPointers);
        self.collector.collect_garbage(self.config);
        self.collector.clear_overridden_stack_state();
        self.handle.cancel();
    }

    #[inline]
    pub unsafe fn get_handle(&self) -> SingleThreadedHandle { SingleThreadedHandle::new_copy(self.handle) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplGCTaskVtable {
    pub destroy: unsafe fn(*mut GCInvokerImplGCTask),
    pub delete: unsafe fn(*mut GCInvokerImplGCTask),
    pub run: unsafe fn(*mut GCInvokerImplGCTask),
}

impl GCInvokerImpl {
    #[inline]
    pub unsafe fn epoch(&self) -> usize { self.collector.epoch() }

    #[inline]
    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        self.collector.overridden_stack_state()
    }

    #[inline]
    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {
        self.collector.set_override_stack_state(state);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(&self) { self.collector.clear_overridden_stack_state(); }

    #[inline]
    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> { optional_2::from_nullopt_t(NULLOPT) }
}

impl GCInvokerImplGCTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GCInvokerImplGCTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.handle.destroy();
        Task::destroy(self);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static GC_INVOKER_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<GCInvokerImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCInvokerImplGCTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerImplVtable {
    pub collect_garbage: unsafe fn(*mut GCInvokerImpl, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut GCInvokerImpl, GCConfig),
    pub retry_allocate: unsafe fn(*mut GCInvokerImpl, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GCInvokerImpl) -> usize,
    pub overridden_stack_state: unsafe fn(*const GCInvokerImpl) -> optional_2<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut GCInvokerImpl, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut GCInvokerImpl),
    pub update_allocation_timeout: unsafe fn(*mut GCInvokerImpl) -> optional_2<i32>,
}

pub static GC_INVOKER_IMPL_VTABLE: rt::Const<(rt::VTable<GCInvokerImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerImplVtable {
        collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
        start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
        retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
        epoch: |p0| unsafe { (*p0).epoch() },
        overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
        set_override_stack_state: |p0, p1| unsafe { (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1)) },
        clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
        update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
    },
},));

impl GCInvokerImpl {
    pub unsafe fn construct(
        &self,
        collector: Ptr<GarbageCollector>,
        platform: Ptr<Platform>,
        stack_support: StackSupport,
    ) {
        *self.p().cast::<GarbageCollector>().m() = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(GC_INVOKER_IMPL_VTABLE));
        self.m().collector = collector;
        self.m().platform = platform;
        self.m().stack_support = stack_support;
        self.m().gc_task_handle = SingleThreadedHandle::new();
    }

    pub unsafe fn destroy(&self) {
        if self.gc_task_handle.to_bool() {
            self.gc_task_handle.cancel();
        }
        self.gc_task_handle.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn collect_garbage(&self, mut config: GCConfig) {
        rt::dcheck!(matches!(config.marking_type, HeapMarkingType::Atomic));
        if matches!(config.stack_state, EmbedderStackState::NoHeapPointers)
            || matches!(self.stack_support, StackSupport::SupportsConservativeStackScan)
        {
            self.collector.collect_garbage(config);
        } else if {
            rt::scoped!(shared_ptr<TaskRunner>, t = self.platform.get_foreground_task_runner());
            t.to_bool() && {
                rt::scoped!(shared_ptr<TaskRunner>, t_2 = self.platform.get_foreground_task_runner());
                t_2.dyn_non_nestable_tasks_enabled()
            }
        } {
            if !self.gc_task_handle.to_bool() {
                // Force a precise GC since it will run in a non-nestable task.
                config.stack_state = EmbedderStackState::NoHeapPointers;
                rt::dcheck!(!matches!(self.stack_support, StackSupport::SupportsConservativeStackScan));
                self.gc_task_handle.assign_move(Ptr::to(
                    &mut rt::scoped(GCInvokerImplGCTask::post(
                        self.collector,
                        rt::scoped(self.platform.get_foreground_task_runner()).0.get(),
                        config,
                    ))
                    .0,
                ));
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_incremental_garbage_collection(&self, config: GCConfig) {
        rt::dcheck!(!matches!(config.marking_type, HeapMarkingType::Atomic));
        if !matches!(self.stack_support, StackSupport::SupportsConservativeStackScan) && {
            rt::scoped!(shared_ptr<TaskRunner>, t = self.platform.get_foreground_task_runner());
            !t.to_bool() || {
                rt::scoped!(shared_ptr<TaskRunner>, t_2 = self.platform.get_foreground_task_runner());
                !t_2.dyn_non_nestable_tasks_enabled()
            }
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
        self.collector.start_incremental_garbage_collection(config);
    }

    pub unsafe fn retry_allocate(&self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        for _ in 0..2i32 {
            self.collect_garbage(GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
                free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                is_forced_gc: IsForcedGC::NotForced,
            });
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
        &self,
        collector: Ptr<GarbageCollector>,
        platform: Ptr<Platform>,
        stack_support: StackSupport,
    ) {
        *self.p().cast::<GarbageCollector>().m() = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(GC_INVOKER_VTABLE));
        self.m().impl_ = make_unique_gc_invoker_impl(collector, platform, stack_support);
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    pub unsafe fn collect_garbage(&self, config: GCConfig) { self.impl_.collect_garbage(config); }

    pub unsafe fn start_incremental_garbage_collection(&self, config: GCConfig) {
        self.impl_.start_incremental_garbage_collection(config);
    }

    pub unsafe fn retry_allocate(&self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        self.impl_.retry_allocate(allocate)
    }

    pub unsafe fn epoch(&self) -> usize { self.impl_.epoch() }

    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        self.impl_.overridden_stack_state()
    }

    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {
        self.impl_.set_override_stack_state(state);
    }

    pub unsafe fn clear_overridden_stack_state(&self) { self.impl_.clear_overridden_stack_state(); }

    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> { self.impl_.update_allocation_timeout() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/gc_invoker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
