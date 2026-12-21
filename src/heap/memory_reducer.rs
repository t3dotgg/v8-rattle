// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-reducer.cc, src/heap/memory-reducer.h

use std::ptr;
use crate::include::v8_callbacks::GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_232_VALUE, SOURCE_LOCATION_IMPL_326_VALUE, source_location};
use crate::lib::utility::pair;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::check_le;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollectionReason, GarbageCollector};
use crate::src::copies::lib::memory::{
    make_unique_limit_based_memory_reducer, make_unique_memory_reducer,
    make_unique_timer_task_limit_based_memory_reducer, make_unique_timer_task_memory_reducer,
};
use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{GCFlag, Heap, IncrementalMarkingLimit};
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerBase {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<Heap>,
    pub task_runner: shared_ptr<TaskRunner>,
}

impl MemoryReducerBase {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MemoryReducerBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_BASE_VTABLE));
        self.task_runner.destroy();
    }

    #[inline(always)]
    pub unsafe fn notify_mark_compact(&self, committed_memory_before: usize) {
        ((*self.p().cast::<Ptr<MemoryReducerBaseVtable>>()).notify_mark_compact)(
            self.p().raw(),
            committed_memory_before,
        )
    }

    #[inline(always)]
    pub unsafe fn notify_possible_garbage(&self) {
        ((*self.p().cast::<Ptr<MemoryReducerBaseVtable>>()).notify_possible_garbage)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn should_grow_heap_slowly(&self) -> bool {
        ((*self.p().cast::<Ptr<MemoryReducerBaseVtable>>()).should_grow_heap_slowly)(self.p().raw())
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerBaseVtable {
    pub destroy: unsafe fn(*mut MemoryReducerBase),
    pub delete: unsafe fn(*mut MemoryReducerBase),
    pub notify_mark_compact: unsafe fn(*mut MemoryReducerBase, usize),
    pub notify_possible_garbage: unsafe fn(*mut MemoryReducerBase),
    pub should_grow_heap_slowly: unsafe fn(*mut MemoryReducerBase) -> bool,
}

pub static MEMORY_REDUCER_BASE_VTABLE: rt::Const<(rt::VTable<MemoryReducerBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryReducerBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            notify_mark_compact: |p0, p1| rt::pure_virtual(),
            notify_possible_garbage: |p0| rt::pure_virtual(),
            should_grow_heap_slowly: |p0| rt::pure_virtual(),
        },
    },));

/// The goal of the MemoryReducer class is to detect transition of the
/// mutator from high allocation phase to low allocation phase and to collect
/// potential garbage created in the high allocation phase.
///
/// The class implements an automaton with the following states and transitions.
///
/// States:
/// - DONE <last_gc_time_ms>
/// - WAIT <started_gcs> <next_gc_start_ms> <last_gc_time_ms>
/// - RUN <started_gcs> <last_gc_time_ms>
/// The <started_gcs> is an integer in range from 0..kMaxNumberOfGCs that stores
/// the number of GCs initiated by the MemoryReducer since it left the
/// DONE state.
/// The <next_gc_start_ms> is a double that stores the earliest time
/// the next GC can be initiated by the MemoryReducer.
/// The <last_gc_start_ms> is a double that stores the time of the last full GC.
/// The DONE state means that the MemoryReducer is not active.
/// The WAIT state means that the MemoryReducer is waiting for mutator
/// allocation rate to drop. The check for the allocation rate happens in the
/// timer task callback. If the allocation rate does not drop in
/// watchdog_delay_ms since the last GC then transition to the RUN state is
/// forced.
/// The RUN state means that the MemoryReducer started incremental
/// marking and is waiting for it to finish. Incremental marking steps are
/// performed as usual in the idle notification and in the mutator.
///
/// Transitions:
/// DONE t -> WAIT 0 (now_ms + long_delay_ms) t' happens:
///     - on context disposal.
///     - at the end of mark-compact GC initiated by the mutator.
/// This signals that there is potential garbage to be collected.
///
/// WAIT n x t -> WAIT n (now_ms + long_delay_ms) t' happens:
///     - on mark-compact GC initiated by the mutator,
///     - in the timer callback if the mutator allocation rate is high or
///       incremental GC is in progress or (now_ms - t < watchdog_delay_ms)
///
/// WAIT n x t -> WAIT (n+1) t happens:
///     - on background idle notification, which signals that we can start
///       incremental marking even if the allocation rate is high.
/// The MemoryReducer starts incremental marking on this transition but
/// still has a pending timer task.
///
/// WAIT n x t -> DONE t happens:
///     - in the timer callback if n >= kMaxNumberOfGCs.
///
/// WAIT n x t -> RUN (n+1) t happens:
///     - in the timer callback if the mutator allocation rate is low
///       and now_ms >= x and there is no incremental GC in progress.
///     - in the timer callback if (now_ms - t > watchdog_delay_ms) and
///       and now_ms >= x and there is no incremental GC in progress.
/// The MemoryReducer starts incremental marking on this transition.
///
/// RUN n t -> DONE now_ms happens:
///     - at end of the incremental GC initiated by the MemoryReducer if
///       (n > 1 and there is no more garbage to be collected) or
///       n == kMaxNumberOfGCs.
/// RUN n t -> WAIT n (now_ms + short_delay_ms) now_ms happens:
///     - at end of the incremental GC initiated by the MemoryReducer if
///       (n == 1 or there is more garbage to be collected) and
///       n < kMaxNumberOfGCs.
///
/// now_ms is the current time,
/// t' is t if the current event is not a GC event and is now_ms otherwise,
/// long_delay_ms, short_delay_ms, and watchdog_delay_ms are constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer {
    pub base: MemoryReducerBase,
    pub state: MemoryReducerState,
    pub js_calls_counter: u32,
    pub js_calls_sample_time_ms: f64,
    pub start_delay_ms: i32,
}

