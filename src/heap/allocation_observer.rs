// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-observer.cc, src/heap/allocation-observer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__algorithm::find_if::find_if_40c0;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_6ff9;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_021d;
use crate::src::copies::lib::__vector::vector::vector_AllocationObserverCounter;
use crate::src::copies::lib::unordered_set::unordered_set_AllocationObserver_ptr;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;

impl AllocationCounter {
    pub unsafe fn AddAllocationObserver(this: *mut Self, observer: *mut AllocationObserver) {
        if (*this).step_in_progress_ {
            vector_AllocationObserverCounter::__Cr_push_back_AllocationObserverCounter_ref_eacfd(
                &raw mut (*this).pending_added_,
                &mut AllocationCounter_AllocationObserverCounter::new(observer, 0, 0),
            );
            return;
        }
        let step_size: isize = ((**(observer as *const *const AllocationObserver_vtable)).GetNextStepSize)(observer);
        let observer_next_counter: usize = (*this).current_counter_.wrapping_add(step_size as usize);
        vector_AllocationObserverCounter::__Cr_push_back_AllocationObserverCounter_ref_eacfd(
            &raw mut (*this).observers_,
            &mut AllocationCounter_AllocationObserverCounter::new(
                observer,
                (*this).current_counter_,
                observer_next_counter,
            ),
        );
        if vector_AllocationObserverCounter::size(&raw const (*this).observers_) == 1 {
            (*this).next_counter_ = observer_next_counter;
        } else {
            let missing_bytes: usize = (*this).next_counter_.wrapping_sub((*this).current_counter_);
            (*this).next_counter_ =
                (*this).current_counter_.wrapping_add((missing_bytes as isize).min(step_size) as usize);
        }
    }

