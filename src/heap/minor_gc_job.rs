// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-gc-job.cc, src/heap/minor-gc-job.h

use std::ptr;
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_348_VALUE, source_location};
use crate::src::common::globals::{AllocationSpace, GarbageCollectionReason};
use crate::src::copies::lib::memory::make_unique_minor_gc_job_task;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::tasks::cancelable_task::Cancelable};

/// The job allows for running young generation garbage collection via platform
/// foreground tasks.
///
/// The job automatically adds an observer to schedule a task when
/// `--minor_gc_task_trigger` in percent of the regular limit is reached. The job
/// itself never checks the schedule.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJob {
    pub heap: Ptr<Heap>,
    pub current_task_id: usize,
    pub minor_gc_task_observer: unique_ptr<AllocationObserver, default_delete<AllocationObserver>>,
}

impl MinorGCJob {
    #[inline]
    pub unsafe fn destroy(&self) { self.minor_gc_task_observer.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn is_scheduled(&self) -> bool { self.current_task_id != CancelableTaskManager::INVALID_TASK_ID }
}

pub unsafe fn young_generation_task_trigger_size(heap: Ptr<Heap>) -> usize {
    let young_capacity: usize = if FlagValues::STICKY_MARK_BITS.to_value() {
        // TODO(333906585): Adjust parameters.
        heap.sticky_space().capacity().wrapping_sub(heap.sticky_space().old_objects_size())
    } else {
        heap.new_space().total_capacity()
    };
    young_capacity.wrapping_mul(V8_FLAGS.minor_gc_task_trigger.to_value() as usize) / 100
}

pub unsafe fn young_generation_size(heap: Ptr<Heap>) -> usize {
    if FlagValues::STICKY_MARK_BITS.to_value() {
        heap.sticky_space().young_objects_size()
    } else {
        heap.new_space().size()
    }
}

/// Task observer that is registered on creation and automatically unregistered
/// on first step when a task is scheduled. The idea here is to not interrupt the
/// mutator with slow-path allocations for small allocation observer steps but
/// rather only interrupt a single time.
///
/// A task should be scheduled when young generation size reaches the task
/// trigger, but may also occur before the trigger is reached. For example,
/// this method is called from the allocation observer for new space. The
/// observer step size is detemine based on the current task trigger. However,
/// due to refining allocated bytes after sweeping (allocated bytes after
/// sweeping may be less than live bytes during marking), new space size may
/// decrease while the observer step size remains the same.
///
/// The job only checks the schedule on step and relies on the minor GC
/// cancelling the job in case it is run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleMinorGCTaskObserver {
    pub base: AllocationObserver,
    pub heap: Ptr<Heap>,
    pub job: Ptr<MinorGCJob>,
    pub was_added_to_space: bool,
}

rt::derives!(ScheduleMinorGCTaskObserver, base: AllocationObserver);