rt::derives!(MemoryReducer, base: MemoryReducerBase);

impl MemoryReducer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MemoryReducerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MemoryReducerBase::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryReducerId {
    Uninit,
    Done,
    Wait,
    Run,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerState {
    pub id: MemoryReducerId,
    pub started_gcs: i32,
    pub next_gc_start_ms: f64,
    pub last_gc_time_ms: f64,
    pub committed_memory_at_last_run: usize,
}

impl MemoryReducerState {
    #[inline]
    pub unsafe fn create_uninitialized() -> Self { Self::new(MemoryReducerId::Uninit, 0, 0.0, 0.0, 0) }

    #[inline]
    pub unsafe fn create_done(last_gc_time_ms: f64, committed_memory: usize) -> Self {
        Self::new(MemoryReducerId::Done, 0, 0.0, last_gc_time_ms, committed_memory)
    }

    #[inline]
    pub unsafe fn create_wait(started_gcs: i32, next_gc_time_ms: f64, last_gc_time_ms: f64) -> Self {
        Self::new(MemoryReducerId::Wait, started_gcs, next_gc_time_ms, last_gc_time_ms, 0)
    }

    #[inline]
    pub unsafe fn create_run(started_gcs: i32) -> Self { Self::new(MemoryReducerId::Run, started_gcs, 0.0, 0.0, 0) }

    #[inline]
    pub unsafe fn id(&self) -> MemoryReducerId { self.id }

    #[inline]
    // DCHECK(id() == Wait || id() == Run);
    pub unsafe fn started_gcs(&self) -> i32 { self.started_gcs }

    #[inline]
    // DCHECK_EQ(id(), Wait);
    pub unsafe fn next_gc_start_ms(&self) -> f64 { self.next_gc_start_ms }

    #[inline]
    // DCHECK(id() == Wait || id() == kDone || id() == Uninit);
    pub unsafe fn last_gc_time_ms(&self) -> f64 { self.last_gc_time_ms }

    #[inline]
    // DCHECK(id() == Uninit || id() == kDone);
    pub unsafe fn committed_memory_at_last_run(&self) -> usize { self.committed_memory_at_last_run }