    pub unsafe fn RemoveAllocationObserver(this: *mut Self, observer: *mut AllocationObserver) {
        let it = find_if_40c0(
            vector_AllocationObserverCounter::begin(&raw mut (*this).observers_),
            vector_AllocationObserverCounter::end(&raw mut (*this).observers_),
            AllocationCounter_RemoveAllocationObserver_Lambda { observer },
        );
        if (*this).step_in_progress_ {
            unordered_set_AllocationObserver_ptr::insert(&raw mut (*this).pending_removed_, &raw const observer);
            return;
        }
        vector_AllocationObserverCounter::erase(
            &raw mut (*this).observers_,
            __wrap_iter_021d::new_AllocationObserverCounter_ptr_0(it),
        );
        if vector_AllocationObserverCounter::empty(&raw const (*this).observers_) {
            (*this).next_counter_ = 0;
            (*this).current_counter_ = 0;
        } else {
            let mut step_size: usize = 0;
            for observer_counter in rt::each(
                vector_AllocationObserverCounter::begin(&raw mut (*this).observers_).__i_,
                vector_AllocationObserverCounter::end(&raw mut (*this).observers_).__i_,
            ) {
                let left_in_step: usize = (*observer_counter).next_counter_.wrapping_sub((*this).current_counter_);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            (*this).next_counter_ = (*this).current_counter_.wrapping_add(step_size);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCounter_RemoveAllocationObserver_Lambda {
    pub observer: *mut AllocationObserver,
}

impl AllocationCounter_RemoveAllocationObserver_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, aoc: *const AllocationCounter_AllocationObserverCounter) -> bool {
        (*aoc).observer_ == (*this).observer
    }
}

impl AllocationCounter {
    pub unsafe fn AdvanceAllocationObservers(this: *mut Self, allocated: usize) {
        if vector_AllocationObserverCounter::empty(&raw const (*this).observers_) {
            return;
        }
        (*this).current_counter_ = (*this).current_counter_.wrapping_add(allocated);
    }

    pub unsafe fn InvokeAllocationObservers(
        this: *mut Self,
        soon_object: usize,
        object_size: usize,
        aligned_object_size: usize,
    ) {
        if vector_AllocationObserverCounter::empty(&raw const (*this).observers_) {
            return;
        }
        let mut step_run: bool = false;
        (*this).step_in_progress_ = true;
        let mut step_size: usize = 0;
        for aoc in rt::each(
            vector_AllocationObserverCounter::begin(&raw mut (*this).observers_).__i_,
            vector_AllocationObserverCounter::end(&raw mut (*this).observers_).__i_,
        ) {
            if (*aoc).next_counter_.wrapping_sub((*this).current_counter_) <= aligned_object_size {
                ((**((*aoc).observer_ as *const *const AllocationObserver_vtable)).Step)(
                    (*aoc).observer_,
                    (*this).current_counter_.wrapping_sub((*aoc).prev_counter_) as i32,
                    soon_object,
                    object_size,
                );
                let observer_step_size = ((**((*aoc).observer_ as *const *const AllocationObserver_vtable))
                    .GetNextStepSize)((*aoc).observer_) as usize;
                (*aoc).prev_counter_ = (*this).current_counter_;
                (*aoc).next_counter_ =
                    (*this).current_counter_.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
                step_run = true;
            }
            let left_in_step: usize = (*aoc).next_counter_.wrapping_sub((*this).current_counter_);
            step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
        }
        rt::check!(step_run, V8_Fatal, c"step_run");
        // Now process newly added allocation observers.
        for aoc in rt::each(
            vector_AllocationObserverCounter::begin(&raw mut (*this).pending_added_).__i_,
            vector_AllocationObserverCounter::end(&raw mut (*this).pending_added_).__i_,
        ) {
            let observer_step_size =
                ((**((*aoc).observer_ as *const *const AllocationObserver_vtable)).GetNextStepSize)((*aoc).observer_)
                    as usize;
            (*aoc).prev_counter_ = (*this).current_counter_;
            (*aoc).next_counter_ =
                (*this).current_counter_.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
            step_size = step_size.min(aligned_object_size.wrapping_add(observer_step_size));
            vector_AllocationObserverCounter::__Cr_push_back_AllocationObserverCounter_ref_afaa0(
                &raw mut (*this).observers_,
                aoc,
            );
        }
        vector_AllocationObserverCounter::clear(&raw mut (*this).pending_added_);
        if !unordered_set_AllocationObserver_ptr::empty(&raw const (*this).pending_removed_) {
            vector_AllocationObserverCounter::erase___wrap_iter_021d(
                &raw mut (*this).observers_,
                __wrap_iter_021d::new_AllocationObserverCounter_ptr_0(remove_if_6ff9(
                    vector_AllocationObserverCounter::begin(&raw mut (*this).observers_),
                    vector_AllocationObserverCounter::end(&raw mut (*this).observers_),
                    AllocationCounter_InvokeAllocationObservers_Lambda { this_: this },
                )),
                __wrap_iter_021d::new_AllocationObserverCounter_ptr_0(vector_AllocationObserverCounter::end(
                    &raw mut (*this).observers_,
                )),
            );
            unordered_set_AllocationObserver_ptr::clear(&raw mut (*this).pending_removed_);
            // Some observers were removed, recalculate step size.
            step_size = 0;
            for aoc in rt::each(
                vector_AllocationObserverCounter::begin(&raw mut (*this).observers_).__i_,
                vector_AllocationObserverCounter::end(&raw mut (*this).observers_).__i_,
            ) {
                let left_in_step: usize = (*aoc).next_counter_.wrapping_sub((*this).current_counter_);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            if vector_AllocationObserverCounter::empty(&raw const (*this).observers_) {
                (*this).current_counter_ = 0;
                (*this).next_counter_ = 0;
                (*this).step_in_progress_ = false;
                return;
            }
        }
        (*this).next_counter_ = (*this).current_counter_.wrapping_add(step_size);
        (*this).step_in_progress_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCounter_InvokeAllocationObservers_Lambda {
    pub this_: *mut AllocationCounter,
}

impl AllocationCounter_InvokeAllocationObservers_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, aoc: *const AllocationCounter_AllocationObserverCounter) -> bool {
        unordered_set_AllocationObserver_ptr::count(
            &raw const (*(*this).this_).pending_removed_,
            &raw const (*aoc).observer_,
        ) != 0
    }
}

impl PauseAllocationObserversScope {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        HeapAllocator::PauseAllocationObservers(Heap::allocator(heap));
        (*(*this).heap_).pause_allocation_observers_depth_ =
            (*(*this).heap_).pause_allocation_observers_depth_.wrapping_add(1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).heap_).pause_allocation_observers_depth_ =
            (*(*this).heap_).pause_allocation_observers_depth_.wrapping_sub(1);
        HeapAllocator::ResumeAllocationObservers(Heap::allocator((*this).heap_));
    }
}

pub static AllocationObserver_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal18AllocationObserverE"));

// Observer for allocations that is aware of LAB-based allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserver_vtable {
    pub destroy: unsafe fn(*mut AllocationObserver),
    pub delete: unsafe fn(*mut AllocationObserver),
    pub Step: unsafe fn(*mut AllocationObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut AllocationObserver) -> isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserver {
    pub vptr: *const rt::Table,
    pub step_size_: isize,
}

pub static AllocationObserver_VTABLE: rt::Const<(rt::VTable<AllocationObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: AllocationObserver_TYPE_INFO.p(),
        slots: AllocationObserver_vtable {
            destroy: AllocationObserver::dtor,
            delete: |p0| unsafe {
                AllocationObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: |p0, p1, p2, p3| rt::pure_virtual(),
            GetNextStepSize: AllocationObserver::GetNextStepSize,
        },
    },));

