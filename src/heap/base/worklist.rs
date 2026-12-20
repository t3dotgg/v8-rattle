// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.cc, src/heap/base/worklist.h

use crate::experimental::fuzztests::modules_fuzztest::{Construct, Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED};
use crate::lib::utility::{exchange, swap_ref};
use crate::src::base::logging::{OOMType, check, fatal_oom, v8_fatal};
use crate::src::base::platform::memory::{AllocationResult, free, malloc};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::copies::base::platform::memory::allocate_at_least;
use crate::src::heap::scavenger::{ClearYoungEphemeronsClosure, ScavengedObjectListEntry};
use crate::src::heap::weak_object_worklists::HeapObjectAndSlotPOD;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, OffHeapCompressedMaybeObjectSlot};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::transitions::TransitionArray;
#[cfg(feature = "testing")]
use crate::test_::unittests::heap::base::worklist_unittest::{
    Call, Call_2, SomeObject, WorkListTestGlobalUpdateNullTestTestBodyClosure,
    WorkListTestGlobalUpdateTestTestBodyClosure, WorkListTestSegmentUpdateFalseTestTestBodyClosure,
    WorkListTestSegmentUpdateTestTestBodyClosure,
};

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
    pub unsafe fn clear(this: *mut Self) { (*this).index = 0; }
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
    pub top: *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>,
    pub size: AtomicUsize,
    pub _of: std::marker::PhantomData<EntryType>,
}

pub type WorklistEphemeronHashTable128 = Worklist<Tagged<EphemeronHashTable>, 128>;

pub type WorklistEphemeronHashTable64 = Worklist<Tagged<EphemeronHashTable>, 64>;

pub type WorklistJSFunction = Worklist<Tagged<JSFunction>, 64>;

pub type WorklistJSWeakRef = Worklist<Tagged<JSWeakRef>, 64>;

pub type WorklistSharedFunctionInfo = Worklist<Tagged<SharedFunctionInfo>, 64>;

pub type WorklistTransitionArray = Worklist<Tagged<TransitionArray>, 64>;

pub type WorklistWeakCell = Worklist<Tagged<WeakCell>, 64>;

pub type WorklistHeapObjectAndSlot = Worklist<HeapObjectAndSlotPOD<CompressedHeapObjectSlot>, 64>;

pub type WorklistTrustedObjectAndSlot = Worklist<HeapObjectAndSlotPOD<OffHeapCompressedMaybeObjectSlot>, 64>;

impl Worklist<ScavengedObjectListEntry, 256> {
    pub const MIN_SEGMENT_SIZE: i32 = 256;
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> Worklist<EntryType, MIN_SEGMENT_SIZE> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).lock);
        (*this).top = std::ptr::null_mut::<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>();
        (*this).size = AtomicUsize::from_d(0);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        check!(Self::is_empty(this), c"IsEmpty()");
        Mutex::destroy(&raw mut (*this).lock);
    }

    pub unsafe fn push(this: *mut Self, segment: *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::set_next(segment, (*this).top);
        (*this).top = segment;
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).size.base, 1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn pop(this: *mut Self, segment: *mut *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        if (*this).top.is_null() {
            return false;
        }
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, 1, MEMORY_ORDER_RELAXED);
        *segment = (*this).top;
        (*this).top = (*(*this).top).next();
        true
    }

    /// Returns true if the global worklist is empty and false otherwise. May be
    /// read concurrently for an approximation.
    pub unsafe fn is_empty(this: *const Self) -> bool { Self::size(this) == 0 }

    /// Returns the number of segments in the global worklist. May be read
    /// concurrently for an approximation.
    pub unsafe fn size(this: *const Self) -> usize {
        // It is safe to read |size| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        AtomicBaseUsize::load(&raw const (*this).size.base.base, MEMORY_ORDER_RELAXED)
    }

    /// Removes all segments from the worklist.
    pub unsafe fn clear(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        AtomicBaseUsize::store(&raw mut (*this).size.base.base, 0, MEMORY_ORDER_RELAXED);
        let mut current = (*this).top;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::delete(tmp);
        }
        (*this).top = std::ptr::null_mut::<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>();
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> rt::Destroy for Worklist<EntryType, MIN_SEGMENT_SIZE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist<EntryType, MIN_SEGMENT_SIZE>) {
        Worklist::<EntryType, MIN_SEGMENT_SIZE>::destroy(this)
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> Construct for Worklist<EntryType, MIN_SEGMENT_SIZE> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Worklist::<EntryType, MIN_SEGMENT_SIZE>::construct(this) }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> Destroy<(), (), (), 0, 0, 0>
    for Worklist<EntryType, MIN_SEGMENT_SIZE>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Worklist::<EntryType, MIN_SEGMENT_SIZE>::destroy(this) }
}

