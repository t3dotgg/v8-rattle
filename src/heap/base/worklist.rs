// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.cc, src/heap/base/worklist.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__utility::exchange::__Cr_exchange_T_mutrtcvoid_ref_42_f4029;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::src::base::logging::{FatalOOM, V8_Fatal, oom_type};
use crate::src::base::platform::memory::{AllocationResult, Free, Malloc};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::copies::base::platform::memory::AllocateAtLeast_i8;
use crate::src::heap::scavenger::{
    ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda, Scavenger_ScavengedObjectListEntry,
};
use crate::src::heap::weak_object_worklists::HeapObjectAndSlotPOD;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, ProtectedMaybeObjectSlot};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::transitions::TransitionArray;

pub static WorklistBase_predictable_order_: rt::Global<bool> = rt::Global::new(false);

impl WorklistBase {
    /// Enforces predictable order of push/pop sequences in single-threaded mode.
    pub unsafe fn EnforcePredictableOrder() { *WorklistBase_predictable_order_.p() = true; }
}

impl SegmentBase {
    pub unsafe fn GetSentinelSegmentAddress() -> *mut Self {
        SegmentBase_GetSentinelSegmentAddress_sentinel_segment.p()
    }
}

pub static SegmentBase_GetSentinelSegmentAddress_sentinel_segment: rt::Global<SegmentBase> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentBase {
    pub capacity_: u16,
    pub index_: u16,
}

impl SegmentBase {
    #[inline]
    pub unsafe fn new(capacity: u16) -> Self { Self { capacity_: capacity, index_: 0 } }

    #[inline]
    pub unsafe fn Size(self) -> usize { self.index_ as usize }

    #[inline]
    pub unsafe fn Capacity(self) -> usize { self.capacity_ as usize }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.index_ == 0 }

    #[inline]
    pub unsafe fn IsFull(self) -> bool { self.index_ == self.capacity_ }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) { (*this).index_ = 0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorklistBase {
    pub _empty: u8,
}

impl WorklistBase {
    #[inline]
    pub unsafe fn PredictableOrder() -> bool { *WorklistBase_predictable_order_.p() }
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
pub struct Worklist<EntryType, const MinSegmentSize: u16> {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Segment<EntryType, MinSegmentSize>,
    pub size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub _of: std::marker::PhantomData<EntryType>,
}

impl<EntryType: Copy, const MinSegmentSize: u16> rt::Destroy for Worklist<EntryType, MinSegmentSize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist<EntryType, MinSegmentSize>) {
        Worklist::<EntryType, MinSegmentSize>::dtor(this)
    }
}

pub type Worklist_Tagged_EphemeronHashTable_128 =
    Worklist<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 128>;

pub type Worklist_Tagged_EphemeronHashTable_64 =
    Worklist<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_JSFunction_64 = Worklist<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_JSWeakRef_64 = Worklist<internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_SharedFunctionInfo_64 =
    Worklist<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_TransitionArray_64 = Worklist<internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_WeakCell_64 = Worklist<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>, 64>;

pub type Worklist_HeapObjectAndSlot_64 = Worklist<HeapObjectAndSlotPOD<CompressedHeapObjectSlot>, 64>;

pub type Worklist_TrustedObjectAndSlot_64 = Worklist<HeapObjectAndSlotPOD<ProtectedMaybeObjectSlot>, 64>;

impl Worklist<Scavenger_ScavengedObjectListEntry, 256> {
    pub const base_kMinSegmentSize_e1d66: i32 = 256;
}

impl<EntryType: Copy, const MinSegmentSize: u16> Worklist<EntryType, MinSegmentSize> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Segment<EntryType, MinSegmentSize>>();
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }

    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Segment<EntryType, MinSegmentSize>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        Worklist_Segment::<EntryType, MinSegmentSize>::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }

    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Segment<EntryType, MinSegmentSize>) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }

    /// Returns true if the global worklist is empty and false otherwise. May be
    /// read concurrently for an approximation.
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }

    /// Returns the number of segments in the global worklist. May be read
    /// concurrently for an approximation.
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).size_.base.base,
            memory_order_relaxed,
        )
    }

    /// Removes all segments from the worklist.
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Segment::<EntryType, MinSegmentSize>::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Segment<EntryType, MinSegmentSize>>();
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    /// Invokes `callback` on each item. Callback is of type `void(EntryType&)`.
    pub unsafe fn Iterate_Lambda(this: *const Self, callback: ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).lock_));
        let mut current = (*this).top_;
        while !current.is_null() {
            Worklist_Tagged_EphemeronHashTable_128_Segment::Iterate_Lambda(current, callback);
            current = (*current).next();
        }
    }
}