    #[inline]
    pub unsafe fn new(
        action: MemoryReducerId,
        started_gcs: i32,
        next_gc_start_ms: f64,
        last_gc_time_ms: f64,
        committed_memory_at_last_run: usize,
    ) -> Self {
        Self { id: action, started_gcs, next_gc_start_ms, last_gc_time_ms, committed_memory_at_last_run }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryReducerEventType {
    Timer,
    MarkCompact,
    PossibleGarbage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerEvent {
    pub type_: MemoryReducerEventType,
    pub time_ms: f64,
    pub committed_memory: usize,
    pub next_gc_likely_to_collect_more: bool,
    pub should_start_incremental_gc: bool,
    pub can_start_incremental_gc: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerTimerTask {
    pub base: CancelableTask,
    pub memory_reducer: Ptr<MemoryReducer>,
}

rt::derives!(MemoryReducerTimerTask, base: CancelableTask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerTimerTaskVtable {
    pub destroy: unsafe fn(*mut MemoryReducerTimerTask),
    pub delete: unsafe fn(*mut MemoryReducerTimerTask),
    pub run: unsafe fn(*mut MemoryReducerTimerTask),
    pub run_internal: unsafe fn(*mut MemoryReducerTimerTask),
}

impl MemoryReducer {
    #[inline]
    pub unsafe fn should_grow_heap_slowly(&self) -> bool { matches!(self.state.id(), MemoryReducerId::Done) }
}

impl MemoryReducerTimerTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MemoryReducerTimerTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
pub static MEMORY_REDUCER_TIMER_TASK_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerTimerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryReducerTimerTaskVtable {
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
        offset_to_top: -(offset_of!(MemoryReducerTimerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MemoryReducerTimerTask, base.base_task))
                    .cast::<MemoryReducerTimerTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MemoryReducerTimerTask, base.base_task))
                    .cast::<MemoryReducerTimerTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MemoryReducerTimerTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerVtable {
    pub destroy: unsafe fn(*mut MemoryReducer),
    pub delete: unsafe fn(*mut MemoryReducer),
    pub notify_mark_compact: unsafe fn(*mut MemoryReducer, usize),
    pub notify_possible_garbage: unsafe fn(*mut MemoryReducer),
    pub should_grow_heap_slowly: unsafe fn(*mut MemoryReducer) -> bool,
}

pub static MEMORY_REDUCER_VTABLE: rt::Const<(rt::VTable<MemoryReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemoryReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        notify_mark_compact: |p0, p1| unsafe { (*p0).notify_mark_compact(p1) },
        notify_possible_garbage: |p0| unsafe { (*p0).notify_possible_garbage() },
        should_grow_heap_slowly: |p0| unsafe { (*p0).should_grow_heap_slowly() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducer {
    pub base: MemoryReducerBase,
    pub desired_run_time: optional_3<TimeTicks>,
}

rt::derives!(LimitBasedMemoryReducer, base: MemoryReducerBase);

impl LimitBasedMemoryReducer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LimitBasedMemoryReducerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MemoryReducerBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTimerTask {
    pub base: CancelableTask,
    pub memory_reducer: Ptr<LimitBasedMemoryReducer>,
}

rt::derives!(LimitBasedMemoryReducerTimerTask, base: CancelableTask);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTimerTaskVtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTimerTask),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTimerTask),
    pub run: unsafe fn(*mut LimitBasedMemoryReducerTimerTask),
    pub run_internal: unsafe fn(*mut LimitBasedMemoryReducerTimerTask),
}

impl LimitBasedMemoryReducer {
    #[inline]
    pub unsafe fn is_scheduled(&self) -> bool { self.desired_run_time.base.has_value() }
}

impl LimitBasedMemoryReducerTimerTask {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<LimitBasedMemoryReducerTimerTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
pub static LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTimerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LimitBasedMemoryReducerTimerTaskVtable {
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
        offset_to_top: -(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
                    .cast::<LimitBasedMemoryReducerTimerTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
                    .cast::<LimitBasedMemoryReducerTimerTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerVtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducer),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducer),
    pub notify_mark_compact: unsafe fn(*mut LimitBasedMemoryReducer, usize),
    pub notify_possible_garbage: unsafe fn(*mut LimitBasedMemoryReducer),
    pub should_grow_heap_slowly: unsafe fn(*mut LimitBasedMemoryReducer) -> bool,
}

pub static LIMIT_BASED_MEMORY_REDUCER_VTABLE: rt::Const<(rt::VTable<LimitBasedMemoryReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LimitBasedMemoryReducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            notify_mark_compact: |p0, p1| unsafe { (*p0).notify_mark_compact(p1) },
            notify_possible_garbage: |p0| unsafe { (*p0).notify_possible_garbage() },
            should_grow_heap_slowly: |p0| unsafe { (*p0).should_grow_heap_slowly() },
        },
    },));

pub unsafe fn get_commited_size(heap: Ptr<Heap>) -> usize {
    heap.committed_old_generation_memory()
        .wrapping_add(heap.embedder_size_of_objects())
        .wrapping_add(heap.external_memory())
}

impl MemoryReducerBase {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_BASE_VTABLE));
        self.m().heap = heap;
        self.m().task_runner = heap.get_foreground_task_runner(TaskPriority::UserVisible);
        // DCHECK(v8_flags.incremental_marking);
        // DCHECK(v8_flags.memory_reducer);
    }

    pub unsafe fn create(heap: Ptr<Heap>) -> unique_ptr<Self, default_delete<Self>> {
        if V8_FLAGS.memory_reducer_limit_based.to_value() {
            unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_limit_based_memory_reducer(heap)).0,
            ))
        } else {
            unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_memory_reducer(heap)).0,
            ))
        }
    }
}

