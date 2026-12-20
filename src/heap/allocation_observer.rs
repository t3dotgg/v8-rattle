// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-observer.cc, src/heap/allocation-observer.h

use crate::include::v8_maybe::{Destroy, New};
use crate::lib::algorithm::find_if_allocation_observer_counter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{Delete, allocator};
use crate::lib::unordered_set::UnorderedSetAllocationObserver;
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::copies::lib::algorithm::remove_if_allocation_observer_counter;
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
    pub unsafe fn new(step_size: isize) -> Self { Self { vptr: rt::table!(ALLOCATION_OBSERVER_VTABLE), step_size } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AllocationObserverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Called when at least `step_size` bytes have been allocated. `soon_object`
    /// points to the uninitialized memory that has just been allocated and is the
    /// result for a request of `size` bytes.
    ///
    /// Some caveats:
    /// 1. `soon_object` will be nullptr in cases zwhere the allocation returns a
    ///    filler object, which is e.g. needed at page boundaries.
    /// 2. `soon_object`  may actually be the first object in an
    ///    allocation-folding group. In such a case size is the size of the group
    ///    rather than the first object.
    /// 3. `size` is the requested size at the time of allocation. Right-trimming
    ///    may change the object size dynamically.
    #[inline(always)]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        ((**(this as *const *const AllocationObserverVtable)).step)(this, bytes_allocated, soon_object, size)
    }

    #[inline(always)]
    pub unsafe fn dyn_get_next_step_size(this: *mut Self) -> isize {
        ((**(this as *const *const AllocationObserverVtable)).get_next_step_size)(this)
    }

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

rt::forward!(AllocationObserver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// A global allocation counter observers can be added to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCounter {
    pub observers: vector<AllocationObserverCounter, allocator<AllocationObserverCounter>>,
    pub pending_added: vector<AllocationObserverCounter, allocator<AllocationObserverCounter>>,
    pub pending_removed: UnorderedSetAllocationObserver,
    pub current_counter: usize,
    pub next_counter: usize,
    pub step_in_progress: bool,
}

impl AllocationCounter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetAllocationObserver::destroy(&raw mut (*this).pending_removed);
        vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::destroy(
            &raw mut (*this).pending_added,
        );
        vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::destroy(&raw mut (*this).observers);
    }
}

rt::forward!(AllocationCounter as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
            observers: vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::new(),
            pending_added: vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::new(),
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
        if vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::empty(
            &raw const (*this).observers,
        ) {
            return usize::MAX;
        }
        (*this).next_counter.wrapping_sub((*this).current_counter)
    }
}

impl rt::Destroy for AllocationCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationCounter) { AllocationCounter::destroy(this) }
}

