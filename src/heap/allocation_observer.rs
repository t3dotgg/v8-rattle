// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-observer.cc, src/heap/allocation-observer.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::algorithm::{find_if_wrap_iter_wrap_iter, remove_if_wrap_iter};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::unordered_set::UnorderedSetAllocationObserver;
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::heap::heap::Heap;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::HeapState};

/// Observer for allocations that is aware of LAB-based allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserver {
    pub vptr: Ptr<rt::Table>,
    pub step_size: isize,
}

impl AllocationObserver {
    pub const NOT_USING_FIXED_STEP_SIZE: isize = -1;

    #[inline]
    pub unsafe fn new(step_size: isize) -> Self {
        Self { vptr: Ptr::new(rt::table!(ALLOCATION_OBSERVER_VTABLE)), step_size }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AllocationObserverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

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
    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        ((*self.p().cast::<Ptr<AllocationObserverVtable>>()).step)(self.p().raw(), bytes_allocated, soon_object, size)
    }

    #[inline(always)]
    pub unsafe fn dyn_get_next_step_size(&self) -> isize {
        ((*self.p().cast::<Ptr<AllocationObserverVtable>>()).get_next_step_size)(self.p().raw())
    }

    /// Subclasses can override this method to make step size dynamic.
    #[inline]
    // DCHECK_NE(NOT_USING_FIXED_STEP_SIZE, step_size);
    pub unsafe fn get_next_step_size(&self) -> isize { self.step_size }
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
        type_info: ptr::null(),
        slots: AllocationObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| rt::pure_virtual(),
            get_next_step_size: |p0| unsafe { (*p0).get_next_step_size() },
        },
    },));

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
    pub unsafe fn destroy(&self) {
        self.pending_removed.destroy();
        self.pending_added.destroy();
        self.observers.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverCounter {
    pub observer: Ptr<AllocationObserver>,
    pub prev_counter: usize,
    pub next_counter: usize,
}

impl AllocationObserverCounter {
    #[inline]
    pub unsafe fn new(observer: Ptr<AllocationObserver>, prev_counter: usize, next_counter: usize) -> Self {
        Self { observer, prev_counter, next_counter }
    }
}

impl AllocationCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            observers: vector::new(),
            pending_added: vector::new(),
            pending_removed: UnorderedSetAllocationObserver::new(),
            current_counter: 0,
            next_counter: 0,
            step_in_progress: false,
        }
    }

    #[inline]
    pub unsafe fn is_step_in_progress(&self) -> bool { self.step_in_progress }

    #[inline]
    pub unsafe fn next_bytes(&self) -> usize {
        if self.observers.empty() {
            return usize::MAX;
        }
        self.next_counter.wrapping_sub(self.current_counter)
    }
}

impl rt::Destroy for AllocationCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationCounter) { AllocationCounter::destroy(&*this) }
}

rt::forward!(AllocationCounter as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseAllocationObserversScope {
    pub heap: Ptr<Heap>,
}

impl rt::Destroy for PauseAllocationObserversScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseAllocationObserversScope) { PauseAllocationObserversScope::destroy(&*this) }
}

impl AllocationCounter {
    pub unsafe fn add_allocation_observer(&self, observer: Ptr<AllocationObserver>) {
        if self.step_in_progress {
            self.pending_added.push_back(Ptr::to(&mut AllocationObserverCounter::new(observer, 0, 0)));
            return;
        }
        let step_size = observer.dyn_get_next_step_size();
        let observer_next_counter = self.current_counter.wrapping_add(step_size as usize);
        self.observers.push_back(Ptr::to(&mut AllocationObserverCounter::new(
            observer,
            self.current_counter,
            observer_next_counter,
        )));
        if self.observers.size() == 1 {
            rt::dcheck!(self.current_counter == self.next_counter);
            self.m().next_counter = observer_next_counter;
        } else {
            let missing_bytes = self.next_counter.wrapping_sub(self.current_counter);
            self.m().next_counter = self.current_counter.wrapping_add((missing_bytes as isize).min(step_size) as usize);
        }
    }

