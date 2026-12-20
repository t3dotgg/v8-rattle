// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-observer.cc, src/heap/allocation-observer.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::core_::builder::Call;
use crate::experimental::redline::fast::scope::New;
use crate::lib::algorithm::{find_if_ptr___wrap_iter_3, remove_if_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::unordered_set::UnorderedSetAllocationObserver;
use crate::lib::vector::VectorAllocationObserverCounter;
use crate::src::base::logging::check;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;

/// Observer for allocations that is aware of LAB-based allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserver {
    pub vptr: *const rt::Table,
    pub step_size: isize,
}

impl AllocationObserver {
    pub const NOT_USING_FIXED_STEP_SIZE: isize = -1;

    #[inline]
    pub unsafe fn new(step_size: isize) -> Self {
        Self { vptr: &raw const ALLOCATION_OBSERVER_VTABLE.0.0.slots as *const rt::Table, step_size }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Subclasses can override this method to make step size dynamic.
    #[inline]
    pub unsafe fn get_next_step_size(this: *mut Self) -> isize { (*this).step_size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverVtable {
    pub destroy: unsafe fn(*mut AllocationObserver),
    pub delete: unsafe fn(*mut AllocationObserver),
    pub step: unsafe fn(*mut AllocationObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut AllocationObserver) -> isize,
}

pub static ALLOCATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<AllocationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationObserverVtable {
            destroy: AllocationObserver::destroy,
            delete: |p0| unsafe {
                AllocationObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: |p0, p1, p2, p3| rt::pure_virtual(),
            get_next_step_size: AllocationObserver::get_next_step_size,
        },
    },));

/// A global allocation counter observers can be added to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCounter {
    pub observers: VectorAllocationObserverCounter,
    pub pending_added: VectorAllocationObserverCounter,
    pub pending_removed: UnorderedSetAllocationObserver,
    pub current_counter: usize,
    pub next_counter: usize,
    pub step_in_progress: bool,
}

impl AllocationCounter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetAllocationObserver::destroy(&raw mut (*this).pending_removed);
        VectorAllocationObserverCounter::destroy(&raw mut (*this).pending_added);
        VectorAllocationObserverCounter::destroy(&raw mut (*this).observers);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for AllocationCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AllocationCounter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverCounter {
    pub observer: *mut AllocationObserver,
    pub prev_counter: usize,
    pub next_counter: usize,
}

impl AllocationObserverCounter {
    #[inline]
    pub unsafe fn new(observer: *mut AllocationObserver, prev_counter: usize, next_counter: usize) -> Self {
        Self { observer, prev_counter, next_counter }
    }
}

impl AllocationCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            observers: VectorAllocationObserverCounter::new(),
            pending_added: VectorAllocationObserverCounter::new(),
            pending_removed: UnorderedSetAllocationObserver::new(),
            current_counter: 0,
            next_counter: 0,
            step_in_progress: false,
        }
    }

    #[inline]
    pub unsafe fn is_step_in_progress(this: *const Self) -> bool { (*this).step_in_progress }

    #[inline]
    pub unsafe fn next_bytes(this: *const Self) -> usize {
        if VectorAllocationObserverCounter::empty(&raw const (*this).observers) {
            return usize::MAX;
        }
        (*this).next_counter.wrapping_sub((*this).current_counter)
    }
}

impl rt::Destroy for AllocationCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationCounter) { AllocationCounter::destroy(this) }
}

impl New for AllocationCounter {
    #[inline(always)]
    unsafe fn new() -> Self { AllocationCounter::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseAllocationObserversScope {
    pub heap: *mut Heap,
}

impl rt::Destroy for PauseAllocationObserversScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseAllocationObserversScope) { PauseAllocationObserversScope::destroy(this) }
}

