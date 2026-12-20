// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-balancer.cc, src/heap/memory-balancer.h

use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::{TaskRunner, Task_vtable, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_SmoothedBytesAndDuration};
use crate::lib::source_location::{__Cr_source_location___impl_value_29f8a, source_location};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_HeartbeatTask_0;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

impl MemoryBalancer {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, startup_time: TimeTicks) {
        (*this).heap_ = heap;
        (*this).live_memory_after_gc_ = 0;
        (*this).embedder_allocation_limit_ = 0;
        (*this).major_allocation_rate_ =
            __Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_new_0c043();
        (*this).major_gc_speed_ = __Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_new_0c043();
        (*this).last_measured_memory_ = 0;
        (*this).last_measured_at_ = startup_time;
        (*this).heartbeat_task_started_ = false;
    }

    pub unsafe fn RecomputeLimits(this: *mut Self, embedder_allocation_limit: usize, time: TimeTicks) {
        (*this).embedder_allocation_limit_ = embedder_allocation_limit;
        (*this).live_memory_after_gc_ = Heap::OldGenerationSizeOfObjects((*this).heap_);
        (*this).last_measured_memory_ = (*this).live_memory_after_gc_;
        (*this).last_measured_at_ = time;
        Self::RefreshLimit(this);
        Self::PostHeartbeatTask(this);
    }

    pub unsafe fn RefreshLimit(this: *mut Self) {
        rt::check!(
            __optional_storage_base_SmoothedBytesAndDuration::__Cr_has_value_const_8f61d(
                &raw const (*this).major_allocation_rate_.base.base.base.base.base
            ),
            V8_Fatal,
            c"major_allocation_rate_.has_value()"
        );
        rt::check!(
            __optional_storage_base_SmoothedBytesAndDuration::__Cr_has_value_const_8f61d(
                &raw const (*this).major_gc_speed_.base.base.base.base.base
            ),
            V8_Fatal,
            c"major_gc_speed_.has_value()"
        );
        let computed_limit: usize = rt::f64_to_usize(
            (*this).live_memory_after_gc_ as f64
                + rt::math::sqrt(
                    (*this).live_memory_after_gc_ as f64
                        * (*__Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_value_8f9cf(
                            &raw mut (*this).major_allocation_rate_,
                        ))
                        .rate()
                        / (*__Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_value_8f9cf(
                            &raw mut (*this).major_gc_speed_,
                        ))
                        .rate()
                        / (*v8_flags.p()).memory_balancer_c_value.to_f64(),
                ),
        );
        // 2 MB of extra space.
        // This allows the heap size to not decay to CurrentSizeOfObject()
        // and prevents GC from triggering if, after a long period of idleness,
        // a small allocation appears.
        let kMinHeapExtraSpace = (2 * MB) as usize;
        let minimum_limit = (*this).live_memory_after_gc_.wrapping_add(kMinHeapExtraSpace);
        let mut new_limit = minimum_limit.max(computed_limit);
        new_limit = new_limit.min(HeapLimits::max_old_generation_size(Heap::limits((*this).heap_)));
        new_limit = new_limit.max(HeapLimits::min_old_generation_size(Heap::limits((*this).heap_)));
        if (*v8_flags.p()).trace_memory_balancer.to_bool() {
            Isolate::PrintWithTimestamp(Heap::isolate((*this).heap_), c"MemoryBalancer: allocation-rate=%.1lfKB/ms gc-speed=%.1lfKB/ms minium-limit=%.1lfM computed-limit=%.1lfM new-limit=%.1lfM\n".as_ptr(), rt::va!((*__Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_value_8f9cf(&raw mut (*this).major_allocation_rate_)).rate() / KB as f64, (*__Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_value_8f9cf(&raw mut (*this).major_gc_speed_)).rate() / KB as f64, minimum_limit as f64 / MB as f64, computed_limit as f64 / MB as f64, new_limit as f64 / MB as f64));
        }
        HeapLimits::SetAllocationLimit(
            Heap::limits((*this).heap_),
            new_limit,
            new_limit.wrapping_add((*this).embedder_allocation_limit_),
            c"MemoryBalancer".as_ptr(),
        );
    }

    pub unsafe fn UpdateGCSpeed(this: *mut Self, major_gc_bytes: usize, major_gc_duration: TimeDelta) {
        if !__Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_to_bool_const_7821f(
            &raw const (*this).major_gc_speed_,
        ) {
            __Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_op_assign_T_444_c0b3f(
                &raw mut (*this).major_gc_speed_,
                MemoryBalancer_SmoothedBytesAndDuration::new(
                    major_gc_bytes,
                    TimeDelta::InMillisecondsF(&raw const major_gc_duration),
                ),
            );
        } else {
            MemoryBalancer_SmoothedBytesAndDuration::Update(
                __Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_op_arrow_35013(
                    &raw mut (*this).major_gc_speed_,
                ),
                major_gc_bytes,
                TimeDelta::InMillisecondsF(&raw const major_gc_duration),
                Self::kMajorGCDecayRate,
            );
        }
    }

    pub unsafe fn UpdateAllocationRate(
        this: *mut Self,
        major_allocation_bytes: usize,
        major_allocation_duration: TimeDelta,
    ) {
        if !__Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_to_bool_const_7821f(
            &raw const (*this).major_allocation_rate_,
        ) {
            __Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_op_assign_T_444_c0b3f(
                &raw mut (*this).major_allocation_rate_,
                MemoryBalancer_SmoothedBytesAndDuration::new(
                    major_allocation_bytes,
                    TimeDelta::InMillisecondsF(&raw const major_allocation_duration),
                ),
            );
        } else {
            MemoryBalancer_SmoothedBytesAndDuration::Update(
                __Cr_optional_15d95::<MemoryBalancer_SmoothedBytesAndDuration>::__Cr_op_arrow_35013(
                    &raw mut (*this).major_allocation_rate_,
                ),
                major_allocation_bytes,
                TimeDelta::InMillisecondsF(&raw const major_allocation_duration),
                Self::kMajorAllocationDecayRate,
            );
        }
    }

    pub unsafe fn HeartbeatUpdate(this: *mut Self) {
        (*this).heartbeat_task_started_ = false;
        let time = TimeTicks::Now();
        let memory = Heap::OldGenerationSizeOfObjects((*this).heap_);
        let duration = time.base.op_sub_TimeTicks((*this).last_measured_at_);
        let allocated_bytes: usize =
            if memory > (*this).last_measured_memory_ { memory.wrapping_sub((*this).last_measured_memory_) } else { 0 };
        Self::UpdateAllocationRate(this, allocated_bytes, duration);
        (*this).last_measured_memory_ = memory;
        (*this).last_measured_at_ = time;
        Self::RefreshLimit(this);
        Self::PostHeartbeatTask(this);
    }

    pub unsafe fn PostHeartbeatTask(this: *mut Self) {
        if (*this).heartbeat_task_started_ {
            return;
        }
        (*this).heartbeat_task_started_ = true;
        TaskRunner::PostDelayedTask(
            rt::scoped(Heap::GetForegroundTaskRunner((*this).heap_, task_priority::kUserBlocking)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_HeartbeatTask_fbd6(
                &mut rt::scoped(make_unique_HeartbeatTask_0(Heap::isolate((*this).heap_), this)).0,
            ),
            1.0,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29f8a.p() }),
        );
    }
}

