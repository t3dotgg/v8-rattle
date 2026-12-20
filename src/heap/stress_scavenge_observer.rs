// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/stress-scavenge-observer.cc, src/heap/stress-scavenge-observer.h

use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base_space::{BaseSpace, BaseSpaceVtable};
use crate::src::heap::heap::Heap;
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressScavengeObserver {
    pub base: AllocationObserver,
    pub heap: *mut Heap,
    pub limit_percentage: i32,
    pub has_requested_gc: bool,
    pub max_new_space_size_reached: f64,
}

impl StressScavengeObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }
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
        type_info: std::ptr::null(),
        slots: StressScavengeObserverVtable {
            destroy: StressScavengeObserver::destroy,
            delete: |p0| unsafe {
                StressScavengeObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: StressScavengeObserver::step,
            get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
        },
    },));

impl StressScavengeObserver {
    /// TODO(majeski): meaningful step_size
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(64);
        (*this).base.vptr = &raw const STRESS_SCAVENGE_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).has_requested_gc = false;
        (*this).max_new_space_size_reached = 0.0;
        (*this).limit_percentage = Self::next_limit(this, 0);
        if (*V8_FLAGS.p()).trace_stress_scavenge.to_bool() && !(*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"[StressScavenge] %d%% is the new limit\n".as_ptr(),
                rt::va!((*this).limit_percentage),
            );
        }
    }

    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        if (*this).has_requested_gc || {
            let object = Heap::new_space((*this).heap) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).capacity)(object)
        } == 0
        {
            return;
        }
        let object = Heap::new_space((*this).heap) as *const BaseSpace;
        let current_percent: f64 = rt::min(
            ((**(object as *const *const BaseSpaceVtable)).size)(object) as f64 * 100.0 / {
                let object_2 = Heap::new_space((*this).heap) as *const NewSpace;
                ((**(object_2 as *const *const NewSpaceVtable)).total_capacity)(object_2)
            } as f64,
            100.0f64,
        );
        if (*V8_FLAGS.p()).trace_stress_scavenge.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"[Scavenge] %.2lf%% of the new space capacity reached\n".as_ptr(),
                rt::va!(current_percent),
            );
        }
        if (*V8_FLAGS.p()).fuzzer_gc_analysis.to_bool() {
            (*this).max_new_space_size_reached = rt::max((*this).max_new_space_size_reached, current_percent);
            return;
        }
        if rt::f64_to_i32(current_percent) >= (*this).limit_percentage {
            if (*V8_FLAGS.p()).trace_stress_scavenge.to_bool() {
                Isolate::print_with_timestamp(
                    Heap::isolate((*this).heap),
                    c"[Scavenge] GC requested\n".as_ptr(),
                    rt::va!(),
                );
            }
            (*this).has_requested_gc = true;
            StackGuard::request_gc(Isolate::stack_guard(Heap::isolate((*this).heap)));
        }
    }

    pub unsafe fn has_requested_gc(this: *const Self) -> bool { (*this).has_requested_gc }

    pub unsafe fn requested_gc_done(this: *mut Self) {
        let object = Heap::new_space((*this).heap) as *const BaseSpace;
        let new_space_size: usize = ((**(object as *const *const BaseSpaceVtable)).size)(object);
        let current_percent: f64 = if new_space_size != 0 {
            new_space_size as f64 * 100.0 / {
                let object_2 = Heap::new_space((*this).heap) as *const NewSpace;
                ((**(object_2 as *const *const NewSpaceVtable)).total_capacity)(object_2)
            } as f64
        } else {
            0.0
        };
        (*this).limit_percentage = Self::next_limit(this, rt::f64_to_i32(current_percent));
        if (*V8_FLAGS.p()).trace_stress_scavenge.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"[Scavenge] %.2lf%% of the new space capacity reached\n".as_ptr(),
                rt::va!(current_percent),
            );
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"[Scavenge] %d%% is the new limit\n".as_ptr(),
                rt::va!((*this).limit_percentage),
            );
        }
        (*this).has_requested_gc = false;
    }

    /// The maximum percent of the newspace capacity reached. This is tracked when
    /// specifying --fuzzer-gc-analysis.
    pub unsafe fn max_new_space_size_reached(this: *const Self) -> f64 { (*this).max_new_space_size_reached }

    pub unsafe fn next_limit(this: *mut Self, min: i32) -> i32 {
        let max = (*V8_FLAGS.p()).stress_scavenge.to_u32() as i32;
        if min >= max {
            return max;
        }
        min.wrapping_add(RandomNumberGenerator::next_int_with_max(
            Isolate::fuzzer_rng(Heap::isolate((*this).heap)),
            max.wrapping_sub(min).wrapping_add(1),
        ))
    }
}