#[cfg(feature = "testing")]
impl Worklist<*mut SomeObject, 64> {
    /// Invokes `callback` on each item. Callback is of type `bool(EntryType&)` and
    /// should return true if the entry should be kept and false if the entry
    /// should be removed.
    pub unsafe fn update<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        WorklistSegment<*mut SomeObject, 64>: Update<Callback>,
    {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        let mut prev: *mut WorklistSegment<*mut SomeObject, 64> =
            std::ptr::null_mut::<WorklistSegment<*mut SomeObject, 64>>();
        let mut current = (*this).top;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            <WorklistSegment<*mut SomeObject, 64> as Update<Callback>>::update(current, callback);
            if (*current).base.is_empty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top = (*current).next();
                } else {
                    WorklistSegment::<*mut SomeObject, 64>::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                WorklistSegment::<*mut SomeObject, 64>::delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, num_deleted, MEMORY_ORDER_RELAXED);
    }
}

impl WorklistEphemeronHashTable128 {
    /// Invokes `callback` on each item. Callback is of type `void(EntryType&)`.
    pub unsafe fn iterate(this: *const Self, callback: ClearYoungEphemeronsClosure) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).lock));
        let mut current = (*this).top;
        while !current.is_null() {
            WorklistSegmentEphemeronHashTable128::iterate(current, callback);
            current = (*current).next();
        }
    }
}

impl<EntryType: Copy> Worklist<EntryType, 64> {
    /// Moves the segments from `other` into this worklist, leaving behind `other`
    /// as empty.
    pub unsafe fn merge(this: *mut Self, other: *mut Self) {
        let other_top: *mut WorklistSegment<EntryType, 64>;
        let other_size: usize;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*other).lock));
            if (*other).top.is_null() {
                return;
            }
            other_top = exchange::<*mut WorklistSegment<EntryType, 64>, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).top,
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
            other_size = AtomicBaseUsize::exchange(&raw mut (*other).size.base.base, 0, MEMORY_ORDER_RELAXED);
        }
        // It's safe to iterate through these segments because the top was
        // extracted from `other`.
        let mut end = other_top;
        while !(*end).next().is_null() {
            end = (*end).next();
        }
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).size.base, other_size, MEMORY_ORDER_RELAXED);
            WorklistSegment::<EntryType, 64>::set_next(end, (*this).top);
            (*this).top = other_top;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorklistSegment<EntryType, const MIN_SEGMENT_SIZE: u16> {
    pub base: SegmentBase,
    pub next: *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>,
    pub _of: std::marker::PhantomData<EntryType>,
}

pub type WorklistSegmentEphemeronHashTable128 = WorklistSegment<Tagged<EphemeronHashTable>, 128>;

pub type WorklistSegmentEphemeronHashTable64 = WorklistSegment<Tagged<EphemeronHashTable>, 64>;

pub type WorklistSegmentJSFunction = WorklistSegment<Tagged<JSFunction>, 64>;

pub type WorklistSegmentJSWeakRef = WorklistSegment<Tagged<JSWeakRef>, 64>;

pub type WorklistSegmentSharedFunctionInfo = WorklistSegment<Tagged<SharedFunctionInfo>, 64>;

pub type WorklistSegmentTransitionArray = WorklistSegment<Tagged<TransitionArray>, 64>;