impl HeartbeatTask {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, mb: *mut MemoryBalancer) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const HeartbeatTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const HeartbeatTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).mb_ = mb;
    }

    /// v8::internal::CancelableTask overrides.
    pub unsafe fn RunInternal(this: *mut Self) { MemoryBalancer::HeartbeatUpdate((*this).mb_); }
}

/// The class that implements memory balancing.
/// Listen to allocation/garbage collection events
/// and smooth them using an exponentially weighted moving average (EWMA).
/// Spawn a heartbeat task that monitors allocation rate.
/// Calculate heap limit and update it accordingly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBalancer {
    pub heap_: *mut Heap,
    /// Live memory estimate of the heap, obtained at the last major garbage
    /// collection.
    pub live_memory_after_gc_: usize,
    /// We want to set the old_generation_allocation_limit our way,
    /// but when we do so we are taking memory from the external heap,
    /// because the global allocation limit is shared between old generation and
    /// external heap. We thus calculate the external heap limit and keep it
    /// unchanged, by 'patching' the global_allocation_limit_.
    /// A more principled solution is to also manage the external heapusing
    /// membalancer. We can also replace global_allocation_limit_ in heap.cc with
    /// external_allocation_limit_. Then we can recover global_allocation_limit_
    /// via old_generation_allocation_limit_ + external_allocation_limit_.
    pub embedder_allocation_limit_: usize,
    /// Our estimate of major allocation rate and major GC speed.
    pub major_allocation_rate_: __Cr_optional_15d95<MemoryBalancer_SmoothedBytesAndDuration>,
    pub major_gc_speed_: __Cr_optional_15d95<MemoryBalancer_SmoothedBytesAndDuration>,
    /// HeartbeatTask uses the diff between last observed time/memory and
    /// current time/memory to calculate the allocation rate.
    pub last_measured_memory_: usize,
    pub last_measured_at_: TimeTicks,
    pub heartbeat_task_started_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBalancer_SmoothedBytesAndDuration {
    pub bytes_: f64,
    pub duration_: f64,
}

impl MemoryBalancer_SmoothedBytesAndDuration {
    #[inline]
    pub unsafe fn new(bytes: usize, duration: f64) -> Self { Self { bytes_: bytes as f64, duration_: duration } }

    #[inline]
    pub unsafe fn Update(this: *mut Self, bytes: usize, duration: f64, decay_rate: f64) {
        (*this).bytes_ = (*this).bytes_ * decay_rate + bytes as f64 * (1.0 - decay_rate);
        (*this).duration_ = (*this).duration_ * decay_rate + duration * (1.0 - decay_rate);
    }

    /// Return memory (in bytes) over time (in millis).
    #[inline]
    pub unsafe fn rate(self) -> f64 { self.bytes_ / self.duration_ }
}

impl MemoryBalancer {
    pub const kMajorAllocationDecayRate: f64 = 0.95;

    pub const kMajorGCDecayRate: f64 = 0.5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeartbeatTask {
    pub base: CancelableTask,
    pub mb_: *mut MemoryBalancer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeartbeatTask_vtable {
    pub destroy: unsafe fn(*mut HeartbeatTask),
    pub delete: unsafe fn(*mut HeartbeatTask),
    pub Run: unsafe fn(*mut HeartbeatTask),
    pub RunInternal: unsafe fn(*mut HeartbeatTask),
}

pub static HeartbeatTask_VTABLE: rt::Const<(rt::VTable<HeartbeatTask_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: HeartbeatTask_vtable {
                destroy: HeartbeatTask::dtor,
                delete: |p0| unsafe {
                    HeartbeatTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: HeartbeatTask::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(HeartbeatTask, base.base_Task) as isize),
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe {
                    HeartbeatTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_Task)) as *mut HeartbeatTask
                    )
                },
                delete: |p0| unsafe {
                    HeartbeatTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_Task)) as *mut HeartbeatTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_Task)) as *mut rt::c_void
                    );
                },
                Run: |p0| unsafe {
                    CancelableTask::Run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

impl HeartbeatTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }
}
