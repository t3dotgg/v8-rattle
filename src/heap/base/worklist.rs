// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.cc, src/heap/base/worklist.h

use std::marker::PhantomData;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::{CopyN, copy_n_u16};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::utility::{exchange, swap_mut};
use crate::src::base::logging::{OOMType, check, fatal_oom, v8_fatal};
use crate::src::base::platform::memory::{AllocationResult, free, malloc};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::platform::memory::allocate_at_least;
use crate::src::heap::scavenger::ScavengedObjectListEntry;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "testing")]
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentBase {
    pub capacity: u16,
    pub index: u16,
}

impl SegmentBase {
    #[inline]
    pub unsafe fn new(capacity: u16) -> Self { Self { capacity, index: 0 } }

    #[inline]
    pub unsafe fn size(self) -> usize { self.index as usize }

    #[inline]
    pub unsafe fn capacity(self) -> usize { self.capacity as usize }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.index == 0 }

    #[inline]
    pub unsafe fn is_full(self) -> bool { self.index == self.capacity }

    #[inline]
    pub unsafe fn clear(&self) { self.m().index = 0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorklistBase {
    pub _empty: u8,
}

impl WorklistBase {
    #[inline]
    pub unsafe fn predictable_order() -> bool { *PREDICTABLE_ORDER.p() }
}

/// A global worklist based on segments which allows for a thread-local
/// producer/consumer pattern with global work stealing.
///
/// - Entries in the worklist are of type `EntryType`.
/// - Segments have a capacity of at least `MinSegmentSize` but possibly more.
///
/// All methods on the worklist itself are safe for concurrent usage but only
/// consider published segments. Unpublished work in views using `Local` is not
/// visible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist<EntryType, const MIN_SEGMENT_SIZE: u16> {
    pub lock: Mutex,
    pub top: Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>,
    pub size: atomic<usize, __atomic_base<usize>>,
    pub _of: PhantomData<EntryType>,
}

#[cfg(feature = "testing")]
pub type TestWorklist = Worklist<Ptr<SomeObject>, 64>;

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> Worklist<EntryType, MIN_SEGMENT_SIZE> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.lock.construct();
        self.m().top = Ptr::null();
        self.m().size = atomic::<usize, __atomic_base<usize>>::from_value(0);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        check!(self.is_empty(), c"IsEmpty()");
        self.lock.destroy();
    }

    pub unsafe fn push(&self, segment: Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>) {
        // DCHECK(!segment->is_empty());
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        segment.set_next(self.top);
        self.m().top = segment;
        self.size.fetch_add(1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn pop(&self, segment: Ptr<Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        if self.top.is_null() {
            return false;
        }
        // DCHECK_LT(0U, size);
        self.size.fetch_sub(1, MEMORY_ORDER_RELAXED);
        *segment.m() = self.top;
        self.m().top = self.top.next();
        true
    }

    /// Returns true if the global worklist is empty and false otherwise. May be
    /// read concurrently for an approximation.
    pub unsafe fn is_empty(&self) -> bool { self.size() == 0 }

    /// Returns the number of segments in the global worklist. May be read
    /// concurrently for an approximation.
    pub unsafe fn size(&self) -> usize {
        // It is safe to read |size| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        self.size.load(MEMORY_ORDER_RELAXED)
    }

    /// Removes all segments from the worklist.
    pub unsafe fn clear(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        self.size.store(0, MEMORY_ORDER_RELAXED);
        let mut current = self.top;
        while !current.is_null() {
            let tmp = current;
            current = current.next();
            WorklistSegment::delete(tmp);
        }
        self.m().top = Ptr::null();
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> rt::Destroy for Worklist<EntryType, MIN_SEGMENT_SIZE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist<EntryType, MIN_SEGMENT_SIZE>) {
        Worklist::<EntryType, MIN_SEGMENT_SIZE>::destroy(&*this)
    }
}

impl Worklist<ScavengedObjectListEntry, 256> {
    pub unsafe fn push_raw(p0: *mut Self, p1: *mut WorklistSegment<ScavengedObjectListEntry, 256>) {
        (*p0).push(Ptr::new(p1))
    }
}

impl Worklist<Tagged<EphemeronHashTable>, 128> {
    /// Invokes `callback` on each item. Callback is of type `void(EntryType&)`.
    pub unsafe fn iterate(&self, callback: impl Fn(Tagged<EphemeronHashTable>) + Copy) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        let mut current = self.top;
        while !current.is_null() {
            current.iterate(callback);
            current = current.next();
        }
    }
}

