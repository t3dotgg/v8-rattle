// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-balancer.cc, src/heap/memory-balancer.h

use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_540_VALUE, source_location};
use crate::src::base::logging::check;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::memory::make_unique_heartbeat_task;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

/// The class that implements memory balancing.
/// Listen to allocation/garbage collection events
/// and smooth them using an exponentially weighted moving average (EWMA).
/// Spawn a heartbeat task that monitors allocation rate.
/// Calculate heap limit and update it accordingly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBalancer {
    pub heap: *mut Heap,
    /// Live memory estimate of the heap, obtained at the last major garbage
    /// collection.
    pub live_memory_after_gc: usize,
    /// We want to set the old_generation_allocation_limit our way,
    /// but when we do so we are taking memory from the external heap,
    /// because the global allocation limit is shared between old generation and
    /// external heap. We thus calculate the external heap limit and keep it
    /// unchanged, by 'patching' the global_allocation_limit.
    /// A more principled solution is to also manage the external heapusing
    /// membalancer. We can also replace global_allocation_limit in heap.cc with
    /// external_allocation_limit. Then we can recover global_allocation_limit
    /// via old_generation_allocation_limit + external_allocation_limit.
    pub embedder_allocation_limit: usize,
    /// Our estimate of major allocation rate and major GC speed.
    pub major_allocation_rate: optional<MemoryBalancerSmoothedBytesAndDuration>,
    pub major_gc_speed: optional<MemoryBalancerSmoothedBytesAndDuration>,
    /// HeartbeatTask uses the diff between last observed time/memory and
    /// current time/memory to calculate the allocation rate.
    pub last_measured_memory: usize,
    pub last_measured_at: TimeTicks,
    pub heartbeat_task_started: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBalancerSmoothedBytesAndDuration {
    pub bytes: f64,
    pub duration: f64,
}

impl MemoryBalancerSmoothedBytesAndDuration {
    #[inline]
    pub unsafe fn new(bytes: usize, duration: f64) -> Self { Self { bytes: bytes as f64, duration } }

    #[inline]
    pub unsafe fn update(this: *mut Self, bytes: usize, duration: f64, decay_rate: f64) {
        (*this).bytes = (*this).bytes * decay_rate + bytes as f64 * (1.0 - decay_rate);
        (*this).duration = (*this).duration * decay_rate + duration * (1.0 - decay_rate);
    }

    /// Return memory (in bytes) over time (in millis).
    #[inline]
    pub unsafe fn rate(self) -> f64 { self.bytes / self.duration }
}

impl MemoryBalancer {
    pub const MAJOR_ALLOCATION_DECAY_RATE: f64 = 0.95;