impl<EntryType: Copy> Worklist<EntryType, 64> {
    /// Moves the segments from `other` into this worklist, leaving behind `other`
    /// as empty.
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        let other_top: *mut Worklist_Segment<EntryType, 64>;
        let other_size: usize;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*other).lock_));
            if (*other).top_.is_null() {
                return;
            }
            other_top = __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<Worklist_Segment<EntryType, 64>>(
                &raw mut (*other).top_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
            other_size = __atomic_base_usize_0::exchange(&raw mut (*other).size_.base.base, 0, memory_order_relaxed);
        }
        // It's safe to iterate through these segments because the top was
        // extracted from `other`.
        let mut end = other_top;
        while !(*end).next().is_null() {
            end = (*end).next();
        }
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).size_.base,
                other_size,
                memory_order_relaxed,
            );
            Worklist_Segment::<EntryType, 64>::set_next(end, (*this).top_);
            (*this).top_ = other_top;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Segment<EntryType, const MinSegmentSize: u16> {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Segment<EntryType, MinSegmentSize>,
    pub _of: std::marker::PhantomData<EntryType>,
}

pub type Worklist_Tagged_EphemeronHashTable_128_Segment =
    Worklist_Segment<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 128>;

pub type Worklist_Tagged_EphemeronHashTable_64_Segment =
    Worklist_Segment<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_JSFunction_64_Segment =
    Worklist_Segment<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_JSWeakRef_64_Segment =
    Worklist_Segment<internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_SharedFunctionInfo_64_Segment =
    Worklist_Segment<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_TransitionArray_64_Segment =
    Worklist_Segment<internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_WeakCell_64_Segment = Worklist_Segment<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>, 64>;

pub type Worklist_HeapObjectAndSlot_64_Segment = Worklist_Segment<HeapObjectAndSlotPOD<CompressedHeapObjectSlot>, 64>;

pub type Worklist_TrustedObjectAndSlot_64_Segment =
    Worklist_Segment<HeapObjectAndSlotPOD<ProtectedMaybeObjectSlot>, 64>;

impl<EntryType: Copy, const MinSegmentSize: u16> Worklist_Segment<EntryType, MinSegmentSize> {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult::<*mut i8>::new();
        if WorklistBase::PredictableOrder() {
            result.ptr = Malloc(wanted_bytes) as *mut i8;
            result.count = wanted_bytes;
        } else {
            result = AllocateAtLeast_i8(wanted_bytes);
        }
        if result.ptr.is_null() {
            FatalOOM(oom_type::kProcess, c"Worklist::Segment::Create".as_ptr());
        }
        rt::new_at(
            result.ptr as *mut Self,
            Self::new(Self::CapacityForMallocSize(result.count.wrapping_mul(size_of::<i8>()))),
        )
    }

    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }

    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }

    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<EntryType>().wrapping_mul(num_entries))
    }

    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<EntryType>()
    }

    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self {
            base: SegmentBase::new(capacity as u16),
            next_: std::ptr::null_mut::<Self>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut EntryType { (this.add(1) as *mut EntryType).add(index) }

    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: EntryType) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }

    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut EntryType) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn entry_const(
        this: *const Self,
        index: usize,
    ) -> *const internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject> {
        (this.add(1) as *const internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>).add(index)
    }

    pub unsafe fn Iterate_Lambda(this: *const Self, callback: ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda) {
        let mut i: usize = 0;
        while i < (*this).base.index_ as usize {
            ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda::call(
                &raw const callback,
                *Self::entry_const(this, i),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl Worklist_Segment<Scavenger_ScavengedObjectListEntry, 256> {
    #[inline(always)]
    pub unsafe fn Push_ScavengedObjectListEntry(this: *mut Self, e: Scavenger_ScavengedObjectListEntry) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        Scavenger_ScavengedObjectListEntry::op_assign(Self::entry(this, v_1 as usize), &raw const e);
    }

    #[inline(always)]
    pub unsafe fn Pop_ScavengedObjectListEntry_ptr(this: *mut Self, e: *mut Scavenger_ScavengedObjectListEntry) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        Scavenger_ScavengedObjectListEntry::op_assign(e, Self::entry(this, (*this).base.index_ as usize));
    }
}

/// A thread-local on a given worklist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Local<EntryType, const MinSegmentSize: u16> {
    pub worklist_: *mut Worklist<EntryType, MinSegmentSize>,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
    pub _of: std::marker::PhantomData<EntryType>,
}

impl<EntryType: Copy, const MinSegmentSize: u16> rt::Destroy for Worklist_Local<EntryType, MinSegmentSize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Local<EntryType, MinSegmentSize>) {
        Worklist_Local::<EntryType, MinSegmentSize>::dtor(this)
    }
}

pub type Worklist_Tagged_EphemeronHashTable_128_Local =
    Worklist_Local<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 128>;

pub type Worklist_Tagged_EphemeronHashTable_64_Local =
    Worklist_Local<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_JSFunction_64_Local = Worklist_Local<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_JSWeakRef_64_Local = Worklist_Local<internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_SharedFunctionInfo_64_Local =
    Worklist_Local<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_TransitionArray_64_Local =
    Worklist_Local<internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>, 64>;

pub type Worklist_Tagged_WeakCell_64_Local = Worklist_Local<internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>, 64>;

pub type Worklist_HeapObjectAndSlot_64_Local = Worklist_Local<HeapObjectAndSlotPOD<CompressedHeapObjectSlot>, 64>;