pub static SHORT_DELAY_MS: rt::Const<i32> = rt::Const::new(500);

pub static WATCHDOG_DELAY_MS: rt::Const<i32> = rt::Const::new(100000);

pub static COMMITTED_MEMORY_FACTOR: rt::Const<f64> = rt::Const::new(1.1);

pub static COMMITTED_MEMORY_DELTA: rt::Const<usize> = rt::Const::new((10 * MB) as usize);

impl MemoryReducer {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        MemoryReducerBase::construct(self, heap);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_VTABLE));
        self.m().state = MemoryReducerState::create_uninitialized();
        self.m().js_calls_counter = 0;
        self.m().js_calls_sample_time_ms = 0.0;
        self.m().start_delay_ms = false as i32;
    }
}

impl MemoryReducerTimerTask {
    pub unsafe fn construct(&self, memory_reducer: Ptr<MemoryReducer>) {
        CancelableTask::construct(self, memory_reducer.heap().isolate());
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_TIMER_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(MEMORY_REDUCER_TIMER_TASK_VTABLE, 1));
        self.m().memory_reducer = memory_reducer;
    }

    /// v8::internal::CancelableTask overrides.
    pub unsafe fn run_internal(&self) {
        let heap = self.memory_reducer.heap();
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(heap.isolate()));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(heap.isolate()));
        let time_ms = heap.monotonically_increasing_time_in_ms();
        heap.allocator().new_space_allocator().free_linear_allocation_area();
        heap.tracer().sample_allocation(
            TimeTicks::now(),
            heap.new_space_allocation_counter(),
            heap.old_generation_allocation_counter(),
            heap.embedder_allocation_counter(),
            heap.external_allocation_counter(),
        );
        let low_allocation_rate = heap.has_low_allocation_rate();
        let optimize_for_memory = heap.should_optimize_for_memory_usage();
        if V8_FLAGS.trace_memory_reducer.to_value() {
            heap.isolate().print_with_timestamp(
                c"Memory reducer: %s, %s\n".p(),
                rt::va!(
                    if low_allocation_rate { c"low alloc".p() } else { c"high alloc".p() },
                    (if optimize_for_memory {
                        Ptr::new(rt::literal(b"background\0"))
                    } else {
                        Ptr::new(rt::literal(b"foreground\0"))
                    })
                    .cast::<i8>()
                ),
            );
        }
        // The memory reducer will start incremental marking if
        // 1) mutator is likely idle: js call rate is low and allocation rate is low.
        // 2) mutator is in background: optimize for memory flag is set.
        let event = MemoryReducerEvent {
            type_: MemoryReducerEventType::Timer,
            time_ms,
            committed_memory: get_commited_size(heap),
            next_gc_likely_to_collect_more: false,
            should_start_incremental_gc: low_allocation_rate || optimize_for_memory,
            can_start_incremental_gc: heap.incremental_marking().is_stopped()
                && heap.incremental_marking().can_and_should_be_started(),
        };
        self.memory_reducer.notify_timer(event.p());
    }
}