pub type WorklistSegmentWeakCell = WorklistSegment<Tagged<WeakCell>, 64>;

pub type WorklistSegmentHeapObjectAndSlot = WorklistSegment<HeapObjectAndSlotPOD<CompressedHeapObjectSlot>, 64>;

pub type WorklistSegmentTrustedObjectAndSlot =
    WorklistSegment<HeapObjectAndSlotPOD<OffHeapCompressedMaybeObjectSlot>, 64>;

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> WorklistSegment<EntryType, MIN_SEGMENT_SIZE> {
    #[inline]
    pub unsafe fn create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::malloc_size_for_capacity(min_segment_size as usize);
        let mut result = AllocationResult::<*mut i8>::new();
        if WorklistBase::predictable_order() {
            result.ptr = malloc(wanted_bytes) as *mut i8;
            result.count = wanted_bytes;
        } else {
            result = allocate_at_least(wanted_bytes);
        }
        if result.ptr.is_null() {
            fatal_oom(OOMType::Process, c"Worklist::Segment::Create".as_ptr());
        }
        rt::new_at(result.ptr as *mut Self, Self::new(Self::capacity_for_malloc_size(result.count * size_of::<i8>())))
    }

    #[inline]
    pub unsafe fn delete(segment: *mut Self) { free(segment as *mut rt::c_void); }

    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next = segment; }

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
        Self {
            base: SegmentBase::new(capacity as u16),
            next: std::ptr::null_mut::<Self>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut EntryType { (this.add(1) as *mut EntryType).add(index) }

    #[inline(always)]
    pub unsafe fn push(this: *mut Self, e: EntryType) {
        let v = (*this).base.index;
        (*this).base.index = v.wrapping_add(1);
        *Self::entry(this, v as usize) = e;
    }

    #[inline(always)]
    pub unsafe fn pop(this: *mut Self, e: *mut EntryType) {
        (*this).base.index = (*this).base.index.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index as usize);
    }
}

impl WorklistSegmentEphemeronHashTable128 {
    #[inline]
    pub unsafe fn entry_const(this: *const Self, index: usize) -> *const Tagged<EphemeronHashTable> {
        (this.add(1) as *const Tagged<EphemeronHashTable>).add(index)
    }

    pub unsafe fn iterate(this: *const Self, callback: ClearYoungEphemeronsClosure) {
        let mut i: usize = 0;
        while i < (*this).base.index as usize {
            ClearYoungEphemeronsClosure::call(&raw const callback, *Self::entry_const(this, i));
            i += 1;
        }
    }
}

impl WorklistSegment<ScavengedObjectListEntry, 256> {
    #[inline(always)]
    pub unsafe fn push_scavenged_object_list_entry(this: *mut Self, e: ScavengedObjectListEntry) {
        let v = (*this).base.index;
        (*this).base.index = v.wrapping_add(1);
        ScavengedObjectListEntry::assign(Self::entry(this, v as usize), &raw const e);
    }

    #[inline(always)]
    pub unsafe fn pop_scavenged_object_list_entry(this: *mut Self, e: *mut ScavengedObjectListEntry) {
        (*this).base.index = (*this).base.index.wrapping_sub(1);
        ScavengedObjectListEntry::assign(e, Self::entry(this, (*this).base.index as usize));
    }
}

#[cfg(feature = "testing")]
impl WorklistSegment<*mut SomeObject, 64> {
    pub unsafe fn update<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        let mut new_index: usize = 0;
        for i in 0..(*this).base.index as usize {
            if <Callback as Call>::call(&raw const callback, *Self::entry(this, i), Self::entry(this, new_index)) {
                new_index = new_index.wrapping_add(1);
            }
        }
        (*this).base.index = new_index as u16;
    }

    pub unsafe fn update_2<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call_2,
    {
        let mut new_index: usize = 0;
        let mut i: usize = 0;
        while i < (*this).base.index as usize {
            if <Callback as Call_2>::call(&raw const callback, *Self::entry(this, i), Self::entry(this, new_index)) {
                new_index = new_index.wrapping_add(1);
            }
            i += 1;
        }
        (*this).base.index = new_index as u16;
    }
}