pub type Worklist_TrustedObjectAndSlot_64_Local = Worklist_Local<HeapObjectAndSlotPOD<ProtectedMaybeObjectSlot>, 64>;

impl Worklist_Local<Tagged_HeapObject, 64> {
    /// Moving needs to specify whether the `worklist_` pointer is preserved or
    /// not.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).worklist_ = (*other).worklist_;
        (*this).push_segment_ = std::ptr::null_mut::<SegmentBase>();
        (*this).pop_segment_ = std::ptr::null_mut::<SegmentBase>();
        __Cr_swap_T_T_41_4e003::<*mut SegmentBase>(&raw mut (*this).push_segment_, &raw mut (*other).push_segment_);
        __Cr_swap_T_T_41_4e003::<*mut SegmentBase>(&raw mut (*this).pop_segment_, &raw mut (*other).pop_segment_);
    }
}

impl Worklist_Local<Scavenger_ScavengedObjectListEntry, 256> {
    #[inline]
    pub unsafe fn PushSegmentSize(this: *const Self) -> usize { (*(*this).push_segment_).Size() }

    #[inline(always)]
    pub unsafe fn Push_ScavengedObjectListEntry(this: *mut Self, entry: Scavenger_ScavengedObjectListEntry) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Segment::<Scavenger_ScavengedObjectListEntry, 256>::Push_ScavengedObjectListEntry(
            Self::push_segment(this),
            entry,
        );
    }

    #[inline(always)]
    pub unsafe fn Pop_ScavengedObjectListEntry_ptr(
        this: *mut Self,
        entry: *mut Scavenger_ScavengedObjectListEntry,
    ) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                __Cr_swap_T_T_41_4e003::<*mut SegmentBase>(
                    &raw mut (*this).push_segment_,
                    &raw mut (*this).pop_segment_,
                );
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Segment::<Scavenger_ScavengedObjectListEntry, 256>::Pop_ScavengedObjectListEntry_ptr(
            Self::pop_segment(this),
            entry,
        );
        true
    }
}

impl<EntryType: Copy, const MinSegmentSize: u16> Worklist_Local<EntryType, MinSegmentSize> {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Segment<EntryType, MinSegmentSize> {
        // Bottleneck for filtering in crash dumps.
        Worklist_Segment::<EntryType, MinSegmentSize>::Create(MinSegmentSize)
    }

    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Segment::<EntryType, MinSegmentSize>::Delete(
            segment as *mut Worklist_Segment<EntryType, MinSegmentSize>,
        );
    }

    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Segment<EntryType, MinSegmentSize> {
        (*this).push_segment_ as *mut Worklist_Segment<EntryType, MinSegmentSize>
    }

    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Segment<EntryType, MinSegmentSize> {
        (*this).pop_segment_ as *mut Worklist_Segment<EntryType, MinSegmentSize>
    }

    pub unsafe fn new(worklist: *mut Worklist<EntryType, MinSegmentSize>) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            (*this).push_segment_.is_null() || (*(*this).push_segment_).IsEmpty(),
            V8_Fatal,
            c"push_segment_ implies push_segment_->IsEmpty()"
        );
        rt::check!(
            (*this).pop_segment_.is_null() || (*(*this).pop_segment_).IsEmpty(),
            V8_Fatal,
            c"pop_segment_ implies pop_segment_->IsEmpty()"
        );
        Self::DeleteSegment(this, (*this).push_segment_);
        Self::DeleteSegment(this, (*this).pop_segment_);
    }

    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: EntryType) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Segment::<EntryType, MinSegmentSize>::Push(Self::push_segment(this), entry);
    }

    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut EntryType) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                __Cr_swap_T_T_41_4e003::<*mut SegmentBase>(
                    &raw mut (*this).push_segment_,
                    &raw mut (*this).pop_segment_,
                );
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Segment::<EntryType, MinSegmentSize>::Pop(Self::pop_segment(this), entry);
        true
    }

    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }

    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }

    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool {
        Worklist::<EntryType, MinSegmentSize>::IsEmpty((*this).worklist_)
    }

    pub unsafe fn Publish(this: *mut Self) {
        if !(*(*this).push_segment_).IsEmpty() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = SegmentBase::GetSentinelSegmentAddress();
        }
        if !(*(*this).pop_segment_).IsEmpty() {
            Self::PublishPopSegment(this);
            (*this).pop_segment_ = SegmentBase::GetSentinelSegmentAddress();
        }
    }

    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist::<EntryType, MinSegmentSize>::Push((*this).worklist_, Self::push_segment(this));
        }
    }

    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist::<EntryType, MinSegmentSize>::Push((*this).worklist_, Self::pop_segment(this));
        }
    }

    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist::<EntryType, MinSegmentSize>::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Segment<EntryType, MinSegmentSize> =
            std::ptr::null_mut::<Worklist_Segment<EntryType, MinSegmentSize>>();
        if Worklist::<EntryType, MinSegmentSize>::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl<EntryType: Copy> Worklist_Local<EntryType, 64> {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        Worklist::<EntryType, 64>::Merge((*this).worklist_, (*other).worklist_);
    }
}