impl MemoryReducer {
    pub unsafe fn notify_timer(&self, event: Ptr<MemoryReducerEvent>) {
        if !matches!(self.state.id(), MemoryReducerId::Wait) {
            return;
        }
        rt::dcheck!(matches!(event.type_, MemoryReducerEventType::Timer));
        self.m().state = Self::step(self.state.p(), event);
        if matches!(self.state.id(), MemoryReducerId::Run) {
            rt::dcheck!(MemoryReducerBase::heap(self).incremental_marking().is_stopped());
            // DCHECK(v8_flags.incremental_marking);
            if V8_FLAGS.trace_memory_reducer.to_value() {
                self.heap()
                    .isolate()
                    .print_with_timestamp(c"Memory reducer: started GC #%d\n".p(), rt::va!(self.state.started_gcs()));
            }
            self.heap().start_incremental_marking(
                GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                GarbageCollectionReason::MemoryReducer,
                GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY,
                GarbageCollector::MARK_COMPACTOR,
                c"missing reason".p(),
            );
        } else if matches!(self.state.id(), MemoryReducerId::Wait) {
            // Re-schedule the timer.
            self.schedule_timer(self.state.next_gc_start_ms() - event.time_ms);
            if V8_FLAGS.trace_memory_reducer.to_value() {
                self.heap().isolate().print_with_timestamp(
                    c"Memory reducer: waiting for %.f ms\n".p(),
                    rt::va!(self.state.next_gc_start_ms() - event.time_ms),
                );
            }
        }
    }

