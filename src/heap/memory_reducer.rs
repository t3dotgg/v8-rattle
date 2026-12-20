// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-reducer.cc, src/heap/memory-reducer.h

use crate::include::v8_callbacks::GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::{
    ConstructWithMemoryReducer, Delete, default_delete, make_unique_5, make_unique_ptr, shared_ptr, unique_ptr,
};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_475_VALUE, SOURCE_LOCATION_IMPL_657_VALUE, source_location};
use crate::lib::utility::pair;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::check_le_2;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollectionReason, GarbageCollector};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{GCFlag, Heap, IncrementalMarkingLimit};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerBase {
    pub vptr: *const rt::Table,
    pub heap: *mut Heap,
    pub task_runner: shared_ptr<TaskRunner>,
}

impl MemoryReducerBase {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MemoryReducerBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(MEMORY_REDUCER_BASE_VTABLE);
        shared_ptr::destroy(&raw mut (*this).task_runner);
    }

    #[inline(always)]
    pub unsafe fn notify_mark_compact(this: *mut Self, committed_memory_before: usize) {
        ((**(this as *const *const MemoryReducerBaseVtable)).notify_mark_compact)(this, committed_memory_before)
    }

    #[inline(always)]
    pub unsafe fn notify_possible_garbage(this: *mut Self) {
        ((**(this as *const *const MemoryReducerBaseVtable)).notify_possible_garbage)(this)
    }

    #[inline(always)]
    pub unsafe fn should_grow_heap_slowly(this: *mut Self) -> bool {
        ((**(this as *const *const MemoryReducerBaseVtable)).should_grow_heap_slowly)(this)
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap }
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
            destroy: MemoryReducerBase::destroy,
            delete: |p0| unsafe {
                MemoryReducerBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            notify_mark_compact: |p0, p1| rt::pure_virtual(),
            notify_possible_garbage: |p0| rt::pure_virtual(),
            should_grow_heap_slowly: |p0| rt::pure_virtual(),
        },
    },));

rt::forward!(MemoryReducerBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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

impl MemoryReducer {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MemoryReducerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemoryReducerBase::destroy(this as *mut MemoryReducerBase); }
}

rt::forward!(MemoryReducer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub unsafe fn id(this: *const Self) -> MemoryReducerId { (*this).id }

    #[inline]
    // DCHECK(id() == Wait || id() == Run);
    pub unsafe fn started_gcs(this: *const Self) -> i32 { (*this).started_gcs }

    #[inline]
    // DCHECK_EQ(id(), Wait);
    pub unsafe fn next_gc_start_ms(this: *const Self) -> f64 { (*this).next_gc_start_ms }

    #[inline]
    // DCHECK(id() == Wait || id() == kDone || id() == Uninit);
    pub unsafe fn last_gc_time_ms(this: *const Self) -> f64 { (*this).last_gc_time_ms }

    #[inline]
    // DCHECK(id() == Uninit || id() == kDone);
    pub unsafe fn committed_memory_at_last_run(this: *const Self) -> usize { (*this).committed_memory_at_last_run }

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
    pub memory_reducer: *mut MemoryReducer,
}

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
    pub unsafe fn should_grow_heap_slowly(this: *mut Self) -> bool {
        matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Done)
    }
}

impl MemoryReducerTimerTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MemoryReducerTimerTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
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
            destroy: MemoryReducerTimerTask::destroy,
            delete: |p0| unsafe {
                MemoryReducerTimerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: MemoryReducerTimerTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MemoryReducerTimerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                MemoryReducerTimerTask::destroy((p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task))
                    as *mut MemoryReducerTimerTask)
            },
            delete: |p0| unsafe {
                MemoryReducerTimerTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task))
                        as *mut MemoryReducerTimerTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
        destroy: MemoryReducer::destroy,
        delete: |p0| unsafe {
            MemoryReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        notify_mark_compact: MemoryReducer::notify_mark_compact,
        notify_possible_garbage: MemoryReducer::notify_possible_garbage,
        should_grow_heap_slowly: MemoryReducer::should_grow_heap_slowly,
    },
},));