    pub const MAJOR_GC_DECAY_RATE: f64 = 0.5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeartbeatTask {
    pub base: CancelableTask,
    pub mb: *mut MemoryBalancer,
}

impl HeartbeatTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const HeartbeatTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeartbeatTaskVtable {
    pub destroy: unsafe fn(*mut HeartbeatTask),
    pub delete: unsafe fn(*mut HeartbeatTask),
    pub run: unsafe fn(*mut HeartbeatTask),
    pub run_internal: unsafe fn(*mut HeartbeatTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static HEARTBEAT_TASK_VTABLE: rt::Const<(rt::VTable<HeartbeatTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: HeartbeatTaskVtable {
                destroy: HeartbeatTask::destroy,
                delete: |p0| unsafe {
                    HeartbeatTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: HeartbeatTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(HeartbeatTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    HeartbeatTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)) as *mut HeartbeatTask
                    )
                },
                delete: |p0| unsafe {
                    HeartbeatTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)) as *mut HeartbeatTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

rt::forward!(HeartbeatTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MemoryBalancer {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, startup_time: TimeTicks) {
        (*this).heap = heap;
        (*this).live_memory_after_gc = 0;
        (*this).embedder_allocation_limit = 0;
        (*this).major_allocation_rate = optional::<MemoryBalancerSmoothedBytesAndDuration>::new();
        (*this).major_gc_speed = optional::<MemoryBalancerSmoothedBytesAndDuration>::new();
        (*this).last_measured_memory = 0;
        (*this).last_measured_at = startup_time;
        (*this).heartbeat_task_started = false;
    }

    pub unsafe fn recompute_limits(this: *mut Self, embedder_allocation_limit: usize, time: TimeTicks) {
        (*this).embedder_allocation_limit = embedder_allocation_limit;
        (*this).live_memory_after_gc = Heap::old_generation_size_of_objects((*this).heap);
        (*this).last_measured_memory = (*this).live_memory_after_gc;
        (*this).last_measured_at = time;
        Self::refresh_limit(this);
        Self::post_heartbeat_task(this);
    }

    pub unsafe fn refresh_limit(this: *mut Self) {
        check!(
            __optional_storage_base::<
                MemoryBalancerSmoothedBytesAndDuration,
                OptionalDestructBaseTrue<MemoryBalancerSmoothedBytesAndDuration>,
            >::has_value_2(&raw const (*this).major_allocation_rate.base.base.base.base.base),
            c"major_allocation_rate_.has_value()"
        );
        check!(
            __optional_storage_base::<
                MemoryBalancerSmoothedBytesAndDuration,
                OptionalDestructBaseTrue<MemoryBalancerSmoothedBytesAndDuration>,
            >::has_value_2(&raw const (*this).major_gc_speed.base.base.base.base.base),
            c"major_gc_speed_.has_value()"
        );
        let computed_limit: usize = rt::f64_to_usize(
            (*this).live_memory_after_gc as f64
                + rt::math::sqrt(
                    (*this).live_memory_after_gc as f64
                        * (*optional::<MemoryBalancerSmoothedBytesAndDuration>::value_mut_2(
                            &raw mut (*this).major_allocation_rate,
                        ))
                        .rate()
                        / (*optional::<MemoryBalancerSmoothedBytesAndDuration>::value_mut_2(
                            &raw mut (*this).major_gc_speed,
                        ))
                        .rate()
                        / V8_FLAGS.memory_balancer_c_value.to_f64(),
                ),
        );
        // 2 MB of extra space.
        // This allows the heap size to not decay to CurrentSizeOfObject()
        // and prevents GC from triggering if, after a long period of idleness,
        // a small allocation appears.
        let min_heap_extra_space = (2 * MB) as usize;
        let minimum_limit = (*this).live_memory_after_gc.wrapping_add(min_heap_extra_space);
        let mut new_limit = minimum_limit.max(computed_limit);
        new_limit = new_limit.min(HeapLimits::max_old_generation_size(Heap::limits((*this).heap)));
        new_limit = new_limit.max(HeapLimits::min_old_generation_size(Heap::limits((*this).heap)));
        if V8_FLAGS.trace_memory_balancer.to_bool() {
            Isolate::print_with_timestamp(Heap::isolate((*this).heap), c"MemoryBalancer: allocation-rate=%.1lfKB/ms gc-speed=%.1lfKB/ms minium-limit=%.1lfM computed-limit=%.1lfM new-limit=%.1lfM\n".as_ptr(), rt::va!((*optional::<MemoryBalancerSmoothedBytesAndDuration>::value_mut_2(&raw mut (*this).major_allocation_rate)).rate() / KB as f64, (*optional::<MemoryBalancerSmoothedBytesAndDuration>::value_mut_2(&raw mut (*this).major_gc_speed)).rate() / KB as f64, minimum_limit as f64 / MB as f64, computed_limit as f64 / MB as f64, new_limit as f64 / MB as f64));
        }
        HeapLimits::set_allocation_limit(
            Heap::limits((*this).heap),
            new_limit,
            new_limit.wrapping_add((*this).embedder_allocation_limit),
            c"MemoryBalancer".as_ptr(),
        );
    }

    pub unsafe fn update_gc_speed(this: *mut Self, major_gc_bytes: usize, major_gc_duration: TimeDelta) {
        if !optional::<MemoryBalancerSmoothedBytesAndDuration>::to_bool_2(&raw const (*this).major_gc_speed) {
            optional::<MemoryBalancerSmoothedBytesAndDuration>::assign_v_2(
                &raw mut (*this).major_gc_speed,
                MemoryBalancerSmoothedBytesAndDuration::new(
                    major_gc_bytes,
                    TimeDelta::in_milliseconds_f(&raw const major_gc_duration),
                ),
            );
        } else {
            MemoryBalancerSmoothedBytesAndDuration::update(
                optional::<MemoryBalancerSmoothedBytesAndDuration>::arrow_mut(&raw mut (*this).major_gc_speed),
                major_gc_bytes,
                TimeDelta::in_milliseconds_f(&raw const major_gc_duration),
                Self::MAJOR_GC_DECAY_RATE,
            );
        }
    }

    pub unsafe fn update_allocation_rate(
        this: *mut Self,
        major_allocation_bytes: usize,
        major_allocation_duration: TimeDelta,
    ) {
        if !optional::<MemoryBalancerSmoothedBytesAndDuration>::to_bool_2(&raw const (*this).major_allocation_rate) {
            optional::<MemoryBalancerSmoothedBytesAndDuration>::assign_v_2(
                &raw mut (*this).major_allocation_rate,
                MemoryBalancerSmoothedBytesAndDuration::new(
                    major_allocation_bytes,
                    TimeDelta::in_milliseconds_f(&raw const major_allocation_duration),
                ),
            );
        } else {
            MemoryBalancerSmoothedBytesAndDuration::update(
                optional::<MemoryBalancerSmoothedBytesAndDuration>::arrow_mut(&raw mut (*this).major_allocation_rate),
                major_allocation_bytes,
                TimeDelta::in_milliseconds_f(&raw const major_allocation_duration),
                Self::MAJOR_ALLOCATION_DECAY_RATE,
            );
        }
    }

    pub unsafe fn heartbeat_update(this: *mut Self) {
        (*this).heartbeat_task_started = false;
        let time = TimeTicks::now();
        let memory = Heap::old_generation_size_of_objects((*this).heap);
        let duration = time.base.sub((*this).last_measured_at);
        let allocated_bytes: usize =
            if memory > (*this).last_measured_memory { memory.wrapping_sub((*this).last_measured_memory) } else { 0 };
        Self::update_allocation_rate(this, allocated_bytes, duration);
        (*this).last_measured_memory = memory;
        (*this).last_measured_at = time;
        Self::refresh_limit(this);
        Self::post_heartbeat_task(this);
    }

    pub unsafe fn post_heartbeat_task(this: *mut Self) {
        if (*this).heartbeat_task_started {
            return;
        }
        (*this).heartbeat_task_started = true;
        TaskRunner::post_delayed_task(
            rt::scoped(Heap::get_foreground_task_runner((*this).heap, TaskPriority::UserBlocking)).0.arrow(),
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_heartbeat_task(
                &mut rt::scoped(make_unique_heartbeat_task(Heap::isolate((*this).heap), this)).0,
            ),
            1.0,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_540_VALUE.p() }),
        );
    }
}

impl HeartbeatTask {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, mb: *mut MemoryBalancer) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = rt::table!(HEARTBEAT_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(HEARTBEAT_TASK_VTABLE, 1);
        (*this).mb = mb;
    }

    /// v8::internal::CancelableTask overrides.
    pub unsafe fn run_internal(this: *mut Self) { MemoryBalancer::heartbeat_update((*this).mb); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_balancer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