impl<EntryType: Copy> Worklist<EntryType, 64> {
    /// Moves the segments from `other` into this worklist, leaving behind `other`
    /// as empty.
    pub unsafe fn merge(&self, other: Ptr<Self>) {
        let other_top: Ptr<WorklistSegment<EntryType, 64>>;
        let other_size: usize;
        {
            let _guard = rt::scoped(MutexGuard::new(other.lock.p()));
            if other.top.is_null() {
                return;
            }
            other_top = exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.top.p(), Ptr::to(&mut Ptr::null()));
            other_size = other.size.exchange(0, MEMORY_ORDER_RELAXED);
        }
        // It's safe to iterate through these segments because the top was
        // extracted from `other`.
        let mut end = other_top;
        while !end.next().is_null() {
            end = end.next();
        }
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        self.size.fetch_add(other_size, MEMORY_ORDER_RELAXED);
        end.set_next(self.top);
        self.m().top = other_top;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorklistSegment<EntryType, const MIN_SEGMENT_SIZE: u16> {
    pub base: SegmentBase,
    pub next: Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>,
    pub _of: PhantomData<EntryType>,
}

rt::derives!([EntryType: Copy, const MIN_SEGMENT_SIZE: u16] WorklistSegment<EntryType, MIN_SEGMENT_SIZE>, base: SegmentBase);

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> WorklistSegment<EntryType, MIN_SEGMENT_SIZE> {
    #[inline]
    pub unsafe fn create(min_segment_size: u16) -> Ptr<Self> {
        let wanted_bytes = Self::malloc_size_for_capacity(min_segment_size as usize);
        let mut result = AllocationResult::<Ptr<i8>>::new();
        if WorklistBase::predictable_order() {
            result.ptr = malloc(wanted_bytes).cast();
            result.count = wanted_bytes;
        } else {
            result = allocate_at_least(wanted_bytes);
        }
        if result.ptr.is_null() {
            fatal_oom(OOMType::Process, c"Worklist::Segment::Create".p());
        }
        rt::new_at(result.ptr.cast::<Self>(), Self::new(Self::capacity_for_malloc_size(result.count * size_of::<i8>())))
    }

    #[inline]
    pub unsafe fn delete(segment: Ptr<Self>) { free(segment.cast()); }

    #[inline]
    pub unsafe fn next(self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn set_next(&self, segment: Ptr<Self>) { self.m().next = segment; }

    #[inline]
    pub unsafe fn malloc_size_for_capacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<EntryType>().wrapping_mul(num_entries))
    }

    #[inline]
    pub unsafe fn capacity_for_malloc_size(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<EntryType>()
    }

    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next: Ptr::null(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn entry_mut(&self, index: usize) -> Ptr<EntryType> { self.p().add(1).cast::<EntryType>().add(index) }

    #[inline(always)]
    pub unsafe fn push(&self, e: EntryType) {
        // DCHECK(!is_full());
        *self
            .entry_mut({
                let v = self.index;
                self.m().index = v.wrapping_add(1);
                v
            } as usize)
            .m() = e;
    }

    #[inline(always)]
    pub unsafe fn pop(&self, e: Ptr<EntryType>) {
        // DCHECK(!is_empty());
        *e.m() = *self.entry_mut({
            self.m().index = self.index.wrapping_sub(1);
            self.index
        } as usize);
    }

    /// Moves the `count` entries that were pushed first to the empty `other`.
    pub unsafe fn move_oldest_to(&self, other: Ptr<Self>, count: u16)
    where
        Ptr<EntryType>: CopyN<Ptr<EntryType>, ()>,
    {
        // DCHECK(other->is_empty());
        // DCHECK_LE(count, index);
        // DCHECK_LE(count, other->capacity());
        copy_n_u16(self.entry_mut(0), count, other.entry_mut(0));
        other.m().index = count;
        self.m().index = self.index.wrapping_sub(count);
        copy_n_u16(self.entry_mut(count as usize), self.index, self.entry_mut(0));
    }
}

impl WorklistSegment<Tagged<EphemeronHashTable>, 128> {
    #[inline]
    pub unsafe fn entry(&self, index: usize) -> Ptr<Tagged<EphemeronHashTable>> {
        self.p().add(1).cast::<Tagged<EphemeronHashTable>>().add(index)
    }