impl AllocationObserver {
    pub const kNotUsingFixedStepSize: isize = -1;

    #[inline]
    pub unsafe fn new(step_size: isize) -> Self {
        Self { vptr: &raw const AllocationObserver_VTABLE.0.0.slots as *const rt::Table, step_size_: step_size }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // Subclasses can override this method to make step size dynamic.
    #[inline]
    pub unsafe fn GetNextStepSize(this: *mut Self) -> isize { (*this).step_size_ }
}

// A global allocation counter observers can be added to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCounter {
    pub observers_: vector_AllocationObserverCounter,
    pub pending_added_: vector_AllocationObserverCounter,
    pub pending_removed_: unordered_set_AllocationObserver_ptr,
    pub current_counter_: usize,
    pub next_counter_: usize,
    pub step_in_progress_: bool,
}

impl rt::Destroy for AllocationCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationCounter) { AllocationCounter::dtor(this) }
}

impl AllocationCounter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_AllocationObserver_ptr::dtor(&raw mut (*this).pending_removed_);
        vector_AllocationObserverCounter::dtor(&raw mut (*this).pending_added_);
        vector_AllocationObserverCounter::dtor(&raw mut (*this).observers_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            observers_: vector_AllocationObserverCounter::new(),
            pending_added_: vector_AllocationObserverCounter::new(),
            pending_removed_: unordered_set_AllocationObserver_ptr::new(),
            current_counter_: 0,
            next_counter_: 0,
            step_in_progress_: false,
        }
    }

    #[inline]
    pub unsafe fn IsStepInProgress(this: *const Self) -> bool { (*this).step_in_progress_ }

    #[inline]
    pub unsafe fn NextBytes(this: *const Self) -> usize {
        if vector_AllocationObserverCounter::empty(&raw const (*this).observers_) {
            return usize::MAX;
        }
        (*this).next_counter_.wrapping_sub((*this).current_counter_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCounter_AllocationObserverCounter {
    pub observer_: *mut AllocationObserver,
    pub prev_counter_: usize,
    pub next_counter_: usize,
}

impl AllocationCounter_AllocationObserverCounter {
    #[inline]
    pub unsafe fn new(observer: *mut AllocationObserver, prev_counter: usize, next_counter: usize) -> Self {
        Self { observer_: observer, prev_counter_: prev_counter, next_counter_: next_counter }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseAllocationObserversScope {
    pub heap_: *mut Heap,
}

impl rt::Destroy for PauseAllocationObserversScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseAllocationObserversScope) { PauseAllocationObserversScope::dtor(this) }
}