rt::forward!(MemoryReducerTimerTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducer {
    pub base: MemoryReducerBase,
    pub desired_run_time: optional<TimeTicks>,
}

impl LimitBasedMemoryReducer {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LimitBasedMemoryReducerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemoryReducerBase::destroy(this as *mut MemoryReducerBase); }
}

rt::forward!(LimitBasedMemoryReducer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTimerTask {
    pub base: CancelableTask,
    pub memory_reducer: *mut LimitBasedMemoryReducer,
}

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
    pub unsafe fn is_scheduled(this: *const Self) -> bool {
        (*this).desired_run_time.base.base.base.base.base.has_value()
    }
}

impl LimitBasedMemoryReducerTimerTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const LimitBasedMemoryReducerTimerTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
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
            destroy: LimitBasedMemoryReducerTimerTask::destroy,
            delete: |p0| unsafe {
                LimitBasedMemoryReducerTimerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: LimitBasedMemoryReducerTimerTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                LimitBasedMemoryReducerTimerTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
                        as *mut LimitBasedMemoryReducerTimerTask,
                )
            },
            delete: |p0| unsafe {
                LimitBasedMemoryReducerTimerTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
                        as *mut LimitBasedMemoryReducerTimerTask,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
                    as *mut rt::c_void);
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
            destroy: LimitBasedMemoryReducer::destroy,
            delete: |p0| unsafe {
                LimitBasedMemoryReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            notify_mark_compact: LimitBasedMemoryReducer::notify_mark_compact,
            notify_possible_garbage: LimitBasedMemoryReducer::notify_possible_garbage,
            should_grow_heap_slowly: LimitBasedMemoryReducer::should_grow_heap_slowly,
        },
    },));

rt::forward!(LimitBasedMemoryReducerTimerTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn get_commited_size(heap: *mut Heap) -> usize {
    Heap::committed_old_generation_memory(heap)
        .wrapping_add(Heap::embedder_size_of_objects(heap))
        .wrapping_add(Heap::external_memory(heap))
}

impl MemoryReducerBase {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).vptr = rt::table!(MEMORY_REDUCER_BASE_VTABLE);
        (*this).heap = heap;
        (*this).task_runner = Heap::get_foreground_task_runner(heap, TaskPriority::UserVisible);
        // DCHECK(v8_flags.incremental_marking);
        // DCHECK(v8_flags.memory_reducer);
    }

    pub unsafe fn create(heap: *mut Heap) -> unique_ptr<Self, default_delete<Self>> {
        if V8_FLAGS.memory_reducer_limit_based.to_value() {
            unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(
                &mut rt::scoped(make_unique_5::<LimitBasedMemoryReducer, _>(heap)).0,
            )
        } else {
            unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(
                &mut rt::scoped(make_unique_5::<MemoryReducer, _>(heap)).0,
            )
        }
    }
}

pub static SHORT_DELAY_MS: rt::Const<i32> = rt::Const::new(500);

pub static WATCHDOG_DELAY_MS: rt::Const<i32> = rt::Const::new(100000);

pub static COMMITTED_MEMORY_FACTOR: rt::Const<f64> = rt::Const::new(1.1);

pub static COMMITTED_MEMORY_DELTA: rt::Const<usize> = rt::Const::new((10 * MB) as usize);