    pub unsafe fn iterate(&self, callback: impl Fn(Tagged<EphemeronHashTable>) + Copy) {
        let mut i: usize = 0;
        while i < self.index as usize {
            callback(*self.entry(i));
            i += 1;
        }
    }
}

impl WorklistSegment<ScavengedObjectListEntry, 256> {
    #[inline(always)]
    pub unsafe fn push_scavenged_object_list_entry(&self, e: ScavengedObjectListEntry) {
        // DCHECK(!is_full());
        self.entry_mut({
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            v
        } as usize)
            .assign(e.p());
    }

    #[inline(always)]
    pub unsafe fn pop_scavenged_object_list_entry(&self, e: Ptr<ScavengedObjectListEntry>) {
        // DCHECK(!is_empty());
        e.assign(self.entry_mut({
            self.m().index = self.index.wrapping_sub(1);
            self.index
        } as usize));
    }
}

rt::forward!(WorklistSegment<Ptr<Ptr<rt::c_void>>, 256> as Push<Ptr<Ptr<rt::c_void>>>: push(&self, e: Ptr<Ptr<rt::c_void>>) = Self::push);
rt::forward!(WorklistSegment<TraceDescriptor, 512> as Push<TraceDescriptor>: push(&self, e: TraceDescriptor) = Self::push);

impl<T: Copy> Push<T> for WorklistSegment<T, 16> {
    #[inline(always)]
    unsafe fn push(&self, e: T) { WorklistSegment::<T, 16>::push(self, e) }
}

impl<T: Copy> Push<T> for WorklistSegment<T, 64> {
    #[inline(always)]
    unsafe fn push(&self, e: T) { WorklistSegment::<T, 64>::push(self, e) }
}

rt::forward!(WorklistSegment<Tagged<EphemeronHashTable>, 128> as Push<Tagged<EphemeronHashTable>>: push(&self, e: Tagged<EphemeronHashTable>) = Self::push);
rt::forward!(WorklistSegment<ScavengedObjectListEntry, 256> as Push<ScavengedObjectListEntry>: push(&self, e: ScavengedObjectListEntry) = Self::push_scavenged_object_list_entry);

#[cfg(feature = "testing")]
impl WorklistSegment<Ptr<SomeObject>, 64> {
    pub unsafe fn update(&self, callback: impl Fn(Ptr<SomeObject>, Ptr<Ptr<SomeObject>>) -> bool + Copy) {
        let mut new_index: usize = 0;
        for i in 0..self.index as usize {
            if callback(*self.entry_mut(i), self.entry_mut(new_index)) {
                new_index = new_index.wrapping_add(1);
            }
        }
        self.m().index = new_index as u16;
    }

    pub unsafe fn update_2(&self, callback: impl Fn(Ptr<SomeObject>, Ptr<Ptr<SomeObject>>) -> bool + Copy) {
        let mut new_index: usize = 0;
        let mut i: usize = 0;
        while i < self.index as usize {
            if callback(*self.entry_mut(i), self.entry_mut(new_index)) {
                new_index = new_index.wrapping_add(1);
            }
            i += 1;
        }
        self.m().index = new_index as u16;
    }
}

/// A thread-local on a given worklist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorklistLocal<EntryType, const MIN_SEGMENT_SIZE: u16> {
    pub worklist: Ptr<Worklist<EntryType, MIN_SEGMENT_SIZE>>,
    pub push_segment: Ptr<SegmentBase>,
    pub pop_segment: Ptr<SegmentBase>,
    pub _of: PhantomData<EntryType>,
}