impl AllocationCounter {
    pub unsafe fn add_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        if (*this).step_in_progress {
            VectorAllocationObserverCounter::push_back_move_move_2(
                &raw mut (*this).pending_added,
                &mut AllocationObserverCounter::new(observer, 0, 0),
            );
            return;
        }
        let step_size: isize = ((**(observer as *const *const AllocationObserverVtable)).get_next_step_size)(observer);
        let observer_next_counter = (*this).current_counter.wrapping_add(step_size as usize);
        VectorAllocationObserverCounter::push_back_move_move_2(
            &raw mut (*this).observers,
            &mut AllocationObserverCounter::new(observer, (*this).current_counter, observer_next_counter),
        );
        if VectorAllocationObserverCounter::size(&raw const (*this).observers) == 1 {
            (*this).next_counter = observer_next_counter;
        } else {
            let missing_bytes = (*this).next_counter.wrapping_sub((*this).current_counter);
            (*this).next_counter =
                (*this).current_counter.wrapping_add((missing_bytes as isize).min(step_size) as usize);
        }
    }

    pub unsafe fn remove_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        let it = find_if_ptr___wrap_iter_3::<AllocationObserverCounter, RemoveAllocationObserverClosure>(
            VectorAllocationObserverCounter::begin(&raw mut (*this).observers),
            VectorAllocationObserverCounter::end(&raw mut (*this).observers),
            RemoveAllocationObserverClosure { observer },
        );
        if (*this).step_in_progress {
            UnorderedSetAllocationObserver::insert_x(&raw mut (*this).pending_removed, &raw const observer);
            return;
        }
        VectorAllocationObserverCounter::erase_ptr___wrap_iter(
            &raw mut (*this).observers,
            __wrap_iter::<*const AllocationObserverCounter>::from_ptr(it),
        );
        if VectorAllocationObserverCounter::empty(&raw const (*this).observers) {
            (*this).next_counter = 0;
            (*this).current_counter = 0;
        } else {
            let mut step_size: usize = 0;
            for observer_counter in rt::each(
                VectorAllocationObserverCounter::begin(&raw mut (*this).observers).__i,
                VectorAllocationObserverCounter::end(&raw mut (*this).observers).__i,
            ) {
                let left_in_step = (*observer_counter).next_counter.wrapping_sub((*this).current_counter);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            (*this).next_counter = (*this).current_counter.wrapping_add(step_size);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveAllocationObserverClosure {
    pub observer: *mut AllocationObserver,
}

impl RemoveAllocationObserverClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, aoc: *const AllocationObserverCounter) -> bool {
        (*aoc).observer == (*this).observer
    }
}

impl Call<AllocationObserverCounter> for RemoveAllocationObserverClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, aoc: *const AllocationObserverCounter) -> bool {
        RemoveAllocationObserverClosure::call(this, aoc)
    }
}

impl AllocationCounter {
    pub unsafe fn advance_allocation_observers(this: *mut Self, allocated: usize) {
        if VectorAllocationObserverCounter::empty(&raw const (*this).observers) {
            return;
        }
        (*this).current_counter = (*this).current_counter.wrapping_add(allocated);
    }

