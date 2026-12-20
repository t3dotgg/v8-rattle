// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/stress-scavenge-observer.cc, src/heap/stress-scavenge-observer.h

use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::heap::Heap;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable};

impl StressScavengeObserver {
    /// TODO(majeski): meaningful step_size
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(64);
        (*this).base.vptr = &raw const StressScavengeObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).has_requested_gc_ = false;
        (*this).max_new_space_size_reached_ = 0.0;
        (*this).limit_percentage_ = Self::NextLimit(this, 0);
        if (*v8_flags.p()).trace_stress_scavenge.to_bool() && !(*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"[StressScavenge] %d%% is the new limit\n".as_ptr(),
                rt::va!((*this).limit_percentage_),
            );
        }
    }

    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        if (*this).has_requested_gc_ || {
            let this_1 = Heap::new_space((*this).heap_) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).Capacity)(this_1)
        } == 0
        {
            return;
        }
        let this_2 = Heap::new_space((*this).heap_) as *const BaseSpace;
        let current_percent: f64 = rt::min(
            ((**(this_2 as *const *const BaseSpace_vtable)).Size)(this_2) as f64 * 100.0 / {
                let this_3 = Heap::new_space((*this).heap_) as *const NewSpace;
                ((**(this_3 as *const *const NewSpace_vtable)).TotalCapacity)(this_3)
            } as f64,
            100.0f64,
        );
        if (*v8_flags.p()).trace_stress_scavenge.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"[Scavenge] %.2lf%% of the new space capacity reached\n".as_ptr(),
                rt::va!(current_percent),
            );
        }
        if (*v8_flags.p()).fuzzer_gc_analysis.to_bool() {
            (*this).max_new_space_size_reached_ = rt::max((*this).max_new_space_size_reached_, current_percent);
            return;
        }
        if rt::f64_to_i32(current_percent) >= (*this).limit_percentage_ {
            if (*v8_flags.p()).trace_stress_scavenge.to_bool() {
                Isolate::PrintWithTimestamp(
                    Heap::isolate((*this).heap_),
                    c"[Scavenge] GC requested\n".as_ptr(),
                    rt::va!(),
                );
            }
            (*this).has_requested_gc_ = true;
            StackGuard::RequestGC(Isolate::stack_guard(Heap::isolate((*this).heap_)));
        }
    }

    pub unsafe fn HasRequestedGC(this: *const Self) -> bool { (*this).has_requested_gc_ }

    pub unsafe fn RequestedGCDone(this: *mut Self) {
        let this_1 = Heap::new_space((*this).heap_) as *const BaseSpace;
        let new_space_size: usize = ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1);
        let current_percent: f64 = if new_space_size != 0 {
            new_space_size as f64 * 100.0 / {
                let this_2 = Heap::new_space((*this).heap_) as *const NewSpace;
                ((**(this_2 as *const *const NewSpace_vtable)).TotalCapacity)(this_2)
            } as f64
        } else {
            0.0
        };
        (*this).limit_percentage_ = Self::NextLimit(this, rt::f64_to_i32(current_percent));
        if (*v8_flags.p()).trace_stress_scavenge.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"[Scavenge] %.2lf%% of the new space capacity reached\n".as_ptr(),
                rt::va!(current_percent),
            );
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"[Scavenge] %d%% is the new limit\n".as_ptr(),
                rt::va!((*this).limit_percentage_),
            );
        }
        (*this).has_requested_gc_ = false;
    }

    /// The maximum percent of the newspace capacity reached. This is tracked when
    /// specifying --fuzzer-gc-analysis.
    pub unsafe fn MaxNewSpaceSizeReached(this: *const Self) -> f64 { (*this).max_new_space_size_reached_ }

    pub unsafe fn NextLimit(this: *mut Self, min: i32) -> i32 {
        let max = (*v8_flags.p()).stress_scavenge.to_u32() as i32;
        if min >= max {
            return max;
        }
        min.wrapping_add(RandomNumberGenerator::NextInt_i32(
            Isolate::fuzzer_rng(Heap::isolate((*this).heap_)),
            max.wrapping_sub(min).wrapping_add(1),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressScavengeObserver {
    pub base: AllocationObserver,
    pub heap_: *mut Heap,
    pub limit_percentage_: i32,
    pub has_requested_gc_: bool,
    pub max_new_space_size_reached_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressScavengeObserver_vtable {
    pub destroy: unsafe fn(*mut StressScavengeObserver),
    pub delete: unsafe fn(*mut StressScavengeObserver),
    pub Step: unsafe fn(*mut StressScavengeObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut StressScavengeObserver) -> isize,
}

pub static StressScavengeObserver_VTABLE: rt::Const<(rt::VTable<StressScavengeObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StressScavengeObserver_vtable {
            destroy: StressScavengeObserver::dtor,
            delete: |p0| unsafe {
                StressScavengeObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: StressScavengeObserver::Step,
            GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
        },
    },));

impl StressScavengeObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }
}
