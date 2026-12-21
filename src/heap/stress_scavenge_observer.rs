// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/stress-scavenge-observer.cc, src/heap/stress-scavenge-observer.h

use std::ptr;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::heap::Heap;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressScavengeObserver {
    pub base: AllocationObserver,
    pub heap: Ptr<Heap>,
    pub limit_percentage: i32,
    pub has_requested_gc: bool,
    pub max_new_space_size_reached: f64,
}

rt::derives!(StressScavengeObserver, base: AllocationObserver);

impl StressScavengeObserver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StressScavengeObserverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressScavengeObserverVtable {
    pub destroy: unsafe fn(*mut StressScavengeObserver),
    pub delete: unsafe fn(*mut StressScavengeObserver),
    pub step: unsafe fn(*mut StressScavengeObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut StressScavengeObserver) -> isize,
}

pub static STRESS_SCAVENGE_OBSERVER_VTABLE: rt::Const<(rt::VTable<StressScavengeObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StressScavengeObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
        },
    },));

impl StressScavengeObserver {
    /// TODO(majeski): meaningful step_size
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        *self.p().cast::<AllocationObserver>().m() = AllocationObserver::new(64);
        self.m().vptr = Ptr::new(rt::table!(STRESS_SCAVENGE_OBSERVER_VTABLE));
        self.m().heap = heap;
        self.m().has_requested_gc = false;
        self.m().max_new_space_size_reached = 0.0;
        self.m().limit_percentage = self.next_limit(0);
        if V8_FLAGS.trace_stress_scavenge.to_value() && !V8_FLAGS.fuzzer_gc_analysis.to_value() {
            self.heap
                .isolate()
                .print_with_timestamp(c"[StressScavenge] %d%% is the new limit\n".p(), rt::va!(self.limit_percentage));
        }
    }

    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        if self.has_requested_gc || self.heap.new_space().capacity() == 0 {
            return;
        }
        let current_percent: f64 = rt::min(
            self.heap.new_space().size() as f64 * 100.0 / self.heap.new_space().total_capacity() as f64,
            100.0f64,
        );
        if V8_FLAGS.trace_stress_scavenge.to_value() {
            self.heap.isolate().print_with_timestamp(
                c"[Scavenge] %.2lf%% of the new space capacity reached\n".p(),
                rt::va!(current_percent),
            );
        }
        if V8_FLAGS.fuzzer_gc_analysis.to_value() {
            self.m().max_new_space_size_reached = rt::max(self.max_new_space_size_reached, current_percent);
            return;
        }
        if rt::f64_to_i32(current_percent) >= self.limit_percentage {
            if V8_FLAGS.trace_stress_scavenge.to_value() {
                self.heap.isolate().print_with_timestamp(c"[Scavenge] GC requested\n".p(), rt::va!());
            }
            self.m().has_requested_gc = true;
            self.heap.isolate().stack_guard().request_gc();
        }
    }

    pub unsafe fn has_requested_gc(&self) -> bool { self.has_requested_gc }

    pub unsafe fn requested_gc_done(&self) {
        let new_space_size = self.heap.new_space().size();
        let current_percent: f64 = if new_space_size != 0 {
            new_space_size as f64 * 100.0 / self.heap.new_space().total_capacity() as f64
        } else {
            0.0
        };
        self.m().limit_percentage = self.next_limit(rt::f64_to_i32(current_percent));
        if V8_FLAGS.trace_stress_scavenge.to_value() {
            self.heap.isolate().print_with_timestamp(
                c"[Scavenge] %.2lf%% of the new space capacity reached\n".p(),
                rt::va!(current_percent),
            );
            self.heap
                .isolate()
                .print_with_timestamp(c"[Scavenge] %d%% is the new limit\n".p(), rt::va!(self.limit_percentage));
        }
        self.m().has_requested_gc = false;
    }

    /// The maximum percent of the newspace capacity reached. This is tracked when
    /// specifying --fuzzer-gc-analysis.
    pub unsafe fn max_new_space_size_reached(&self) -> f64 { self.max_new_space_size_reached }

    pub unsafe fn next_limit(&self, min: i32) -> i32 {
        let max = V8_FLAGS.stress_scavenge.to_value() as i32;
        if min >= max {
            return max;
        }
        min.wrapping_add(self.heap.isolate().fuzzer_rng().next_int_with_max(max.wrapping_sub(min).wrapping_add(1)))
    }
}