impl MemoryReducer {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        MemoryReducerBase::construct(this as *mut MemoryReducerBase, heap);
        (*this).base.vptr = rt::table!(MEMORY_REDUCER_VTABLE);
        (*this).state = MemoryReducerState::create_uninitialized();
        (*this).js_calls_counter = 0;
        (*this).js_calls_sample_time_ms = 0.0;
        (*this).start_delay_ms = false as i32;
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(MemoryReducer as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl MemoryReducerTimerTask {
    pub unsafe fn construct(this: *mut Self, memory_reducer: *mut MemoryReducer) {
        CancelableTask::construct(
            this as *mut CancelableTask,
            Heap::isolate(MemoryReducerBase::heap(memory_reducer as *mut MemoryReducerBase)),
        );
        (*this).base.base_cancelable.vptr = rt::table!(MEMORY_REDUCER_TIMER_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(MEMORY_REDUCER_TIMER_TASK_VTABLE, 1);
        (*this).memory_reducer = memory_reducer;
    }
}

rt::forward!(MemoryReducerTimerTask as ConstructWithMemoryReducer<MemoryReducer>: construct(this: *mut Self, memory_reducer: *mut MemoryReducer) = Self::construct);

impl MemoryReducerTimerTask {
    /// v8::internal::CancelableTask overrides.
    pub unsafe fn run_internal(this: *mut Self) {
        let heap = MemoryReducerBase::heap((*this).memory_reducer as *mut MemoryReducerBase);
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(heap)));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(Heap::isolate(heap)));
        let time_ms = Heap::monotonically_increasing_time_in_ms(heap);
        MainAllocator::free_linear_allocation_area(HeapAllocator::new_space_allocator(Heap::allocator(heap)));
        GCTracer::sample_allocation(
            Heap::tracer(heap),
            TimeTicks::now(),
            Heap::new_space_allocation_counter(heap),
            Heap::old_generation_allocation_counter(heap),
            Heap::embedder_allocation_counter(heap),
            Heap::external_allocation_counter(heap),
        );
        let low_allocation_rate = Heap::has_low_allocation_rate(heap);
        let optimize_for_memory = Heap::should_optimize_for_memory_usage(heap);
        if V8_FLAGS.trace_memory_reducer.to_value() {
            Isolate::print_with_timestamp(
                Heap::isolate(heap),
                c"Memory reducer: %s, %s\n".as_ptr(),
                rt::va!(
                    if low_allocation_rate { c"low alloc".as_ptr() } else { c"high alloc".as_ptr() },
                    if optimize_for_memory { rt::literal(b"background\0") } else { rt::literal(b"foreground\0") }
                        as *const i8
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
            can_start_incremental_gc: IncrementalMarking::is_stopped(Heap::incremental_marking(heap))
                && IncrementalMarking::can_and_should_be_started(Heap::incremental_marking(heap)),
        };
        MemoryReducer::notify_timer((*this).memory_reducer, &raw const event);
    }
}

impl MemoryReducer {
    pub unsafe fn notify_timer(this: *mut Self, event: *const MemoryReducerEvent) {
        if !matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Wait) {
            return;
        }
        rt::dcheck!(matches!((*event).type_, MemoryReducerEventType::Timer));
        (*this).state = Self::step(&raw const (*this).state, event);
        if matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Run) {
            rt::dcheck!(IncrementalMarking::is_stopped(Heap::incremental_marking(MemoryReducerBase::heap(
                this as *mut MemoryReducerBase
            ))));
            // DCHECK(v8_flags.incremental_marking);
            if V8_FLAGS.trace_memory_reducer.to_value() {
                Isolate::print_with_timestamp(
                    Heap::isolate(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
                    c"Memory reducer: started GC #%d\n".as_ptr(),
                    rt::va!(MemoryReducerState::started_gcs(&raw const (*this).state)),
                );
            }
            Heap::start_incremental_marking(
                MemoryReducerBase::heap(this as *mut MemoryReducerBase),
                GCFlags::from_flag_gc_flag(GCFlag::ReduceMemoryFootprint),
                GarbageCollectionReason::MemoryReducer,
                GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY,
                GarbageCollector::MARK_COMPACTOR,
                c"missing reason".as_ptr(),
            );
        } else if matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Wait) {
            // Re-schedule the timer.
            Self::schedule_timer(
                this,
                MemoryReducerState::next_gc_start_ms(&raw const (*this).state) - (*event).time_ms,
            );
            if V8_FLAGS.trace_memory_reducer.to_value() {
                Isolate::print_with_timestamp(
                    Heap::isolate(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
                    c"Memory reducer: waiting for %.f ms\n".as_ptr(),
                    rt::va!(MemoryReducerState::next_gc_start_ms(&raw const (*this).state) - (*event).time_ms),
                );
            }
        }
    }

    /// Callbacks.
    pub unsafe fn notify_mark_compact(this: *mut Self, committed_memory_before: usize) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let committed_memory = get_commited_size(MemoryReducerBase::heap(this as *mut MemoryReducerBase));
        // Trigger one more GC if
        // - this GC decreased committed memory,
        // - there is high fragmentation,
        let event = MemoryReducerEvent {
            type_: MemoryReducerEventType::MarkCompact,
            time_ms: Heap::monotonically_increasing_time_in_ms(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
            committed_memory,
            next_gc_likely_to_collect_more: committed_memory_before > committed_memory.wrapping_add(MB as usize)
                || Heap::has_high_fragmentation(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
            should_start_incremental_gc: false,
            can_start_incremental_gc: false,
        };
        let old_state = (*this).state;
        (*this).state = Self::step(&raw const (*this).state, &raw const event);
        if !matches!(MemoryReducerState::id(&raw const old_state), MemoryReducerId::Wait)
            && matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Wait)
        {
            // If we are transitioning to the WAIT state, start the timer.
            Self::schedule_timer(this, MemoryReducerState::next_gc_start_ms(&raw const (*this).state) - event.time_ms);
        }
        if matches!(MemoryReducerState::id(&raw const old_state), MemoryReducerId::Run)
            && V8_FLAGS.trace_memory_reducer.to_value()
        {
            Isolate::print_with_timestamp(
                Heap::isolate(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
                c"Memory reducer: finished GC #%d (%s)\n".as_ptr(),
                rt::va!(
                    MemoryReducerState::started_gcs(&raw const old_state),
                    if matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Wait) {
                        c"will do more".as_ptr()
                    } else {
                        c"done".as_ptr()
                    }
                ),
            );
        }
    }

    pub unsafe fn notify_possible_garbage(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let event = MemoryReducerEvent {
            type_: MemoryReducerEventType::PossibleGarbage,
            time_ms: Heap::monotonically_increasing_time_in_ms(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
            committed_memory: 0,
            next_gc_likely_to_collect_more: false,
            should_start_incremental_gc: false,
            can_start_incremental_gc: false,
        };
        let old_action = MemoryReducerState::id(&raw const (*this).state);
        (*this).state = Self::step(&raw const (*this).state, &raw const event);
        if !matches!(old_action, MemoryReducerId::Wait)
            && matches!(MemoryReducerState::id(&raw const (*this).state), MemoryReducerId::Wait)
        {
            // If we are transitioning to the WAIT state, start the timer.
            Self::schedule_timer(this, MemoryReducerState::next_gc_start_ms(&raw const (*this).state) - event.time_ms);
        }
    }

    pub unsafe fn watchdog_gc(state: *const MemoryReducerState, event: *const MemoryReducerEvent) -> bool {
        MemoryReducerState::last_gc_time_ms(state) != 0.0
            && (*event).time_ms > MemoryReducerState::last_gc_time_ms(state) + *WATCHDOG_DELAY_MS.p() as f64
    }

    /// The step function that computes the next state from the current state and
    /// the incoming event.
    /// For specification of this function see the comment for MemoryReducer
    /// class.
    pub unsafe fn step(state: *const MemoryReducerState, event: *const MemoryReducerEvent) -> MemoryReducerState {
        // DCHECK(v8_flags.memory_reducer);
        // DCHECK(v8_flags.incremental_marking);
        match MemoryReducerState::id(state) {
            MemoryReducerId::Uninit | MemoryReducerId::Done => {
                if matches!((*event).type_, MemoryReducerEventType::Timer) {
                    *state
                } else if matches!((*event).type_, MemoryReducerEventType::MarkCompact) {
                    if (*event).committed_memory
                        < rt::f64_to_usize(
                            MemoryReducerState::committed_memory_at_last_run(state) as f64
                                * *COMMITTED_MEMORY_FACTOR.p(),
                        )
                        .max(
                            MemoryReducerState::committed_memory_at_last_run(state)
                                .wrapping_add(*COMMITTED_MEMORY_DELTA.p()),
                        )
                    {
                        *state
                    } else {
                        MemoryReducerState::create_wait(
                            0,
                            (*event).time_ms + V8_FLAGS.memory_reducer_delay_ms.to_value() as f64,
                            (*event).time_ms,
                        )
                    }
                } else {
                    MemoryReducerState::create_wait(
                        0,
                        (*event).time_ms + V8_FLAGS.gc_memory_reducer_start_delay_ms.to_value() as f64,
                        MemoryReducerState::last_gc_time_ms(state),
                    )
                }
            }
            MemoryReducerId::Wait => {
                check_le_2!(
                    MemoryReducerState::started_gcs(state),
                    Self::max_number_of_gcs(),
                    c"state.started_gcs() <= MaxNumberOfGCs()"
                );
                match (*event).type_ {
                    MemoryReducerEventType::PossibleGarbage => *state,
                    MemoryReducerEventType::Timer => {
                        if MemoryReducerState::started_gcs(state) >= Self::max_number_of_gcs() {
                            MemoryReducerState::create_done(
                                MemoryReducerState::last_gc_time_ms(state),
                                (*event).committed_memory,
                            )
                        } else if (*event).can_start_incremental_gc
                            && ((*event).should_start_incremental_gc || Self::watchdog_gc(state, event))
                        {
                            if MemoryReducerState::next_gc_start_ms(state) <= (*event).time_ms {
                                MemoryReducerState::create_run(MemoryReducerState::started_gcs(state).wrapping_add(1))
                            } else {
                                *state
                            }
                        } else {
                            MemoryReducerState::create_wait(
                                MemoryReducerState::started_gcs(state),
                                (*event).time_ms + V8_FLAGS.memory_reducer_delay_ms.to_value() as f64,
                                MemoryReducerState::last_gc_time_ms(state),
                            )
                        }
                    }
                    MemoryReducerEventType::MarkCompact => MemoryReducerState::create_wait(
                        MemoryReducerState::started_gcs(state),
                        (*event).time_ms + V8_FLAGS.memory_reducer_delay_ms.to_value() as f64,
                        (*event).time_ms,
                    ),
                }
            }
            MemoryReducerId::Run => {
                check_le_2!(
                    MemoryReducerState::started_gcs(state),
                    Self::max_number_of_gcs(),
                    c"state.started_gcs() <= MaxNumberOfGCs()"
                );
                if matches!((*event).type_, MemoryReducerEventType::MarkCompact) {
                    if MemoryReducerState::started_gcs(state) < Self::max_number_of_gcs()
                        && ((*event).next_gc_likely_to_collect_more || MemoryReducerState::started_gcs(state) == 1)
                    {
                        MemoryReducerState::create_wait(
                            MemoryReducerState::started_gcs(state),
                            (*event).time_ms + *SHORT_DELAY_MS.p() as f64,
                            (*event).time_ms,
                        )
                    } else {
                        MemoryReducerState::create_done((*event).time_ms, (*event).committed_memory)
                    }
                } else {
                    *state
                }
            }
        }
    }

    /// Posts a timer task that will call notify_timer after the given delay.
    pub unsafe fn schedule_timer(this: *mut Self, delay_ms: f64) {
        rt::dcheck!(0.0 < delay_ms);
        if Heap::is_tearing_down(MemoryReducerBase::heap(this as *mut MemoryReducerBase)) {
            return;
        }
        // Leave some room for precision error in task scheduler.
        let slack_ms: f64 = 1e02;
        TaskRunner::post_delayed_task(
            (*this).base.task_runner.arrow(),
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_timer_task_2(
                &mut rt::scoped(make_unique_ptr::<MemoryReducerTimerTask, _>(this)).0,
            ),
            (delay_ms + slack_ms) / 1000.0,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_475_VALUE.p() }),
        );
    }

