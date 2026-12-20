// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-reducer.cc, src/heap/memory-reducer.h

use crate::include::v8_callbacks::kGCCallbackFlagCollectAllExternalMemory;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{TaskRunner, Task_vtable, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_MemoryReducerBase};
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_39b01, __Cr_source_location___impl_value_4c1cf, source_location,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{garbage_collection_reason, garbage_collector};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_LimitBasedMemoryReducer_0, make_unique_MemoryReducer_0, make_unique_TimerTask_0,
    make_unique_TimerTask_0_LimitBasedMemoryReducer_ptr,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::v8_flags;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{Heap, gc_flag, heap_incremental_marking_limit};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

pub unsafe fn GetCommitedSize(heap: *mut Heap) -> usize {
    Heap::CommittedOldGenerationMemory(heap)
        .wrapping_add(Heap::EmbedderSizeOfObjects(heap))
        .wrapping_add(Heap::external_memory(heap))
}

impl MemoryReducerBase {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).vptr = &raw const MemoryReducerBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).task_runner_ = Heap::GetForegroundTaskRunner(heap, task_priority::kUserVisible);
    }

    pub unsafe fn Create(heap: *mut Heap) -> unique_ptr_MemoryReducerBase {
        if (*v8_flags.p()).memory_reducer_limit_based.to_bool() {
            unique_ptr_MemoryReducerBase::__Cr_new_T_192_5224d::<LimitBasedMemoryReducer>(
                &mut rt::scoped(make_unique_LimitBasedMemoryReducer_0(heap)).0,
            )
        } else {
            unique_ptr_MemoryReducerBase::__Cr_new_T_192_5224d::<MemoryReducer>(
                &mut rt::scoped(make_unique_MemoryReducer_0(heap)).0,
            )
        }
    }
}

pub static MemoryReducer_kShortDelayMs: rt::Const<i32> = rt::Const::new(500);

pub static MemoryReducer_kWatchdogDelayMs: rt::Const<i32> = rt::Const::new(100000);

pub static MemoryReducer_kCommittedMemoryFactor: rt::Const<f64> = rt::Const::new(1.1);

pub static MemoryReducer_kCommittedMemoryDelta: rt::Const<usize> = rt::Const::new((10 * MB) as usize);

impl MemoryReducer {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        MemoryReducerBase::ctor(this as *mut MemoryReducerBase, heap);
        (*this).base.vptr = &raw const MemoryReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = MemoryReducer_State::CreateUninitialized();
        (*this).js_calls_counter_ = 0;
        (*this).js_calls_sample_time_ms_ = 0.0;
        (*this).start_delay_ms_ = false as i32;
    }
}

impl MemoryReducer_TimerTask {
    pub unsafe fn ctor(this: *mut Self, memory_reducer: *mut MemoryReducer) {
        CancelableTask::ctor(
            this as *mut CancelableTask,
            Heap::isolate(MemoryReducerBase::heap(memory_reducer as *mut MemoryReducerBase)),
        );
        (*this).base.base_Cancelable.vptr = &raw const MemoryReducer_TimerTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const MemoryReducer_TimerTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).memory_reducer_ = memory_reducer;
    }

    /// v8::internal::CancelableTask overrides.
    pub unsafe fn RunInternal(this: *mut Self) {
        let heap = MemoryReducerBase::heap((*this).memory_reducer_ as *mut MemoryReducerBase);
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(heap)));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(Heap::isolate(heap)));
        let time_ms = Heap::MonotonicallyIncreasingTimeInMs(heap);
        MainAllocator::FreeLinearAllocationArea(HeapAllocator::new_space_allocator(Heap::allocator(heap)));
        GCTracer::SampleAllocation(
            Heap::tracer(heap),
            TimeTicks::Now(),
            Heap::NewSpaceAllocationCounter(heap),
            Heap::OldGenerationAllocationCounter(heap),
            Heap::EmbedderAllocationCounter(heap),
            Heap::ExternalAllocationCounter(heap),
        );
        let low_allocation_rate = Heap::HasLowAllocationRate(heap);
        let optimize_for_memory = Heap::ShouldOptimizeForMemoryUsage(heap);
        if (*v8_flags.p()).trace_memory_reducer.to_bool() {
            Isolate::PrintWithTimestamp(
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
        let event = MemoryReducer_Event {
            type_: MemoryReducer::kTimer,
            time_ms,
            committed_memory: GetCommitedSize(heap),
            next_gc_likely_to_collect_more: false,
            should_start_incremental_gc: low_allocation_rate || optimize_for_memory,
            can_start_incremental_gc: IncrementalMarking::IsStopped(Heap::incremental_marking(heap))
                && IncrementalMarking::CanAndShouldBeStarted(Heap::incremental_marking(heap)),
        };
        MemoryReducer::NotifyTimer((*this).memory_reducer_, &raw const event);
    }
}