impl WorklistLocal<TaggedHeapObject, 64> {
    /// Moving needs to specify whether the `worklist` pointer is preserved or
    /// not.
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().worklist = other.worklist;
        self.m().push_segment = Ptr::null();
        self.m().pop_segment = Ptr::null();
        swap_mut(self.push_segment.p(), other.push_segment.p());
        swap_mut(self.pop_segment.p(), other.pop_segment.p());
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> WorklistLocal<EntryType, MIN_SEGMENT_SIZE> {
    #[inline]
    pub unsafe fn new_segment(&self) -> Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>> {
        // Bottleneck for filtering in crash dumps.
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::create(MIN_SEGMENT_SIZE)
    }

    #[inline]
    pub unsafe fn delete_segment(&self, segment: Ptr<SegmentBase>) {
        if segment == SegmentBase::get_sentinel_segment_address() {
            return;
        }
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::delete(segment.cast());
    }

    #[inline]
    // DCHECK_NE(internal::SegmentBase::get_sentinel_segment_address(), push_segment);
    pub unsafe fn push_segment(&self) -> Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>> { self.push_segment.cast() }

    #[inline]
    // DCHECK_NE(internal::SegmentBase::get_sentinel_segment_address(), pop_segment);
    pub unsafe fn pop_segment(&self) -> Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>> { self.pop_segment.cast() }

    pub unsafe fn new(worklist: Ptr<Worklist<EntryType, MIN_SEGMENT_SIZE>>) -> Self {
        Self {
            worklist,
            push_segment: SegmentBase::get_sentinel_segment_address(),
            pop_segment: SegmentBase::get_sentinel_segment_address(),
            _of: PhantomData,
        }
    }

    pub unsafe fn destroy(&self) {
        rt::check!(
            self.push_segment.is_null() || self.push_segment.is_empty(),
            v8_fatal,
            c"push_segment_ implies push_segment_->IsEmpty()"
        );
        rt::check!(
            self.pop_segment.is_null() || self.pop_segment.is_empty(),
            v8_fatal,
            c"pop_segment_ implies pop_segment_->IsEmpty()"
        );
        self.delete_segment(self.push_segment);
        self.delete_segment(self.pop_segment);
    }

    #[inline(always)]
    pub unsafe fn push(&self, entry: EntryType)
    where
        WorklistSegment<EntryType, MIN_SEGMENT_SIZE>: Push<EntryType>,
    {
        if self.push_segment.is_full() {
            self.publish_push_segment();
            self.m().push_segment = self.new_segment().cast();
        }
        <WorklistSegment<EntryType, MIN_SEGMENT_SIZE> as Push<EntryType>>::push(&self.push_segment(), entry);
    }

    #[inline(always)]
    pub unsafe fn pop(&self, entry: Ptr<EntryType>) -> bool {
        if self.pop_segment.is_empty() {
            if !self.push_segment.is_empty() {
                swap_mut(self.push_segment.p(), self.pop_segment.p());
            } else if !self.steal_pop_segment() {
                return false;
            }
        }
        self.pop_segment().pop(entry);
        true
    }

    /// Depth-first alternative to Push() and Pop() for graph traversals. Entries
    /// are popped in reverse order, so that a task goes on with what it has just
    /// touched. If there are too many of them, the oldest ones become global: the
    /// subgraphs behind them are likely the largest ones.
    #[inline(always)]
    pub unsafe fn push_newest(&self, entry: EntryType)
    where
        WorklistSegment<EntryType, MIN_SEGMENT_SIZE>: Push<EntryType>,
    {
        if self.push_segment.is_full() {
            // `pop_segment` has the older entries.
            if !self.pop_segment.is_empty() {
                self.publish_pop_segment();
            } else {
                self.delete_segment(self.pop_segment);
            }
            self.m().pop_segment = self.push_segment;
            self.m().push_segment = self.new_segment().cast();
        }
        <WorklistSegment<EntryType, MIN_SEGMENT_SIZE> as Push<EntryType>>::push(&self.push_segment(), entry);
    }

    /// Takes over a global segment. Local entries must be empty.
    pub unsafe fn steal_segment(&self) -> bool {
        // DCHECK(is_local_empty());
        if !self.steal_pop_segment() {
            return false;
        }
        swap_mut(self.push_segment.p(), self.pop_segment.p());
        true
    }

    /// Makes the older half of the local entries global. Returns false if there
    /// are not enough of them.
    pub unsafe fn share_oldest(&self) -> bool
    where
        Ptr<EntryType>: CopyN<Ptr<EntryType>, ()>,
    {
        if !self.pop_segment.is_empty() {
            self.publish_pop_segment();
            self.m().pop_segment = SegmentBase::get_sentinel_segment_address();
            return true;
        }
        let count = (self.push_segment.size() / 2) as u16;
        if count == 0 {
            return false;
        }
        let oldest = self.new_segment();
        self.push_segment().move_oldest_to(oldest, count);
        self.worklist.push(oldest);
        true
    }

    pub unsafe fn is_local_and_global_empty(&self) -> bool { self.is_local_empty() && self.is_global_empty() }

    pub unsafe fn is_local_empty(&self) -> bool { self.push_segment.is_empty() && self.pop_segment.is_empty() }

    pub unsafe fn is_global_empty(&self) -> bool { self.worklist.is_empty() }

    pub unsafe fn publish(&self) {
        if !self.push_segment.is_empty() {
            self.publish_push_segment();
            self.m().push_segment = SegmentBase::get_sentinel_segment_address();
        }
        if !self.pop_segment.is_empty() {
            self.publish_pop_segment();
            self.m().pop_segment = SegmentBase::get_sentinel_segment_address();
        }
    }

    pub unsafe fn publish_push_segment(&self) {
        if self.push_segment != SegmentBase::get_sentinel_segment_address() {
            self.worklist.push(self.push_segment());
        }
    }

    pub unsafe fn publish_pop_segment(&self) {
        if self.pop_segment != SegmentBase::get_sentinel_segment_address() {
            self.worklist.push(self.pop_segment());
        }
    }

    pub unsafe fn steal_pop_segment(&self) -> bool {
        if self.worklist.is_empty() {
            return false;
        }
        let mut new_segment: Ptr<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>> = Ptr::null();
        if self.worklist.pop(new_segment.p()) {
            self.delete_segment(self.pop_segment);
            self.m().pop_segment = new_segment.cast();
            return true;
        }
        false
    }
}

impl WorklistLocal<ScavengedObjectListEntry, 256> {
    pub unsafe fn new_segment_raw(p0: *const Self) -> *mut WorklistSegment<ScavengedObjectListEntry, 256> {
        (*p0).new_segment().raw()
    }

