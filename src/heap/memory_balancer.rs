// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-balancer.cc, src/heap/memory-balancer.h

use std::ptr;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::{Task, TaskPriority, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_596_VALUE, source_location};
use crate::src::base::logging::check;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::memory::make_unique_heartbeat_task;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::Heap;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// The class that implements memory balancing.
/// Listen to allocation/garbage collection events
/// and smooth them using an exponentially weighted moving average (EWMA).
/// Spawn a heartbeat task that monitors allocation rate.
/// Calculate heap limit and update it accordingly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBalancer {
    pub heap: Ptr<Heap>,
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
    pub major_allocation_rate: optional_3<MemoryBalancerSmoothedBytesAndDuration>,
    pub major_gc_speed: optional_3<MemoryBalancerSmoothedBytesAndDuration>,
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
    pub unsafe fn update(&self, bytes: usize, duration: f64, decay_rate: f64) {
        self.m().bytes = self.bytes * decay_rate + bytes as f64 * (1.0 - decay_rate);
        self.m().duration = self.duration * decay_rate + duration * (1.0 - decay_rate);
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
    pub mb: Ptr<MemoryBalancer>,
}

rt::derives!(HeartbeatTask, base: CancelableTask);

impl HeartbeatTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeartbeatTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }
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
            type_info: ptr::null(),
            slots: HeartbeatTaskVtable {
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
            offset_to_top: -(offset_of!(HeartbeatTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(HeartbeatTask, base.base_task))
                        .cast::<HeartbeatTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(HeartbeatTask, base.base_task))
                        .cast::<HeartbeatTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)).cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

impl MemoryBalancer {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, startup_time: TimeTicks) {
        self.m().heap = heap;
        self.m().live_memory_after_gc = 0;
        self.m().embedder_allocation_limit = 0;
        self.m().major_allocation_rate = optional_3::<MemoryBalancerSmoothedBytesAndDuration>::new();
        self.m().major_gc_speed = optional_3::<MemoryBalancerSmoothedBytesAndDuration>::new();
        self.m().last_measured_memory = 0;
        self.m().last_measured_at = startup_time;
        self.m().heartbeat_task_started = false;
    }

    pub unsafe fn recompute_limits(&self, embedder_allocation_limit: usize, time: TimeTicks) {
        self.m().embedder_allocation_limit = embedder_allocation_limit;
        self.m().live_memory_after_gc = self.heap.old_generation_size_of_objects();
        self.m().last_measured_memory = self.live_memory_after_gc;
        self.m().last_measured_at = time;
        self.refresh_limit();
        self.post_heartbeat_task();
    }

    pub unsafe fn refresh_limit(&self) {
        check!(self.major_allocation_rate.base.has_value_2(), c"major_allocation_rate_.has_value()");
        check!(self.major_gc_speed.base.has_value_2(), c"major_gc_speed_.has_value()");
        let computed_limit: usize = rt::f64_to_usize(
            self.live_memory_after_gc as f64
                + rt::math::sqrt(
                    self.live_memory_after_gc as f64 * self.major_allocation_rate.value_mut_2().rate()
                        / self.major_gc_speed.value_mut_2().rate()
                        / V8_FLAGS.memory_balancer_c_value.to_value(),
                ),
        );
        // 2 MB of extra space.
        // This allows the heap size to not decay to CurrentSizeOfObject()
        // and prevents GC from triggering if, after a long period of idleness,
        // a small allocation appears.
        let min_heap_extra_space = (2 * MB) as usize;
        let minimum_limit = self.live_memory_after_gc.wrapping_add(min_heap_extra_space);
        let mut new_limit = minimum_limit.max(computed_limit);
        new_limit = new_limit.min(self.heap.limits().max_old_generation_size());
        new_limit = new_limit.max(self.heap.limits().min_old_generation_size());
        if V8_FLAGS.trace_memory_balancer.to_value() {
            self.heap.isolate().print_with_timestamp(c"MemoryBalancer: allocation-rate=%.1lfKB/ms gc-speed=%.1lfKB/ms minium-limit=%.1lfM computed-limit=%.1lfM new-limit=%.1lfM\n".p(), rt::va!(self.major_allocation_rate.value_mut_2().rate() / KB as f64, self.major_gc_speed.value_mut_2().rate() / KB as f64, minimum_limit as f64 / MB as f64, computed_limit as f64 / MB as f64, new_limit as f64 / MB as f64));
        }
        self.heap.limits().set_allocation_limit(
            new_limit,
            new_limit.wrapping_add(self.embedder_allocation_limit),
            c"MemoryBalancer".p(),
        );
    }

    pub unsafe fn update_gc_speed(&self, major_gc_bytes: usize, major_gc_duration: TimeDelta) {
        if !self.major_gc_speed.to_bool_2() {
            self.major_gc_speed.assign_value_2::<MemoryBalancerSmoothedBytesAndDuration>(
                MemoryBalancerSmoothedBytesAndDuration::new(major_gc_bytes, major_gc_duration.in_milliseconds_f()),
            );
        } else {
            self.major_gc_speed.arrow_mut_2().update(
                major_gc_bytes,
                major_gc_duration.in_milliseconds_f(),
                Self::MAJOR_GC_DECAY_RATE,
            );
        }
    }

    pub unsafe fn update_allocation_rate(&self, major_allocation_bytes: usize, major_allocation_duration: TimeDelta) {
        if !self.major_allocation_rate.to_bool_2() {
            self.major_allocation_rate.assign_value_2::<MemoryBalancerSmoothedBytesAndDuration>(
                MemoryBalancerSmoothedBytesAndDuration::new(
                    major_allocation_bytes,
                    major_allocation_duration.in_milliseconds_f(),
                ),
            );
        } else {
            self.major_allocation_rate.arrow_mut_2().update(
                major_allocation_bytes,
                major_allocation_duration.in_milliseconds_f(),
                Self::MAJOR_ALLOCATION_DECAY_RATE,
            );
        }
    }

    pub unsafe fn heartbeat_update(&self) {
        self.m().heartbeat_task_started = false;
        let time = TimeTicks::now();
        let memory = self.heap.old_generation_size_of_objects();
        let duration = time.sub(self.last_measured_at);
        let allocated_bytes: usize =
            if memory > self.last_measured_memory { memory.wrapping_sub(self.last_measured_memory) } else { 0 };
        self.update_allocation_rate(allocated_bytes, duration);
        self.m().last_measured_memory = memory;
        self.m().last_measured_at = time;
        self.refresh_limit();
        self.post_heartbeat_task();
    }

    pub unsafe fn post_heartbeat_task(&self) {
        if self.heartbeat_task_started {
            return;
        }
        self.m().heartbeat_task_started = true;
        rt::scoped(self.heap.get_foreground_task_runner(TaskPriority::UserBlocking)).0.post_delayed_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_heartbeat_task(Ptr::to(
                &mut rt::scoped(make_unique_heartbeat_task(self.heap.isolate(), self.p())).0,
            )),
            1.0,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_596_VALUE.p() }),
        );
    }
}

impl HeartbeatTask {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, mb: Ptr<MemoryBalancer>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(HEARTBEAT_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(HEARTBEAT_TASK_VTABLE, 1));
        self.m().mb = mb;
    }

    /// v8::internal::CancelableTask overrides.
    pub unsafe fn run_internal(&self) { self.mb.heartbeat_update(); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_balancer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