impl MemoryReducer {
    pub unsafe fn NotifyTimer(this: *mut Self, event: *const MemoryReducer_Event) {
        if MemoryReducer_State::id(&raw const (*this).state_) != Self::kWait {
            return;
        }
        (*this).state_ = Self::Step(&raw const (*this).state_, event);
        if MemoryReducer_State::id(&raw const (*this).state_) == Self::kRun {
            if (*v8_flags.p()).trace_memory_reducer.to_bool() {
                Isolate::PrintWithTimestamp(
                    Heap::isolate(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
                    c"Memory reducer: started GC #%d\n".as_ptr(),
                    rt::va!(MemoryReducer_State::started_gcs(&raw const (*this).state_)),
                );
            }
            Heap::StartIncrementalMarking(
                MemoryReducerBase::heap(this as *mut MemoryReducerBase),
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint),
                garbage_collection_reason::kMemoryReducer,
                kGCCallbackFlagCollectAllExternalMemory,
                garbage_collector::MARK_COMPACTOR,
                c"missing reason".as_ptr(),
            );
        } else if MemoryReducer_State::id(&raw const (*this).state_) == Self::kWait {
            // Re-schedule the timer.
            Self::ScheduleTimer(
                this,
                MemoryReducer_State::next_gc_start_ms(&raw const (*this).state_) - (*event).time_ms,
            );
            if (*v8_flags.p()).trace_memory_reducer.to_bool() {
                Isolate::PrintWithTimestamp(
                    Heap::isolate(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
                    c"Memory reducer: waiting for %.f ms\n".as_ptr(),
                    rt::va!(MemoryReducer_State::next_gc_start_ms(&raw const (*this).state_) - (*event).time_ms),
                );
            }
        }
    }

    /// Callbacks.
    pub unsafe fn NotifyMarkCompact(this: *mut Self, committed_memory_before: usize) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let committed_memory = GetCommitedSize(MemoryReducerBase::heap(this as *mut MemoryReducerBase));
        // Trigger one more GC if
        // - this GC decreased committed memory,
        // - there is high fragmentation,
        let event = MemoryReducer_Event {
            type_: Self::kMarkCompact,
            time_ms: Heap::MonotonicallyIncreasingTimeInMs(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
            committed_memory,
            next_gc_likely_to_collect_more: committed_memory_before > committed_memory.wrapping_add(MB as usize)
                || Heap::HasHighFragmentation(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
            should_start_incremental_gc: false,
            can_start_incremental_gc: false,
        };
        let old_state = (*this).state_;
        (*this).state_ = Self::Step(&raw const (*this).state_, &raw const event);
        if MemoryReducer_State::id(&raw const old_state) != Self::kWait
            && MemoryReducer_State::id(&raw const (*this).state_) == Self::kWait
        {
            // If we are transitioning to the WAIT state, start the timer.
            Self::ScheduleTimer(this, MemoryReducer_State::next_gc_start_ms(&raw const (*this).state_) - event.time_ms);
        }
        if MemoryReducer_State::id(&raw const old_state) == Self::kRun && (*v8_flags.p()).trace_memory_reducer.to_bool()
        {
            Isolate::PrintWithTimestamp(
                Heap::isolate(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
                c"Memory reducer: finished GC #%d (%s)\n".as_ptr(),
                rt::va!(
                    MemoryReducer_State::started_gcs(&raw const old_state),
                    if MemoryReducer_State::id(&raw const (*this).state_) == Self::kWait {
                        c"will do more".as_ptr()
                    } else {
                        c"done".as_ptr()
                    }
                ),
            );
        }
    }

    pub unsafe fn NotifyPossibleGarbage(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let event = MemoryReducer_Event {
            type_: Self::kPossibleGarbage,
            time_ms: Heap::MonotonicallyIncreasingTimeInMs(MemoryReducerBase::heap(this as *mut MemoryReducerBase)),
            committed_memory: 0,
            next_gc_likely_to_collect_more: false,
            should_start_incremental_gc: false,
            can_start_incremental_gc: false,
        };
        let old_action = MemoryReducer_State::id(&raw const (*this).state_);
        (*this).state_ = Self::Step(&raw const (*this).state_, &raw const event);
        if old_action != Self::kWait && MemoryReducer_State::id(&raw const (*this).state_) == Self::kWait {
            // If we are transitioning to the WAIT state, start the timer.
            Self::ScheduleTimer(this, MemoryReducer_State::next_gc_start_ms(&raw const (*this).state_) - event.time_ms);
        }
    }

    pub unsafe fn WatchdogGC(state: *const MemoryReducer_State, event: *const MemoryReducer_Event) -> bool {
        MemoryReducer_State::last_gc_time_ms(state) != 0.0
            && (*event).time_ms
                > MemoryReducer_State::last_gc_time_ms(state) + *MemoryReducer_kWatchdogDelayMs.p() as f64
    }

    /// The step function that computes the next state from the current state and
    /// the incoming event.
    /// For specification of this function see the comment for MemoryReducer
    /// class.
    pub unsafe fn Step(state: *const MemoryReducer_State, event: *const MemoryReducer_Event) -> MemoryReducer_State {
        let on_1 = MemoryReducer_State::id(state);
        match on_1 {
            Self::kUninit | Self::kDone => {
                if (*event).type_ == Self::kTimer {
                    return *state;
                } else if (*event).type_ == Self::kMarkCompact {
                    if (*event).committed_memory
                        < rt::f64_to_usize(
                            MemoryReducer_State::committed_memory_at_last_run(state) as f64
                                * *MemoryReducer_kCommittedMemoryFactor.p(),
                        )
                        .max(
                            MemoryReducer_State::committed_memory_at_last_run(state)
                                .wrapping_add(*MemoryReducer_kCommittedMemoryDelta.p()),
                        )
                    {
                        return *state;
                    } else {
                        return MemoryReducer_State::CreateWait(
                            0,
                            (*event).time_ms + (*v8_flags.p()).memory_reducer_delay_ms.to_u32() as f64,
                            (*event).time_ms,
                        );
                    }
                } else {
                    return MemoryReducer_State::CreateWait(
                        0,
                        (*event).time_ms + (*v8_flags.p()).gc_memory_reducer_start_delay_ms.to_u32() as f64,
                        MemoryReducer_State::last_gc_time_ms(state),
                    );
                }
            }
            Self::kWait | Self::kRun => {
                if on_1 == Self::kWait {
                    let _cmp = CmpLEImpl_i32_i32(MemoryReducer_State::started_gcs(state), Self::MaxNumberOfGCs());
                    rt::check!(_cmp, V8_Fatal, c"state.started_gcs() <= MaxNumberOfGCs()");
                    match (*event).type_ {
                        Self::kPossibleGarbage => return *state,
                        Self::kTimer => {
                            if MemoryReducer_State::started_gcs(state) >= Self::MaxNumberOfGCs() {
                                return MemoryReducer_State::CreateDone(
                                    MemoryReducer_State::last_gc_time_ms(state),
                                    (*event).committed_memory,
                                );
                            } else if (*event).can_start_incremental_gc
                                && ((*event).should_start_incremental_gc || Self::WatchdogGC(state, event))
                            {
                                if MemoryReducer_State::next_gc_start_ms(state) <= (*event).time_ms {
                                    return MemoryReducer_State::CreateRun(
                                        MemoryReducer_State::started_gcs(state).wrapping_add(1),
                                    );
                                } else {
                                    return *state;
                                }
                            } else {
                                return MemoryReducer_State::CreateWait(
                                    MemoryReducer_State::started_gcs(state),
                                    (*event).time_ms + (*v8_flags.p()).memory_reducer_delay_ms.to_u32() as f64,
                                    MemoryReducer_State::last_gc_time_ms(state),
                                );
                            }
                        }
                        Self::kMarkCompact => {
                            return MemoryReducer_State::CreateWait(
                                MemoryReducer_State::started_gcs(state),
                                (*event).time_ms + (*v8_flags.p()).memory_reducer_delay_ms.to_u32() as f64,
                                (*event).time_ms,
                            );
                        }
                        _ => {}
                    }
                }
                let _cmp = CmpLEImpl_i32_i32(MemoryReducer_State::started_gcs(state), Self::MaxNumberOfGCs());
                rt::check!(_cmp, V8_Fatal, c"state.started_gcs() <= MaxNumberOfGCs()");
                if (*event).type_ == Self::kMarkCompact {
                    if MemoryReducer_State::started_gcs(state) < Self::MaxNumberOfGCs()
                        && ((*event).next_gc_likely_to_collect_more || MemoryReducer_State::started_gcs(state) == 1)
                    {
                        return MemoryReducer_State::CreateWait(
                            MemoryReducer_State::started_gcs(state),
                            (*event).time_ms + *MemoryReducer_kShortDelayMs.p() as f64,
                            (*event).time_ms,
                        );
                    } else {
                        return MemoryReducer_State::CreateDone((*event).time_ms, (*event).committed_memory);
                    }
                } else {
                    return *state;
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Posts a timer task that will call NotifyTimer after the given delay.
    pub unsafe fn ScheduleTimer(this: *mut Self, delay_ms: f64) {
        if Heap::IsTearingDown(MemoryReducerBase::heap(this as *mut MemoryReducerBase)) {
            return;
        }
        // Leave some room for precision error in task scheduler.
        let kSlackMs: f64 = 1e02;
        TaskRunner::PostDelayedTask(
            (*this).base.task_runner_.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_TimerTask_4d8e(&mut rt::scoped(make_unique_TimerTask_0(this)).0),
            (delay_ms + kSlackMs) / 1000.0,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39b01.p() }),
        );
    }

    pub unsafe fn MaxNumberOfGCs() -> i32 { (*v8_flags.p()).memory_reducer_gc_count.to_u32() as i32 }
}

impl LimitBasedMemoryReducer {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        MemoryReducerBase::ctor(this as *mut MemoryReducerBase, heap);
        (*this).base.vptr = &raw const LimitBasedMemoryReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).desired_run_time_ = __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043();
    }

    pub unsafe fn NotifyMarkCompact(this: *mut Self, committed_memory_before: usize) {
        Self::ScheduleTimer(
            this,
            TimeDelta::FromMilliseconds((*v8_flags.p()).memory_reducer_delay_ms.to_u32() as isize),
        );
    }

    pub unsafe fn NotifyPossibleGarbage(this: *mut Self) {
        if !(*this).desired_run_time_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            Self::ScheduleTimer(
                this,
                TimeDelta::FromMilliseconds((*v8_flags.p()).memory_reducer_delay_ms.to_u32() as isize),
            );
        }
    }

    pub unsafe fn ShouldGrowHeapSlowly(this: *mut Self) -> bool { false }

    pub unsafe fn ScheduleTimer(this: *mut Self, delay: TimeDelta) {
        if Heap::IsTearingDown((*this).base.heap_) {
            return;
        }
        if !(*this).desired_run_time_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            TaskRunner::PostDelayedTask(
                (*this).base.task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_TimerTask_4aeb(
                    &mut rt::scoped(make_unique_TimerTask_0_LimitBasedMemoryReducer_ptr(this)).0,
                ),
                TimeDelta::InSecondsF(&raw const delay),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4c1cf.p() }),
            );
        }
        __Cr_optional_15d95::<TimeTicks>::__Cr_op_assign_T_444_1bbeb(
            &raw mut (*this).desired_run_time_,
            TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(delay),
        );
    }
}