    pub unsafe fn invoke_allocation_observers(
        this: *mut Self,
        soon_object: usize,
        object_size: usize,
        aligned_object_size: usize,
    ) {
        if VectorAllocationObserverCounter::empty(&raw const (*this).observers) {
            return;
        }
        let mut step_run = false;
        (*this).step_in_progress = true;
        let mut step_size: usize = 0;
        for aoc in rt::each(
            VectorAllocationObserverCounter::begin(&raw mut (*this).observers).__i,
            VectorAllocationObserverCounter::end(&raw mut (*this).observers).__i,
        ) {
            if (*aoc).next_counter.wrapping_sub((*this).current_counter) <= aligned_object_size {
                ((**((*aoc).observer as *const *const AllocationObserverVtable)).step)(
                    (*aoc).observer,
                    (*this).current_counter.wrapping_sub((*aoc).prev_counter) as i32,
                    soon_object,
                    object_size,
                );
                let observer_step_size = ((**((*aoc).observer as *const *const AllocationObserverVtable))
                    .get_next_step_size)((*aoc).observer) as usize;
                (*aoc).prev_counter = (*this).current_counter;
                (*aoc).next_counter =
                    (*this).current_counter.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
                step_run = true;
            }
            let left_in_step = (*aoc).next_counter.wrapping_sub((*this).current_counter);
            step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
        }
        check!(step_run, c"step_run");
        // Now process newly added allocation observers.
        for aoc in rt::each(
            VectorAllocationObserverCounter::begin(&raw mut (*this).pending_added).__i,
            VectorAllocationObserverCounter::end(&raw mut (*this).pending_added).__i,
        ) {
            let observer_step_size = ((**((*aoc).observer as *const *const AllocationObserverVtable))
                .get_next_step_size)((*aoc).observer) as usize;
            (*aoc).prev_counter = (*this).current_counter;
            (*aoc).next_counter =
                (*this).current_counter.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
            step_size = step_size.min(aligned_object_size.wrapping_add(observer_step_size));
            VectorAllocationObserverCounter::push_back_5(&raw mut (*this).observers, aoc);
        }
        VectorAllocationObserverCounter::clear(&raw mut (*this).pending_added);
        if !UnorderedSetAllocationObserver::empty(&raw const (*this).pending_removed) {
            VectorAllocationObserverCounter::erase_wrap_iter(
                &raw mut (*this).observers,
                __wrap_iter::<*const AllocationObserverCounter>::from_ptr(remove_if_2::<
                    AllocationObserverCounter,
                    InvokeAllocationObserversClosure,
                >(
                    VectorAllocationObserverCounter::begin(&raw mut (*this).observers),
                    VectorAllocationObserverCounter::end(&raw mut (*this).observers),
                    InvokeAllocationObserversClosure { this_: this },
                )),
                __wrap_iter::<*const AllocationObserverCounter>::from_ptr(VectorAllocationObserverCounter::end(
                    &raw mut (*this).observers,
                )),
            );
            UnorderedSetAllocationObserver::clear_2(&raw mut (*this).pending_removed);
            // Some observers were removed, recalculate step size.
            step_size = 0;
            for aoc in rt::each(
                VectorAllocationObserverCounter::begin(&raw mut (*this).observers).__i,
                VectorAllocationObserverCounter::end(&raw mut (*this).observers).__i,
            ) {
                let left_in_step = (*aoc).next_counter.wrapping_sub((*this).current_counter);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            if VectorAllocationObserverCounter::empty(&raw const (*this).observers) {
                (*this).current_counter = 0;
                (*this).next_counter = 0;
                (*this).step_in_progress = false;
                return;
            }
        }
        (*this).next_counter = (*this).current_counter.wrapping_add(step_size);
        (*this).step_in_progress = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeAllocationObserversClosure {
    pub this_: *mut AllocationCounter,
}

impl InvokeAllocationObserversClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, aoc: *const AllocationObserverCounter) -> bool {
        UnorderedSetAllocationObserver::count(&raw const (*(*this).this_).pending_removed, &raw const (*aoc).observer)
            != 0
    }
}

impl Call<AllocationObserverCounter> for InvokeAllocationObserversClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, aoc: *const AllocationObserverCounter) -> bool {
        InvokeAllocationObserversClosure::call(this, aoc)
    }
}

impl PauseAllocationObserversScope {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        HeapAllocator::pause_allocation_observers(Heap::allocator(heap));
        (*(*this).heap).pause_allocation_observers_depth =
            (*(*this).heap).pause_allocation_observers_depth.wrapping_add(1);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).heap).pause_allocation_observers_depth =
            (*(*this).heap).pause_allocation_observers_depth.wrapping_sub(1);
        HeapAllocator::resume_allocation_observers(Heap::allocator((*this).heap));
    }
}