    // DCHECK_GT(v8_flags.memory_reducer_gc_count, 0u);
    pub unsafe fn max_number_of_gcs() -> i32 { V8_FLAGS.memory_reducer_gc_count.to_value() as i32 }
}

impl LimitBasedMemoryReducer {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        MemoryReducerBase::construct(this as *mut MemoryReducerBase, heap);
        (*this).base.vptr = rt::table!(LIMIT_BASED_MEMORY_REDUCER_VTABLE);
        (*this).desired_run_time = optional::new();
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(LimitBasedMemoryReducer as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl LimitBasedMemoryReducer {
    pub unsafe fn notify_mark_compact(this: *mut Self, committed_memory_before: usize) {
        Self::schedule_timer(this, TimeDelta::from_milliseconds(V8_FLAGS.memory_reducer_delay_ms.to_value() as isize));
    }

    pub unsafe fn notify_possible_garbage(this: *mut Self) {
        if !(*this).desired_run_time.base.base.base.base.base.has_value() {
            Self::schedule_timer(
                this,
                TimeDelta::from_milliseconds(V8_FLAGS.memory_reducer_delay_ms.to_value() as isize),
            );
        }
    }

    pub unsafe fn should_grow_heap_slowly(this: *mut Self) -> bool { false }

    pub unsafe fn schedule_timer(this: *mut Self, delay: TimeDelta) {
        // DCHECK_LE(base::TimeDelta(), delay);
        if Heap::is_tearing_down((*this).base.heap) {
            return;
        }
        if !(*this).desired_run_time.base.base.base.base.base.has_value() {
            TaskRunner::post_delayed_task(
                (*this).base.task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_timer_task(
                    &mut rt::scoped(make_unique_ptr::<LimitBasedMemoryReducerTimerTask, _>(this)).0,
                ),
                TimeDelta::in_seconds_f(&raw const delay),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_657_VALUE.p() }),
            );
        }
        optional::assign_value(&raw mut (*this).desired_run_time, TimeTicks::now().base.add(delay));
    }
}