impl LimitBasedMemoryReducer_TimerTask {
    pub unsafe fn ctor(this: *mut Self, memory_reducer: *mut LimitBasedMemoryReducer) {
        CancelableTask::ctor(
            this as *mut CancelableTask,
            Heap::isolate(MemoryReducerBase::heap(memory_reducer as *mut MemoryReducerBase)),
        );
        (*this).base.base_Cancelable.vptr =
            &raw const LimitBasedMemoryReducer_TimerTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const LimitBasedMemoryReducer_TimerTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).memory_reducer_ = memory_reducer;
    }

    pub unsafe fn RunInternal(this: *mut Self) {
        let desired_run_time = *__Cr_optional_15d95::<TimeTicks>::__Cr_op_deref_67575(
            &raw mut (*(*this).memory_reducer_).desired_run_time_,
        );
        __Cr___optional_destruct_base_48189::<TimeTicks>::reset(
            &raw mut (*(*this).memory_reducer_).desired_run_time_.base.base.base.base.base.base,
        );
        let now = TimeTicks::Now();
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            now.base.op_cmp(desired_run_time.base),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            // A GC since the task was posted may have pushed `desired_run_time_`
            // forward without posting a new task. Reschedule for the remaining delay.
            LimitBasedMemoryReducer::ScheduleTimer(
                (*this).memory_reducer_,
                desired_run_time.base.op_sub_TimeTicks(now),
            );
            return;
        }
        let heap = MemoryReducerBase::heap((*this).memory_reducer_ as *mut MemoryReducerBase);
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(heap)));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(Heap::isolate(heap)));
        MainAllocator::FreeLinearAllocationArea(HeapAllocator::new_space_allocator(Heap::allocator(heap)));
        GCTracer::SampleAllocation(
            Heap::tracer(heap),
            now,
            Heap::NewSpaceAllocationCounter(heap),
            Heap::OldGenerationAllocationCounter(heap),
            Heap::EmbedderAllocationCounter(heap),
            Heap::ExternalAllocationCounter(heap),
        );
        if !IncrementalMarking::CanAndShouldBeStarted(Heap::incremental_marking(heap))
            || IncrementalMarking::IsMinorMarking(Heap::incremental_marking(heap))
        {
            LimitBasedMemoryReducer::NotifyPossibleGarbage((*this).memory_reducer_);
            return;
        }
        if IncrementalMarking::IsMarking(Heap::incremental_marking(heap)) {
            // The task will be rescheduled when the GC is finalized through
            // NotifyMarkCompact().
            return;
        }
        let mut reason: *const i8 = c"initial limit".as_ptr();
        let should_start_marking: bool = if HeapLimits::using_initial_limit(Heap::limits(heap)) {
            !IncrementalMarking::IsBelowActivationThresholds(Heap::incremental_marking(heap))
        } else {
            HeapLimits::UpdateAllocationLimits(
                Heap::limits(heap),
                Heap::CurrentHeapGrowingMode(heap),
                &HeapLimits::AtMostCurrentLimits(Heap::limits(heap)),
                c"MemoryReducer".as_ptr(),
            );
            let t_1 = Heap::IncrementalMarkingLimitReached(heap);
            let limit = t_1.first;
            reason = t_1.second;
            limit != heap_incremental_marking_limit::kNoLimit
        };
        if should_start_marking {
            Heap::StartIncrementalMarking(
                heap,
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kReduceMemoryFootprint),
                garbage_collection_reason::kMemoryReducer,
                kGCCallbackFlagCollectAllExternalMemory,
                garbage_collector::MARK_COMPACTOR,
                reason,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerBase_vtable {
    pub destroy: unsafe fn(*mut MemoryReducerBase),
    pub delete: unsafe fn(*mut MemoryReducerBase),
    pub NotifyMarkCompact: unsafe fn(*mut MemoryReducerBase, usize),
    pub NotifyPossibleGarbage: unsafe fn(*mut MemoryReducerBase),
    pub ShouldGrowHeapSlowly: unsafe fn(*mut MemoryReducerBase) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerBase {
    pub vptr: *const rt::Table,
    pub heap_: *mut Heap,
    pub task_runner_: shared_ptr<TaskRunner>,
}

pub static MemoryReducerBase_VTABLE: rt::Const<(rt::VTable<MemoryReducerBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerBase_vtable {
            destroy: MemoryReducerBase::dtor,
            delete: |p0| unsafe {
                MemoryReducerBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            NotifyMarkCompact: |p0, p1| rt::pure_virtual(),
            NotifyPossibleGarbage: |p0| rt::pure_virtual(),
            ShouldGrowHeapSlowly: |p0| rt::pure_virtual(),
        },
    },));

impl MemoryReducerBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const MemoryReducerBase_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).task_runner_);
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap_ }
}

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
    pub state_: MemoryReducer_State,
    pub js_calls_counter_: u32,
    pub js_calls_sample_time_ms_: f64,
    pub start_delay_ms_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer),
    pub delete: unsafe fn(*mut MemoryReducer),
    pub NotifyMarkCompact: unsafe fn(*mut MemoryReducer, usize),
    pub NotifyPossibleGarbage: unsafe fn(*mut MemoryReducer),
    pub ShouldGrowHeapSlowly: unsafe fn(*mut MemoryReducer) -> bool,
}