impl ScheduleMinorGCTaskObserver {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(&self, job: Ptr<MinorGCJob>, heap: Ptr<Heap>) {
        *self.p().cast::<AllocationObserver>().m() =
            AllocationObserver::new(AllocationObserver::NOT_USING_FIXED_STEP_SIZE);
        self.m().vptr = Ptr::new(rt::table!(SCHEDULE_MINOR_GC_TASK_OBSERVER_VTABLE));
        self.m().heap = heap;
        self.m().job = job;
        self.m().was_added_to_space = false;
        // Register GC callback for all atomic pause types.
        self.heap.main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::gc_epilogue_callback_plain),
            self.p().cast(),
            GCCallbacksInSafepoint::LOCAL,
        );
        self.add_to_new_space();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.remove_from_new_space();
        self.heap
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::gc_epilogue_callback_plain), self.p().cast());
        AllocationObserver::destroy(self);
    }

    #[inline]
    pub unsafe fn get_next_step_size(&self) -> isize {
        let new_space_threshold = young_generation_task_trigger_size(self.heap);
        let new_space_size = young_generation_size(self.heap);
        if new_space_size < new_space_threshold {
            return new_space_threshold.wrapping_sub(new_space_size) as isize;
        }
        // Force a step on next allocation.
        1
    }

    #[inline]
    pub unsafe fn step(&self, p1: i32, p2: usize, p3: usize) {
        self.job.try_schedule_task();
        // Remove this observer. It will be re-added after a GC.
        self.heap.allocator().new_space_allocator().remove_allocation_observer(self.p().cast());
        rt::dcheck!(self.was_added_to_space);
        self.m().was_added_to_space = false;
    }

    #[inline]
    pub unsafe fn gc_epilogue_callback(data: Ptr<rt::c_void>) {
        let observer = data.cast::<Self>();
        observer.remove_from_new_space();
        observer.add_to_new_space();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn gc_epilogue_callback_plain(p0: *mut rt::c_void) { Self::gc_epilogue_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn add_to_new_space(&self) {
        rt::dcheck!(!self.was_added_to_space);
        // DCHECK_IMPLIES(v8_flags.minor_ms, !heap->allocator()->new_space_allocator()->is_lab_valid());
        self.heap.allocator().new_space_allocator().add_allocation_observer(self.p().cast());
        self.m().was_added_to_space = true;
    }

    #[inline]
    pub unsafe fn remove_from_new_space(&self) {
        if !self.was_added_to_space {
            return;
        }
        self.heap.allocator().new_space_allocator().remove_allocation_observer(self.p().cast());
        self.m().was_added_to_space = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleMinorGCTaskObserverVtable {
    pub destroy: unsafe fn(*mut ScheduleMinorGCTaskObserver),
    pub delete: unsafe fn(*mut ScheduleMinorGCTaskObserver),
    pub step: unsafe fn(*mut ScheduleMinorGCTaskObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut ScheduleMinorGCTaskObserver) -> isize,
}

pub static SCHEDULE_MINOR_GC_TASK_OBSERVER_VTABLE: rt::Const<(rt::VTable<ScheduleMinorGCTaskObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleMinorGCTaskObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { (*p0).get_next_step_size() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJobTask {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
    pub job: Ptr<MinorGCJob>,
}

rt::derives!(MinorGCJobTask, base: CancelableTask);

impl MinorGCJobTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MinorGCJobTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, job: Ptr<MinorGCJob>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(MINOR_GC_JOB_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(MINOR_GC_JOB_TASK_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().job = job;
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJobTaskVtable {
    pub destroy: unsafe fn(*mut MinorGCJobTask),
    pub delete: unsafe fn(*mut MinorGCJobTask),
    pub run: unsafe fn(*mut MinorGCJobTask),
    pub run_internal: unsafe fn(*mut MinorGCJobTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static MINOR_GC_JOB_TASK_VTABLE: rt::Const<(rt::VTable<MinorGCJobTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: MinorGCJobTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MinorGCJobTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MinorGCJobTask, base.base_task))
                        .cast::<MinorGCJobTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MinorGCJobTask, base.base_task))
                        .cast::<MinorGCJobTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)).cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

impl MinorGCJob {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().current_task_id = CancelableTaskManager::INVALID_TASK_ID;
        let p = rt::operator_new(size_of::<ScheduleMinorGCTaskObserver>()).cast::<ScheduleMinorGCTaskObserver>();
        p.construct(self.p(), heap);
        self.m().minor_gc_task_observer =
            unique_ptr::<AllocationObserver, default_delete<AllocationObserver>>::with_ptr(p.cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Tries to schedule a new minor GC task.
    pub unsafe fn try_schedule_task(&self) {
        if !V8_FLAGS.minor_gc_task.to_value() || self.is_scheduled() || self.heap.is_tearing_down() {
            return;
        }
        let priority: TaskPriority = if V8_FLAGS.minor_gc_task_with_lower_priority.to_value() {
            TaskPriority::UserVisible
        } else {
            TaskPriority::UserBlocking
        };
        rt::scoped!(shared_ptr<TaskRunner>, taskrunner = self.heap.get_foreground_task_runner(priority));
        if taskrunner.dyn_non_nestable_tasks_enabled() {
            rt::scoped!(unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>, task = make_unique_minor_gc_job_task(self.heap.isolate(), self.p()));
            self.m().current_task_id = task.id();
            taskrunner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_minor_gc_job_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_348_VALUE.p() }),
            );
        }
    }

    /// Cancels any previously scheduled minor GC tasks that have not yet run.
    pub unsafe fn cancel_task_if_scheduled(&self) {
        if !self.is_scheduled() {
            return;
        }
        // The task may have ran and bailed out already if major incremental marking
        // was running, in which `try_abort` will return `TaskRemoved`.
        self.heap.isolate().cancelable_task_manager().try_abort(self.current_task_id);
        self.m().current_task_id = CancelableTaskManager::INVALID_TASK_ID;
    }
}

impl MinorGCJobTask {
    /// CancelableTask overrides.
    pub unsafe fn run_internal(&self) {
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(self.isolate()));
        rt::dcheck!(self.job.current_task_id == Cancelable::id(self));
        self.job.m().current_task_id = CancelableTaskManager::INVALID_TASK_ID;
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.isolate()));
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(self.isolate()));
        let heap = self.isolate().heap_mut();
        if heap.incremental_marking().is_major_marking() {
            // Don't trigger a minor GC while major incremental marking is active.
            return;
        }
        heap.collect_garbage_with_retry(
            heap.main_thread_local_heap(),
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::AllocationFailure,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/minor_gc_job.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