impl LimitBasedMemoryReducerTimerTask {
    pub unsafe fn construct(this: *mut Self, memory_reducer: *mut LimitBasedMemoryReducer) {
        CancelableTask::construct(
            this as *mut CancelableTask,
            Heap::isolate(MemoryReducerBase::heap(memory_reducer as *mut MemoryReducerBase)),
        );
        (*this).base.base_cancelable.vptr = rt::table!(LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE, 1);
        (*this).memory_reducer = memory_reducer;
    }
}

rt::forward!(LimitBasedMemoryReducerTimerTask as ConstructWithMemoryReducer<LimitBasedMemoryReducer>: construct(this: *mut Self, memory_reducer: *mut LimitBasedMemoryReducer) = Self::construct);

impl LimitBasedMemoryReducerTimerTask {
    pub unsafe fn run_internal(this: *mut Self) {
        let desired_run_time = *optional::deref_mut(&raw mut (*(*this).memory_reducer).desired_run_time);
        OptionalDestructBaseTrue::reset(
            &raw mut (*(*this).memory_reducer).desired_run_time.base.base.base.base.base.base,
        );
        let now = TimeTicks::now();
        if lt_strong_ordering_2(now.base.cmp(desired_run_time.base), CmpUnspecifiedParam { _empty: 0 }) {
            // A GC since the task was posted may have pushed `desired_run_time`
            // forward without posting a new task. Reschedule for the remaining delay.
            LimitBasedMemoryReducer::schedule_timer((*this).memory_reducer, desired_run_time.base.sub(now));
            return;
        }
        let heap = MemoryReducerBase::heap((*this).memory_reducer as *mut MemoryReducerBase);
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(heap)));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(Heap::isolate(heap)));
        MainAllocator::free_linear_allocation_area(HeapAllocator::new_space_allocator(Heap::allocator(heap)));
        GCTracer::sample_allocation(
            Heap::tracer(heap),
            now,
            Heap::new_space_allocation_counter(heap),
            Heap::old_generation_allocation_counter(heap),
            Heap::embedder_allocation_counter(heap),
            Heap::external_allocation_counter(heap),
        );
        if !IncrementalMarking::can_and_should_be_started(Heap::incremental_marking(heap))
            || IncrementalMarking::is_minor_marking(Heap::incremental_marking(heap))
        {
            LimitBasedMemoryReducer::notify_possible_garbage((*this).memory_reducer);
            return;
        }
        if IncrementalMarking::is_marking(Heap::incremental_marking(heap)) {
            // The task will be rescheduled when the GC is finalized through
            // notify_mark_compact().
            return;
        }
        let mut reason: *const i8 = c"initial limit".as_ptr();
        let should_start_marking: bool = if HeapLimits::using_initial_limit(Heap::limits(heap)) {
            !IncrementalMarking::is_below_activation_thresholds(Heap::incremental_marking(heap))
        } else {
            HeapLimits::update_allocation_limits(
                Heap::limits(heap),
                Heap::current_heap_growing_mode(heap),
                &HeapLimits::at_most_current_limits(Heap::limits(heap)),
                c"MemoryReducer".as_ptr(),
            );
            let mut limit = IncrementalMarkingLimit::NoLimit;
            pair { first: limit, second: reason } = Heap::incremental_marking_limit_reached(heap);
            !matches!(limit, IncrementalMarkingLimit::NoLimit)
        };
        if should_start_marking {
            Heap::start_incremental_marking(
                heap,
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