    /// Callbacks.
    pub unsafe fn notify_mark_compact(&self, committed_memory_before: usize) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let committed_memory = get_commited_size(self.heap());
        // Trigger one more GC if
        // - this GC decreased committed memory,
        // - there is high fragmentation,
        let event = MemoryReducerEvent {
            type_: MemoryReducerEventType::MarkCompact,
            time_ms: self.heap().monotonically_increasing_time_in_ms(),
            committed_memory,
            next_gc_likely_to_collect_more: committed_memory_before > committed_memory.wrapping_add(MB as usize)
                || self.heap().has_high_fragmentation(),
            should_start_incremental_gc: false,
            can_start_incremental_gc: false,
        };
        let old_state = self.state;
        self.m().state = Self::step(self.state.p(), event.p());
        if !matches!(old_state.id(), MemoryReducerId::Wait) && matches!(self.state.id(), MemoryReducerId::Wait) {
            // If we are transitioning to the WAIT state, start the timer.
            self.schedule_timer(self.state.next_gc_start_ms() - event.time_ms);
        }
        if matches!(old_state.id(), MemoryReducerId::Run) && V8_FLAGS.trace_memory_reducer.to_value() {
            self.heap().isolate().print_with_timestamp(
                c"Memory reducer: finished GC #%d (%s)\n".p(),
                rt::va!(
                    old_state.started_gcs(),
                    if matches!(self.state.id(), MemoryReducerId::Wait) { c"will do more".p() } else { c"done".p() }
                ),
            );
        }
    }

    pub unsafe fn notify_possible_garbage(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let event = MemoryReducerEvent {
            type_: MemoryReducerEventType::PossibleGarbage,
            time_ms: self.heap().monotonically_increasing_time_in_ms(),
            committed_memory: 0,
            next_gc_likely_to_collect_more: false,
            should_start_incremental_gc: false,
            can_start_incremental_gc: false,
        };
        let old_action = self.state.id();
        self.m().state = Self::step(self.state.p(), event.p());
        if !matches!(old_action, MemoryReducerId::Wait) && matches!(self.state.id(), MemoryReducerId::Wait) {
            // If we are transitioning to the WAIT state, start the timer.
            self.schedule_timer(self.state.next_gc_start_ms() - event.time_ms);
        }
    }

    pub unsafe fn watchdog_gc(state: Ptr<MemoryReducerState>, event: Ptr<MemoryReducerEvent>) -> bool {
        state.last_gc_time_ms() != 0.0 && event.time_ms > state.last_gc_time_ms() + *WATCHDOG_DELAY_MS.p() as f64
    }

    /// The step function that computes the next state from the current state and
    /// the incoming event.
    /// For specification of this function see the comment for MemoryReducer
    /// class.
    pub unsafe fn step(state: Ptr<MemoryReducerState>, event: Ptr<MemoryReducerEvent>) -> MemoryReducerState {
        // DCHECK(v8_flags.memory_reducer);
        // DCHECK(v8_flags.incremental_marking);
        match state.id() {
            MemoryReducerId::Uninit | MemoryReducerId::Done => {
                if matches!(event.type_, MemoryReducerEventType::Timer) {
                    *state
                } else if matches!(event.type_, MemoryReducerEventType::MarkCompact) {
                    if event.committed_memory
                        < rt::f64_to_usize(state.committed_memory_at_last_run() as f64 * *COMMITTED_MEMORY_FACTOR.p())
                            .max(state.committed_memory_at_last_run().wrapping_add(*COMMITTED_MEMORY_DELTA.p()))
                    {
                        *state
                    } else {
                        MemoryReducerState::create_wait(
                            0,
                            event.time_ms + V8_FLAGS.memory_reducer_delay_ms.to_value() as f64,
                            event.time_ms,
                        )
                    }
                } else {
                    MemoryReducerState::create_wait(
                        0,
                        event.time_ms + V8_FLAGS.gc_memory_reducer_start_delay_ms.to_value() as f64,
                        state.last_gc_time_ms(),
                    )
                }
            }
            MemoryReducerId::Wait => {
                check_le!(state.started_gcs(), Self::max_number_of_gcs(), c"state.started_gcs() <= MaxNumberOfGCs()");
                match event.type_ {
                    MemoryReducerEventType::PossibleGarbage => *state,
                    MemoryReducerEventType::Timer => {
                        if state.started_gcs() >= Self::max_number_of_gcs() {
                            MemoryReducerState::create_done(state.last_gc_time_ms(), event.committed_memory)
                        } else if event.can_start_incremental_gc
                            && (event.should_start_incremental_gc || Self::watchdog_gc(state, event))
                        {
                            if state.next_gc_start_ms() <= event.time_ms {
                                MemoryReducerState::create_run(state.started_gcs().wrapping_add(1))
                            } else {
                                *state
                            }
                        } else {
                            MemoryReducerState::create_wait(
                                state.started_gcs(),
                                event.time_ms + V8_FLAGS.memory_reducer_delay_ms.to_value() as f64,
                                state.last_gc_time_ms(),
                            )
                        }
                    }
                    MemoryReducerEventType::MarkCompact => MemoryReducerState::create_wait(
                        state.started_gcs(),
                        event.time_ms + V8_FLAGS.memory_reducer_delay_ms.to_value() as f64,
                        event.time_ms,
                    ),
                }
            }
            MemoryReducerId::Run => {
                check_le!(state.started_gcs(), Self::max_number_of_gcs(), c"state.started_gcs() <= MaxNumberOfGCs()");
                if matches!(event.type_, MemoryReducerEventType::MarkCompact) {
                    if state.started_gcs() < Self::max_number_of_gcs()
                        && (event.next_gc_likely_to_collect_more || state.started_gcs() == 1)
                    {
                        MemoryReducerState::create_wait(
                            state.started_gcs(),
                            event.time_ms + *SHORT_DELAY_MS.p() as f64,
                            event.time_ms,
                        )
                    } else {
                        MemoryReducerState::create_done(event.time_ms, event.committed_memory)
                    }
                } else {
                    *state
                }
            }
        }
    }

    /// Posts a timer task that will call notify_timer after the given delay.
    pub unsafe fn schedule_timer(&self, delay_ms: f64) {
        rt::dcheck!(0.0 < delay_ms);
        if self.heap().is_tearing_down() {
            return;
        }
        // Leave some room for precision error in task scheduler.
        let slack_ms: f64 = 1e02;
        self.task_runner.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_timer_task_2(Ptr::to(
                &mut rt::scoped(make_unique_timer_task_memory_reducer(self.p())).0,
            )),
            (delay_ms + slack_ms) / 1000.0,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_232_VALUE.p() }),
        );
    }

    // DCHECK_GT(v8_flags.memory_reducer_gc_count, 0u);
    pub unsafe fn max_number_of_gcs() -> i32 { V8_FLAGS.memory_reducer_gc_count.to_value() as i32 }
}