rt::forward!(AllocationCounter as New: new() -> Self = Self::new);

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
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::push_back_move_4(
                &raw mut (*this).pending_added,
                &mut AllocationObserverCounter::new(observer, 0, 0),
            );
            return;
        }
        let step_size = AllocationObserver::dyn_get_next_step_size(observer);
        let observer_next_counter = (*this).current_counter.wrapping_add(step_size as usize);
        vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::push_back_move_4(
            &raw mut (*this).observers,
            &mut AllocationObserverCounter::new(observer, (*this).current_counter, observer_next_counter),
        );
        if vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::size(&raw const (*this).observers)
            == 1
        {
            (*this).next_counter = observer_next_counter;
        } else {
            let missing_bytes = (*this).next_counter.wrapping_sub((*this).current_counter);
            (*this).next_counter =
                (*this).current_counter.wrapping_add((missing_bytes as isize).min(step_size) as usize);
        }
    }

    pub unsafe fn remove_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        let it = find_if_allocation_observer_counter(
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::begin_mut(
                &raw mut (*this).observers,
            ),
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::end_mut(
                &raw mut (*this).observers,
            ),
            move |aoc: *const AllocationObserverCounter| (*aoc).observer == observer,
        );
        if (*this).step_in_progress {
            UnorderedSetAllocationObserver::insert_copy(&raw mut (*this).pending_removed, &raw const observer);
            return;
        }
        vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::erase_ptr(
            &raw mut (*this).observers,
            __wrap_iter::<*const AllocationObserverCounter>::from_ptr(it),
        );
        if vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::empty(
            &raw const (*this).observers,
        ) {
            (*this).next_counter = 0;
            (*this).current_counter = 0;
        } else {
            let mut step_size: usize = 0;
            for observer_counter in rt::each(
                vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::begin_mut(
                    &raw mut (*this).observers,
                )
                .__i,
                vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::end_mut(
                    &raw mut (*this).observers,
                )
                .__i,
            ) {
                let left_in_step = (*observer_counter).next_counter.wrapping_sub((*this).current_counter);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            (*this).next_counter = (*this).current_counter.wrapping_add(step_size);
        }
    }

    pub unsafe fn advance_allocation_observers(this: *mut Self, allocated: usize) {
        if vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::empty(
            &raw const (*this).observers,
        ) {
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
        if vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::empty(
            &raw const (*this).observers,
        ) {
            return;
        }
        let mut step_run = false;
        (*this).step_in_progress = true;
        let mut step_size: usize = 0;
        for aoc in rt::each(
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::begin_mut(
                &raw mut (*this).observers,
            )
            .__i,
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::end_mut(
                &raw mut (*this).observers,
            )
            .__i,
        ) {
            if (*aoc).next_counter.wrapping_sub((*this).current_counter) <= aligned_object_size {
                AllocationObserver::step(
                    (*aoc).observer,
                    (*this).current_counter.wrapping_sub((*aoc).prev_counter) as i32,
                    soon_object,
                    object_size,
                );
                let observer_step_size = AllocationObserver::dyn_get_next_step_size((*aoc).observer) as usize;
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
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::begin_mut(
                &raw mut (*this).pending_added,
            )
            .__i,
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::end_mut(
                &raw mut (*this).pending_added,
            )
            .__i,
        ) {
            let observer_step_size = AllocationObserver::dyn_get_next_step_size((*aoc).observer) as usize;
            (*aoc).prev_counter = (*this).current_counter;
            (*aoc).next_counter =
                (*this).current_counter.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
            step_size = step_size.min(aligned_object_size.wrapping_add(observer_step_size));
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::push_back_copy_6(
                &raw mut (*this).observers,
                aoc,
            );
        }
        vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::clear(
            &raw mut (*this).pending_added,
        );
        if !UnorderedSetAllocationObserver::empty(&raw const (*this).pending_removed) {
            vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::erase_wrap_iter(
                &raw mut (*this).observers,
                __wrap_iter::<*const AllocationObserverCounter>::from_ptr(remove_if_allocation_observer_counter(
                    vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::begin_mut(
                        &raw mut (*this).observers,
                    ),
                    vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::end_mut(
                        &raw mut (*this).observers,
                    ),
                    move |aoc: *const AllocationObserverCounter| {
                        UnorderedSetAllocationObserver::count(
                            &raw const (*this).pending_removed,
                            &raw const (*aoc).observer,
                        ) != 0
                    },
                )),
                __wrap_iter::<*const AllocationObserverCounter>::from_ptr(vector::<
                    AllocationObserverCounter,
                    allocator<AllocationObserverCounter>,
                >::end_mut(
                    &raw mut (*this).observers
                )),
            );
            UnorderedSetAllocationObserver::clear_2(&raw mut (*this).pending_removed);
            // Some observers were removed, recalculate step size.
            step_size = 0;
            for aoc in rt::each(
                vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::begin_mut(
                    &raw mut (*this).observers,
                )
                .__i,
                vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::end_mut(
                    &raw mut (*this).observers,
                )
                .__i,
            ) {
                let left_in_step = (*aoc).next_counter.wrapping_sub((*this).current_counter);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            if vector::<AllocationObserverCounter, allocator<AllocationObserverCounter>>::empty(
                &raw const (*this).observers,
            ) {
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