#[cfg(feature = "testing")]
pub trait Update<Callback>: Sized {
    unsafe fn update(this: *mut WorklistSegment<*mut SomeObject, 64>, callback: Callback);
}

#[cfg(feature = "testing")]
impl Update<WorkListTestGlobalUpdateNullTestTestBodyClosure> for WorklistSegment<*mut SomeObject, 64> {
    #[inline(always)]
    unsafe fn update(this: *mut Self, callback: WorkListTestGlobalUpdateNullTestTestBodyClosure) {
        WorklistSegment::<*mut SomeObject, 64>::update::<WorkListTestGlobalUpdateNullTestTestBodyClosure>(
            this, callback,
        )
    }
}

#[cfg(feature = "testing")]
impl Update<WorkListTestSegmentUpdateFalseTestTestBodyClosure> for WorklistSegment<*mut SomeObject, 64> {
    #[inline(always)]
    unsafe fn update(this: *mut Self, callback: WorkListTestSegmentUpdateFalseTestTestBodyClosure) {
        WorklistSegment::<*mut SomeObject, 64>::update::<WorkListTestSegmentUpdateFalseTestTestBodyClosure>(
            this, callback,
        )
    }
}

#[cfg(feature = "testing")]
impl Update<WorkListTestGlobalUpdateTestTestBodyClosure> for WorklistSegment<*mut SomeObject, 64> {
    #[inline(always)]
    unsafe fn update(this: *mut Self, callback: WorkListTestGlobalUpdateTestTestBodyClosure) {
        WorklistSegment::<*mut SomeObject, 64>::update_2::<WorkListTestGlobalUpdateTestTestBodyClosure>(this, callback)
    }
}

#[cfg(feature = "testing")]
impl Update<WorkListTestSegmentUpdateTestTestBodyClosure> for WorklistSegment<*mut SomeObject, 64> {
    #[inline(always)]
    unsafe fn update(this: *mut Self, callback: WorkListTestSegmentUpdateTestTestBodyClosure) {
        WorklistSegment::<*mut SomeObject, 64>::update_2::<WorkListTestSegmentUpdateTestTestBodyClosure>(this, callback)
    }
}

/// A thread-local on a given worklist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorklistLocal<EntryType, const MIN_SEGMENT_SIZE: u16> {
    pub worklist: *mut Worklist<EntryType, MIN_SEGMENT_SIZE>,
    pub push_segment: *mut SegmentBase,
    pub pop_segment: *mut SegmentBase,
    pub _of: std::marker::PhantomData<EntryType>,
}

pub type WorklistLocalEphemeronHashTable128 = WorklistLocal<Tagged<EphemeronHashTable>, 128>;

pub type WorklistLocalEphemeronHashTable64 = WorklistLocal<Tagged<EphemeronHashTable>, 64>;

pub type WorklistLocalJSFunction = WorklistLocal<Tagged<JSFunction>, 64>;

pub type WorklistLocalJSWeakRef = WorklistLocal<Tagged<JSWeakRef>, 64>;

pub type WorklistLocalSharedFunctionInfo = WorklistLocal<Tagged<SharedFunctionInfo>, 64>;

pub type WorklistLocalTransitionArray = WorklistLocal<Tagged<TransitionArray>, 64>;

pub type WorklistLocalWeakCell = WorklistLocal<Tagged<WeakCell>, 64>;

pub type WorklistLocalHeapObjectAndSlot = WorklistLocal<HeapObjectAndSlotPOD<CompressedHeapObjectSlot>, 64>;

pub type WorklistLocalTrustedObjectAndSlot = WorklistLocal<HeapObjectAndSlotPOD<OffHeapCompressedMaybeObjectSlot>, 64>;

impl WorklistLocal<TaggedHeapObject, 64> {
    /// Moving needs to specify whether the `worklist` pointer is preserved or
    /// not.
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).worklist = (*other).worklist;
        (*this).push_segment = std::ptr::null_mut::<SegmentBase>();
        (*this).pop_segment = std::ptr::null_mut::<SegmentBase>();
        swap_ref::<*mut SegmentBase>(&raw mut (*this).push_segment, &raw mut (*other).push_segment);
        swap_ref::<*mut SegmentBase>(&raw mut (*this).pop_segment, &raw mut (*other).pop_segment);
    }
}