pub static MemoryReducer_VTABLE: rt::Const<(rt::VTable<MemoryReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducer_vtable {
        destroy: MemoryReducer::dtor,
        delete: |p0| unsafe {
            MemoryReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        NotifyMarkCompact: MemoryReducer::NotifyMarkCompact,
        NotifyPossibleGarbage: MemoryReducer::NotifyPossibleGarbage,
        ShouldGrowHeapSlowly: MemoryReducer::ShouldGrowHeapSlowly,
    },
},));

impl MemoryReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemoryReducerBase::dtor(this as *mut MemoryReducerBase); }
}

pub type MemoryReducer_Id = u32;
impl MemoryReducer {
    pub const kUninit: MemoryReducer_Id = 0;
    pub const kDone: MemoryReducer_Id = 1;
    pub const kWait: MemoryReducer_Id = 2;
    pub const kRun: MemoryReducer_Id = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_State {
    pub id_: MemoryReducer_Id,
    pub started_gcs_: i32,
    pub next_gc_start_ms_: f64,
    pub last_gc_time_ms_: f64,
    pub committed_memory_at_last_run_: usize,
}

impl MemoryReducer_State {
    #[inline]
    pub unsafe fn CreateUninitialized() -> Self { Self::new(MemoryReducer::kUninit, 0, 0.0, 0.0, 0) }