    pub unsafe fn delete_segment_raw(p0: *const Self, p1: *mut SegmentBase) { (*p0).delete_segment(Ptr::new(p1)) }

    pub unsafe fn push_newest_raw(p0: *mut Self, p1: ScavengedObjectListEntry) { (*p0).push_newest(p1) }

    /// Only considers local entries.
    #[inline(always)]
    pub unsafe fn pop_newest(&self, entry: Ptr<ScavengedObjectListEntry>) -> bool {
        if self.push_segment.is_empty() {
            if self.pop_segment.is_empty() {
                return false;
            }
            swap_mut(self.push_segment.p(), self.pop_segment.p());
        }
        self.push_segment().pop_scavenged_object_list_entry(entry);
        true
    }

    pub unsafe fn pop_newest_raw(p0: *mut Self, p1: *mut ScavengedObjectListEntry) -> bool {
        (*p0).pop_newest(Ptr::new(p1))
    }

    pub unsafe fn steal_segment_raw(p0: *mut Self) -> bool { (*p0).steal_segment() }

    pub unsafe fn is_global_empty_raw(p0: *const Self) -> bool { (*p0).is_global_empty() }

    pub unsafe fn publish_raw(p0: *mut Self) { (*p0).publish() }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> rt::Destroy for WorklistLocal<EntryType, MIN_SEGMENT_SIZE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorklistLocal<EntryType, MIN_SEGMENT_SIZE>) {
        WorklistLocal::<EntryType, MIN_SEGMENT_SIZE>::destroy(&*this)
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16>
    NewWithZone<Ptr<Worklist<EntryType, MIN_SEGMENT_SIZE>>, false, (), (), (), false>
    for WorklistLocal<EntryType, MIN_SEGMENT_SIZE>
{
    #[inline(always)]
    unsafe fn new(worklist: Ptr<Worklist<EntryType, MIN_SEGMENT_SIZE>>) -> Self {
        WorklistLocal::<EntryType, MIN_SEGMENT_SIZE>::new(worklist)
    }
}

pub trait Push<EntryType>: Sized {
    unsafe fn push(&self, e: EntryType);
}

impl<EntryType: Copy> WorklistLocal<EntryType, 64> {
    pub unsafe fn merge(&self, other: Ptr<Self>) { self.worklist.merge(other.worklist); }
}

pub static PREDICTABLE_ORDER: rt::Global<bool> = rt::Global::new(false);

impl WorklistBase {
    /// Enforces predictable order of push/pop sequences in single-threaded mode.
    pub unsafe fn enforce_predictable_order() { *PREDICTABLE_ORDER.p().m() = true; }
}

impl SegmentBase {
    pub unsafe fn get_sentinel_segment_address() -> Ptr<Self> { SENTINEL_SEGMENT.p() }
}

pub static SENTINEL_SEGMENT: rt::Global<SegmentBase> = rt::Global::zeroed();