impl LimitBasedMemoryReducer {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        MemoryReducerBase::construct(self, heap);
        self.m().vptr = Ptr::new(rt::table!(LIMIT_BASED_MEMORY_REDUCER_VTABLE));
        self.m().desired_run_time = optional_3::<TimeTicks>::new();
    }

    pub unsafe fn notify_mark_compact(&self, committed_memory_before: usize) {
        self.schedule_timer(TimeDelta::from_milliseconds(V8_FLAGS.memory_reducer_delay_ms.to_value() as isize));
    }

    pub unsafe fn notify_possible_garbage(&self) {
        if !self.desired_run_time.base.has_value() {
            self.schedule_timer(TimeDelta::from_milliseconds(V8_FLAGS.memory_reducer_delay_ms.to_value() as isize));
        }
    }

    pub unsafe fn should_grow_heap_slowly(&self) -> bool { false }

    pub unsafe fn schedule_timer(&self, delay: TimeDelta) {
        // DCHECK_LE(base::TimeDelta(), delay);
        if self.heap.is_tearing_down() {
            return;
        }
        if !self.desired_run_time.base.has_value() {
            self.task_runner.post_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_timer_task(Ptr::to(
                    &mut rt::scoped(make_unique_timer_task_limit_based_memory_reducer(self.p())).0,
                )),
                delay.in_seconds_f(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_326_VALUE.p() }),
            );
        }
        self.desired_run_time.assign_value(TimeTicks::now().add(delay));
    }
}

impl LimitBasedMemoryReducerTimerTask {
    pub unsafe fn construct(&self, memory_reducer: Ptr<LimitBasedMemoryReducer>) {
        CancelableTask::construct(self, memory_reducer.heap().isolate());
        self.m().vptr = Ptr::new(rt::table!(LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE, 1));
        self.m().memory_reducer = memory_reducer;
    }

    pub unsafe fn run_internal(&self) {
        let desired_run_time = *self.memory_reducer.desired_run_time.deref_mut_2();
        self.memory_reducer.desired_run_time.base.reset();
        let now = TimeTicks::now();
        if lt_strong_ordering_2(now.cmp(desired_run_time.base), CmpUnspecifiedParam { _empty: 0 }) {
            // A GC since the task was posted may have pushed `desired_run_time`
            // forward without posting a new task. Reschedule for the remaining delay.
            self.memory_reducer.schedule_timer(desired_run_time.sub(now));
            return;
        }
        let heap = self.memory_reducer.heap();
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(heap.isolate()));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(heap.isolate()));
        heap.allocator().new_space_allocator().free_linear_allocation_area();
        heap.tracer().sample_allocation(
            now,
            heap.new_space_allocation_counter(),
            heap.old_generation_allocation_counter(),
            heap.embedder_allocation_counter(),
            heap.external_allocation_counter(),
        );
        if !heap.incremental_marking().can_and_should_be_started() || heap.incremental_marking().is_minor_marking() {
            self.memory_reducer.notify_possible_garbage();
            return;
        }
        if heap.incremental_marking().is_marking() {
            // The task will be rescheduled when the GC is finalized through
            // notify_mark_compact().
            return;
        }
        let mut reason = c"initial limit".p();
        let should_start_marking: bool = if heap.limits().using_initial_limit() {
            !heap.incremental_marking().is_below_activation_thresholds()
        } else {
            heap.limits().update_allocation_limits(
                heap.current_heap_growing_mode(),
                Ptr::to(&mut heap.limits().at_most_current_limits()),
                c"MemoryReducer".p(),
            );
            let mut limit = IncrementalMarkingLimit::NoLimit;
            pair { first: limit, second: reason } = heap.incremental_marking_limit_reached();
            !matches!(limit, IncrementalMarkingLimit::NoLimit)
        };
        if should_start_marking {
            heap.start_incremental_marking(
                GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                GarbageCollectionReason::MemoryReducer,
                GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY,
                GarbageCollector::MARK_COMPACTOR,
                reason,
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