    #[inline]
    pub unsafe fn CreateDone(last_gc_time_ms: f64, committed_memory: usize) -> Self {
        Self::new(MemoryReducer::kDone, 0, 0.0, last_gc_time_ms, committed_memory)
    }

    #[inline]
    pub unsafe fn CreateWait(started_gcs: i32, next_gc_time_ms: f64, last_gc_time_ms: f64) -> Self {
        Self::new(MemoryReducer::kWait, started_gcs, next_gc_time_ms, last_gc_time_ms, 0)
    }

    #[inline]
    pub unsafe fn CreateRun(started_gcs: i32) -> Self { Self::new(MemoryReducer::kRun, started_gcs, 0.0, 0.0, 0) }

    #[inline]
    pub unsafe fn id(this: *const Self) -> MemoryReducer_Id { (*this).id_ }

    #[inline]
    pub unsafe fn started_gcs(this: *const Self) -> i32 { (*this).started_gcs_ }

    #[inline]
    pub unsafe fn next_gc_start_ms(this: *const Self) -> f64 { (*this).next_gc_start_ms_ }

    #[inline]
    pub unsafe fn last_gc_time_ms(this: *const Self) -> f64 { (*this).last_gc_time_ms_ }

    #[inline]
    pub unsafe fn committed_memory_at_last_run(this: *const Self) -> usize { (*this).committed_memory_at_last_run_ }