impl WorklistLocal<ScavengedObjectListEntry, 256> {
    #[inline]
    pub unsafe fn push_segment_size(this: *const Self) -> usize { (*(*this).push_segment).size() }

    #[inline(always)]
    pub unsafe fn push_scavenged_object_list_entry(this: *mut Self, entry: ScavengedObjectListEntry) {
        if (*(*this).push_segment).is_full() {
            Self::publish_push_segment(this);
            (*this).push_segment = Self::new_segment(this) as *mut SegmentBase;
        }
        WorklistSegment::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
            Self::push_segment(this),
            entry,
        );
    }

    #[inline(always)]
    pub unsafe fn pop_scavenged_object_list_entry(this: *mut Self, entry: *mut ScavengedObjectListEntry) -> bool {
        if (*(*this).pop_segment).is_empty() {
            if !(*(*this).push_segment).is_empty() {
                swap_ref::<*mut SegmentBase>(&raw mut (*this).push_segment, &raw mut (*this).pop_segment);
            } else if !Self::steal_pop_segment(this) {
                return false;
            }
        }
        WorklistSegment::<ScavengedObjectListEntry, 256>::pop_scavenged_object_list_entry(
            Self::pop_segment(this),
            entry,
        );
        true
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> WorklistLocal<EntryType, MIN_SEGMENT_SIZE> {
    #[inline]
    pub unsafe fn new_segment(this: *const Self) -> *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE> {
        // Bottleneck for filtering in crash dumps.
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::create(MIN_SEGMENT_SIZE)
    }

    #[inline]
    pub unsafe fn delete_segment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::get_sentinel_segment_address() {
            return;
        }
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::delete(
            segment as *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>,
        );
    }

    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE> {
        (*this).push_segment as *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>
    }

    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE> {
        (*this).pop_segment as *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE>
    }

    pub unsafe fn new(worklist: *mut Worklist<EntryType, MIN_SEGMENT_SIZE>) -> Self {
        Self {
            worklist,
            push_segment: SegmentBase::get_sentinel_segment_address(),
            pop_segment: SegmentBase::get_sentinel_segment_address(),
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        rt::check!(
            (*this).push_segment.is_null() || (*(*this).push_segment).is_empty(),
            v8_fatal,
            c"push_segment_ implies push_segment_->IsEmpty()"
        );
        rt::check!(
            (*this).pop_segment.is_null() || (*(*this).pop_segment).is_empty(),
            v8_fatal,
            c"pop_segment_ implies pop_segment_->IsEmpty()"
        );
        Self::delete_segment(this, (*this).push_segment);
        Self::delete_segment(this, (*this).pop_segment);
    }

    #[inline(always)]
    pub unsafe fn push(this: *mut Self, entry: EntryType) {
        if (*(*this).push_segment).is_full() {
            Self::publish_push_segment(this);
            (*this).push_segment = Self::new_segment(this) as *mut SegmentBase;
        }
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::push(Self::push_segment(this), entry);
    }

    #[inline(always)]
    pub unsafe fn pop(this: *mut Self, entry: *mut EntryType) -> bool {
        if (*(*this).pop_segment).is_empty() {
            if !(*(*this).push_segment).is_empty() {
                swap_ref::<*mut SegmentBase>(&raw mut (*this).push_segment, &raw mut (*this).pop_segment);
            } else if !Self::steal_pop_segment(this) {
                return false;
            }
        }
        WorklistSegment::<EntryType, MIN_SEGMENT_SIZE>::pop(Self::pop_segment(this), entry);
        true
    }

    pub unsafe fn is_local_and_global_empty(this: *const Self) -> bool {
        Self::is_local_empty(this) && Self::is_global_empty(this)
    }

    pub unsafe fn is_local_empty(this: *const Self) -> bool {
        (*(*this).push_segment).is_empty() && (*(*this).pop_segment).is_empty()
    }

    pub unsafe fn is_global_empty(this: *const Self) -> bool {
        Worklist::<EntryType, MIN_SEGMENT_SIZE>::is_empty((*this).worklist)
    }

    pub unsafe fn publish(this: *mut Self) {
        if !(*(*this).push_segment).is_empty() {
            Self::publish_push_segment(this);
            (*this).push_segment = SegmentBase::get_sentinel_segment_address();
        }
        if !(*(*this).pop_segment).is_empty() {
            Self::publish_pop_segment(this);
            (*this).pop_segment = SegmentBase::get_sentinel_segment_address();
        }
    }

    pub unsafe fn publish_push_segment(this: *mut Self) {
        if (*this).push_segment != SegmentBase::get_sentinel_segment_address() {
            Worklist::<EntryType, MIN_SEGMENT_SIZE>::push((*this).worklist, Self::push_segment(this));
        }
    }

    pub unsafe fn publish_pop_segment(this: *mut Self) {
        if (*this).pop_segment != SegmentBase::get_sentinel_segment_address() {
            Worklist::<EntryType, MIN_SEGMENT_SIZE>::push((*this).worklist, Self::pop_segment(this));
        }
    }

    pub unsafe fn steal_pop_segment(this: *mut Self) -> bool {
        if Worklist::<EntryType, MIN_SEGMENT_SIZE>::is_empty((*this).worklist) {
            return false;
        }
        let mut new_segment: *mut WorklistSegment<EntryType, MIN_SEGMENT_SIZE> =
            std::ptr::null_mut::<WorklistSegment<EntryType, MIN_SEGMENT_SIZE>>();
        if Worklist::<EntryType, MIN_SEGMENT_SIZE>::pop((*this).worklist, &raw mut new_segment) {
            Self::delete_segment(this, (*this).pop_segment);
            (*this).pop_segment = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> rt::Destroy for WorklistLocal<EntryType, MIN_SEGMENT_SIZE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorklistLocal<EntryType, MIN_SEGMENT_SIZE>) {
        WorklistLocal::<EntryType, MIN_SEGMENT_SIZE>::destroy(this)
    }
}

impl ConstructCopy<*mut WorklistLocal<TaggedHeapObject, 64>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for WorklistLocal<TaggedHeapObject, 64>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        WorklistLocal::<TaggedHeapObject, 64>::construct_move(this, other)
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16>
    New<*mut Worklist<EntryType, MIN_SEGMENT_SIZE>, false, (), (), (), false>
    for WorklistLocal<EntryType, MIN_SEGMENT_SIZE>
{
    #[inline(always)]
    unsafe fn new(worklist: *mut Worklist<EntryType, MIN_SEGMENT_SIZE>) -> Self {
        WorklistLocal::<EntryType, MIN_SEGMENT_SIZE>::new(worklist)
    }
}

impl<EntryType: Copy, const MIN_SEGMENT_SIZE: u16> Destroy<(), (), (), 0, 0, 0>
    for WorklistLocal<EntryType, MIN_SEGMENT_SIZE>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WorklistLocal::<EntryType, MIN_SEGMENT_SIZE>::destroy(this) }
}

impl<EntryType: Copy> WorklistLocal<EntryType, 64> {
    pub unsafe fn merge(this: *mut Self, other: *mut Self) {
        Worklist::<EntryType, 64>::merge((*this).worklist, (*other).worklist);
    }
}

pub static PREDICTABLE_ORDER: rt::Global<bool> = rt::Global::new(false);

impl WorklistBase {
    /// Enforces predictable order of push/pop sequences in single-threaded mode.
    pub unsafe fn enforce_predictable_order() { *PREDICTABLE_ORDER.p() = true; }
}

impl SegmentBase {
    pub unsafe fn get_sentinel_segment_address() -> *mut Self { SENTINEL_SEGMENT.p() }
}

pub static SENTINEL_SEGMENT: rt::Global<SegmentBase> = rt::Global::zeroed();