    pub unsafe fn remove_allocation_observer(&self, observer: Ptr<AllocationObserver>) {
        let it = find_if_wrap_iter_wrap_iter(
            self.observers.begin_mut(),
            self.observers.end_mut(),
            move |aoc: Ptr<AllocationObserverCounter>| aoc.observer == observer,
        );
        // DCHECK_NE(observers.end(), it);
        if self.step_in_progress {
            // DCHECK_EQ(pending_removed.count(observer), 0);
            self.pending_removed.insert_copy(observer.p());
            return;
        }
        self.observers.erase_ptr(__wrap_iter::from_ptr(it));
        if self.observers.empty() {
            self.m().next_counter = 0;
            self.m().current_counter = 0;
        } else {
            let mut step_size: usize = 0;
            for observer_counter in rt::each(self.observers.begin_mut().__i, self.observers.end_mut().__i) {
                let left_in_step = observer_counter.next_counter.wrapping_sub(self.current_counter);
                rt::dcheck!(left_in_step > 0);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            self.m().next_counter = self.current_counter.wrapping_add(step_size);
        }
    }

    pub unsafe fn advance_allocation_observers(&self, allocated: usize) {
        if self.observers.empty() {
            return;
        }
        rt::dcheck!(!self.step_in_progress);
        rt::dcheck!(allocated < self.next_counter.wrapping_sub(self.current_counter));
        self.m().current_counter = self.current_counter.wrapping_add(allocated);
    }

    pub unsafe fn invoke_allocation_observers(
        &self,
        soon_object: usize,
        object_size: usize,
        aligned_object_size: usize,
    ) {
        if self.observers.empty() {
            return;
        }
        rt::dcheck!(!self.step_in_progress);
        rt::dcheck!(aligned_object_size >= self.next_counter.wrapping_sub(self.current_counter));
        rt::dcheck!(soon_object != 0);
        let mut step_run = false;
        self.m().step_in_progress = true;
        let mut step_size: usize = 0;
        // DCHECK(pending_added.empty());
        // DCHECK(pending_removed.empty());
        for aoc in rt::each(self.observers.begin_mut().__i, self.observers.end_mut().__i) {
            if aoc.next_counter.wrapping_sub(self.current_counter) <= aligned_object_size {
                aoc.observer.step(self.current_counter.wrapping_sub(aoc.prev_counter) as i32, soon_object, object_size);
                let observer_step_size = aoc.observer.dyn_get_next_step_size() as usize;
                aoc.m().prev_counter = self.current_counter;
                aoc.m().next_counter =
                    self.current_counter.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
                step_run = true;
            }
            let left_in_step = aoc.next_counter.wrapping_sub(self.current_counter);
            step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
        }
        check!(step_run, c"step_run");
        // Now process newly added allocation observers.
        for aoc in rt::each(self.pending_added.begin_mut().__i, self.pending_added.end_mut().__i) {
            rt::dcheck!(0 == aoc.next_counter);
            let observer_step_size = aoc.observer.dyn_get_next_step_size() as usize;
            aoc.m().prev_counter = self.current_counter;
            aoc.m().next_counter =
                self.current_counter.wrapping_add(aligned_object_size).wrapping_add(observer_step_size);
            rt::dcheck!(step_size != 0);
            step_size = step_size.min(aligned_object_size.wrapping_add(observer_step_size));
            self.observers.push_back_copy_3(aoc);
        }
        self.pending_added.clear();
        if !self.pending_removed.empty() {
            self.observers.erase_wrap_iter(
                __wrap_iter::from_ptr(remove_if_wrap_iter(
                    self.observers.begin_mut(),
                    self.observers.end_mut(),
                    move |aoc: Ptr<AllocationObserverCounter>| self.pending_removed.count(aoc.observer.p()) != 0,
                )),
                __wrap_iter::from_ptr(self.observers.end_mut()),
            );
            self.pending_removed.clear();
            // Some observers were removed, recalculate step size.
            step_size = 0;
            for aoc in rt::each(self.observers.begin_mut().__i, self.observers.end_mut().__i) {
                let left_in_step = aoc.next_counter.wrapping_sub(self.current_counter);
                step_size = if step_size != 0 { step_size.min(left_in_step) } else { left_in_step };
            }
            if self.observers.empty() {
                self.m().current_counter = 0;
                self.m().next_counter = 0;
                self.m().step_in_progress = false;
                return;
            }
        }
        self.m().next_counter = self.current_counter.wrapping_add(step_size);
        self.m().step_in_progress = false;
    }
}

impl PauseAllocationObserversScope {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        rt::dcheck!(matches!(heap.gc_state(), HeapState::NOT_IN_GC));
        heap.allocator().pause_allocation_observers();
        self.heap.m().pause_allocation_observers_depth = self.heap.pause_allocation_observers_depth.wrapping_add(1);
    }

    pub unsafe fn destroy(&self) {
        self.heap.m().pause_allocation_observers_depth = self.heap.pause_allocation_observers_depth.wrapping_sub(1);
        self.heap.allocator().resume_allocation_observers();
    }
}