    #[inline]
    pub unsafe fn new(
        action: MemoryReducer_Id,
        started_gcs: i32,
        next_gc_start_ms: f64,
        last_gc_time_ms: f64,
        committed_memory_at_last_run: usize,
    ) -> Self {
        Self {
            id_: action,
            started_gcs_: started_gcs,
            next_gc_start_ms_: next_gc_start_ms,
            last_gc_time_ms_: last_gc_time_ms,
            committed_memory_at_last_run_: committed_memory_at_last_run,
        }
    }
}

pub type MemoryReducer_EventType = u32;
impl MemoryReducer {
    pub const kTimer: MemoryReducer_EventType = 0;
    pub const kMarkCompact: MemoryReducer_EventType = 1;
    pub const kPossibleGarbage: MemoryReducer_EventType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_Event {
    pub type_: MemoryReducer_EventType,
    pub time_ms: f64,
    pub committed_memory: usize,
    pub next_gc_likely_to_collect_more: bool,
    pub should_start_incremental_gc: bool,
    pub can_start_incremental_gc: bool,
}

impl MemoryReducer {
    #[inline]
    pub unsafe fn ShouldGrowHeapSlowly(this: *mut Self) -> bool {
        MemoryReducer_State::id(&raw const (*this).state_) == Self::kDone
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_TimerTask {
    pub base: CancelableTask,
    pub memory_reducer_: *mut MemoryReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_TimerTask_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_TimerTask),
    pub delete: unsafe fn(*mut MemoryReducer_TimerTask),
    pub Run: unsafe fn(*mut MemoryReducer_TimerTask),
    pub RunInternal: unsafe fn(*mut MemoryReducer_TimerTask),
}

pub static MemoryReducer_TimerTask_VTABLE: rt::Const<(
    rt::VTable<MemoryReducer_TimerTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducer_TimerTask_vtable {
            destroy: MemoryReducer_TimerTask::dtor,
            delete: |p0| unsafe {
                MemoryReducer_TimerTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: MemoryReducer_TimerTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MemoryReducer_TimerTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                MemoryReducer_TimerTask::dtor((p0 as *mut u8).sub(offset_of!(MemoryReducer_TimerTask, base.base_Task))
                    as *mut MemoryReducer_TimerTask)
            },
            delete: |p0| unsafe {
                MemoryReducer_TimerTask::dtor((p0 as *mut u8).sub(offset_of!(MemoryReducer_TimerTask, base.base_Task))
                    as *mut MemoryReducer_TimerTask);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MemoryReducer_TimerTask, base.base_Task)) as *mut rt::c_void
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl MemoryReducer_TimerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducer {
    pub base: MemoryReducerBase,
    pub desired_run_time_: __Cr_optional_15d95<TimeTicks>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducer_vtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducer),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducer),
    pub NotifyMarkCompact: unsafe fn(*mut LimitBasedMemoryReducer, usize),
    pub NotifyPossibleGarbage: unsafe fn(*mut LimitBasedMemoryReducer),
    pub ShouldGrowHeapSlowly: unsafe fn(*mut LimitBasedMemoryReducer) -> bool,
}

pub static LimitBasedMemoryReducer_VTABLE: rt::Const<(rt::VTable<LimitBasedMemoryReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LimitBasedMemoryReducer_vtable {
            destroy: LimitBasedMemoryReducer::dtor,
            delete: |p0| unsafe {
                LimitBasedMemoryReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            NotifyMarkCompact: LimitBasedMemoryReducer::NotifyMarkCompact,
            NotifyPossibleGarbage: LimitBasedMemoryReducer::NotifyPossibleGarbage,
            ShouldGrowHeapSlowly: LimitBasedMemoryReducer::ShouldGrowHeapSlowly,
        },
    },));

impl LimitBasedMemoryReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemoryReducerBase::dtor(this as *mut MemoryReducerBase); }

    #[inline]
    pub unsafe fn is_scheduled(this: *const Self) -> bool {
        (*this).desired_run_time_.base.base.base.base.base.__Cr_has_value_const_bef97()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducer_TimerTask {
    pub base: CancelableTask,
    pub memory_reducer_: *mut LimitBasedMemoryReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducer_TimerTask_vtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducer_TimerTask),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducer_TimerTask),
    pub Run: unsafe fn(*mut LimitBasedMemoryReducer_TimerTask),
    pub RunInternal: unsafe fn(*mut LimitBasedMemoryReducer_TimerTask),
}

pub static LimitBasedMemoryReducer_TimerTask_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducer_TimerTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LimitBasedMemoryReducer_TimerTask_vtable {
            destroy: LimitBasedMemoryReducer_TimerTask::dtor,
            delete: |p0| unsafe {
                LimitBasedMemoryReducer_TimerTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: LimitBasedMemoryReducer_TimerTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LimitBasedMemoryReducer_TimerTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                LimitBasedMemoryReducer_TimerTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducer_TimerTask, base.base_Task))
                        as *mut LimitBasedMemoryReducer_TimerTask,
                )
            },
            delete: |p0| unsafe {
                LimitBasedMemoryReducer_TimerTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducer_TimerTask, base.base_Task))
                        as *mut LimitBasedMemoryReducer_TimerTask,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducer_TimerTask, base.base_Task))
                    as *mut rt::c_void);
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl LimitBasedMemoryReducer_TimerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }
}
