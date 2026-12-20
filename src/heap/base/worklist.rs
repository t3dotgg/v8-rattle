// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.cc, src/heap/base/worklist.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::{FatalOOM, V8_Fatal, oom_type};
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::platform::memory::{AllocateAtLeast_i8, AllocationResult_i8_ptr};
use crate::src::copies::lib::__utility::exchange::{
    __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_1351c,
    __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_3c560,
    __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_8ce74,
};
use crate::src::copies::lib::__utility::swap::swap_SegmentBase_ptr;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::{
    MarkingWorklists_ConcurrentMarkingBailoutItem, MarkingWorklists_EphemeronPairItem,
    MarkingWorklists_WeakCallbackItem,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::scavenger::{
    ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda, Scavenger_ScavengedObjectListEntry,
};
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlot, TrustedObjectAndSlot,
};
use crate::src::objects::tagged::{
    Tagged_EphemeronHashTable, Tagged_HeapObject, Tagged_JSFunction, Tagged_JSWeakRef, Tagged_SharedFunctionInfo,
    Tagged_TransitionArray, Tagged_WeakCell,
};

// static
pub static WorklistBase_predictable_order_: rt::Global<bool> = rt::Global::new(false);

impl WorklistBase {
    // static
    pub unsafe fn EnforcePredictableOrder() { *WorklistBase_predictable_order_.p() = true; }
}

impl SegmentBase {
    // static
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

// A global worklist based on segments which allows for a thread-local
// producer/consumer pattern with global work stealing.
//
// - Entries in the worklist are of type `EntryType`.
// - Segments have a capacity of at least `MinSegmentSize` but possibly more.
//
// All methods on the worklist itself are safe for concurrent usage but only
// consider published segments. Unpublished work in views using `Local` is not
// visible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_void_ptr_ptr_256 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_void_ptr_ptr_256_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_TraceDescriptor_512 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_TraceDescriptor_512_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectHeader_ptr_16 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_HeapObjectHeader_ptr_16_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectHeader_ptr_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_HeapObjectHeader_ptr_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_ConcurrentMarkingBailoutItem_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_EphemeronPairItem_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_EphemeronPairItem_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_WeakCallbackItem_16 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_WeakCallbackItem_16_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_WeakCallbackItem_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_WeakCallbackItem_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_DispatchHandleAndCode_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_DispatchHandleAndCode_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Ephemeron_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Ephemeron_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectAndCode_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_HeapObjectAndCode_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_MutablePage_ptr_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_MutablePage_ptr_64_Segment,
    pub size_: atomic_usize,
}

impl rt::Destroy for Worklist_MutablePage_ptr_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_MutablePage_ptr_64) { Worklist_MutablePage_ptr_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_ScavengedObjectListEntry_256 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_ScavengedObjectListEntry_256_Segment,
    pub size_: atomic_usize,
}

impl rt::Destroy for Worklist_ScavengedObjectListEntry_256 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_ScavengedObjectListEntry_256) {
        Worklist_ScavengedObjectListEntry_256::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_EphemeronHashTable_128 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_EphemeronHashTable_128_Segment,
    pub size_: atomic_usize,
}

impl rt::Destroy for Worklist_Tagged_EphemeronHashTable_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Tagged_EphemeronHashTable_128) {
        Worklist_Tagged_EphemeronHashTable_128::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_EphemeronHashTable_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_EphemeronHashTable_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_HeapObject_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_HeapObject_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_JSFunction_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_JSFunction_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_JSWeakRef_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_JSWeakRef_64_Segment,
    pub size_: atomic_usize,
}

impl rt::Destroy for Worklist_Tagged_JSWeakRef_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Tagged_JSWeakRef_64) { Worklist_Tagged_JSWeakRef_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_SharedFunctionInfo_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_SharedFunctionInfo_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_TransitionArray_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_TransitionArray_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_WeakCell_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_Tagged_WeakCell_64_Segment,
    pub size_: atomic_usize,
}

impl rt::Destroy for Worklist_Tagged_WeakCell_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Tagged_WeakCell_64) { Worklist_Tagged_WeakCell_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectAndSlot_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_HeapObjectAndSlot_64_Segment,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_TrustedObjectAndSlot_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_TrustedObjectAndSlot_64_Segment,
    pub size_: atomic_usize,
}

impl Worklist_ScavengedObjectListEntry_256 {
    pub const kMinSegmentSize: i32 = 256;
}

impl Worklist_void_ptr_ptr_256 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_void_ptr_ptr_256_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_TraceDescriptor_512 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_TraceDescriptor_512_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectHeader_ptr_16_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectHeader_ptr_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_ConcurrentMarkingBailoutItem_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_EphemeronPairItem_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_EphemeronPairItem_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_WeakCallbackItem_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_WeakCallbackItem_16_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_WeakCallbackItem_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_WeakCallbackItem_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_DispatchHandleAndCode_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_DispatchHandleAndCode_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Ephemeron_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Ephemeron_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_HeapObjectAndCode_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectAndCode_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_MutablePage_ptr_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_MutablePage_ptr_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_ScavengedObjectListEntry_256 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_ScavengedObjectListEntry_256_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_128_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_HeapObject_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_HeapObject_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_JSFunction_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_JSFunction_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_JSWeakRef_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_JSWeakRef_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_SharedFunctionInfo_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_TransitionArray_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_TransitionArray_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_Tagged_WeakCell_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_WeakCell_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_HeapObjectAndSlot_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectAndSlot_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_TrustedObjectAndSlot_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_TrustedObjectAndSlot_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }
}

impl Worklist_void_ptr_ptr_256 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_TraceDescriptor_512 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_EphemeronPairItem_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_WeakCallbackItem_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_WeakCallbackItem_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_DispatchHandleAndCode_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Ephemeron_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_HeapObjectAndCode_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_MutablePage_ptr_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_ScavengedObjectListEntry_256 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_HeapObject_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_JSFunction_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_JSWeakRef_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_TransitionArray_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_Tagged_WeakCell_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_HeapObjectAndSlot_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_TrustedObjectAndSlot_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

impl Worklist_void_ptr_ptr_256 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_void_ptr_ptr_256_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_void_ptr_ptr_256_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_TraceDescriptor_512 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_TraceDescriptor_512_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_TraceDescriptor_512_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_HeapObjectHeader_ptr_16_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_HeapObjectHeader_ptr_16_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_HeapObjectHeader_ptr_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_HeapObjectHeader_ptr_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_ConcurrentMarkingBailoutItem_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_EphemeronPairItem_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_EphemeronPairItem_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_EphemeronPairItem_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_WeakCallbackItem_16 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_WeakCallbackItem_16_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_WeakCallbackItem_16_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_WeakCallbackItem_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_WeakCallbackItem_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_WeakCallbackItem_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_DispatchHandleAndCode_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_DispatchHandleAndCode_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_DispatchHandleAndCode_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Ephemeron_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Ephemeron_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Ephemeron_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_HeapObjectAndCode_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_HeapObjectAndCode_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_HeapObjectAndCode_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_MutablePage_ptr_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_MutablePage_ptr_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_MutablePage_ptr_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_ScavengedObjectListEntry_256 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_ScavengedObjectListEntry_256_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_ScavengedObjectListEntry_256_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_EphemeronHashTable_128_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_EphemeronHashTable_128_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_EphemeronHashTable_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_EphemeronHashTable_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_HeapObject_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_HeapObject_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_HeapObject_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_JSFunction_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_JSFunction_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_JSFunction_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_JSWeakRef_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_JSWeakRef_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_JSWeakRef_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_SharedFunctionInfo_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_SharedFunctionInfo_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_TransitionArray_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_TransitionArray_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_TransitionArray_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_Tagged_WeakCell_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_Tagged_WeakCell_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_Tagged_WeakCell_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_HeapObjectAndSlot_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_HeapObjectAndSlot_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_HeapObjectAndSlot_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_TrustedObjectAndSlot_64 {
    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_TrustedObjectAndSlot_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_TrustedObjectAndSlot_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }
}

impl Worklist_void_ptr_ptr_256 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_void_ptr_ptr_256_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_TraceDescriptor_512 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_TraceDescriptor_512_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_HeapObjectHeader_ptr_16_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_HeapObjectHeader_ptr_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_EphemeronPairItem_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_EphemeronPairItem_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_WeakCallbackItem_16 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_WeakCallbackItem_16_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_WeakCallbackItem_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_WeakCallbackItem_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_DispatchHandleAndCode_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_DispatchHandleAndCode_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Ephemeron_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Ephemeron_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_HeapObjectAndCode_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_HeapObjectAndCode_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_MutablePage_ptr_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_MutablePage_ptr_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_ScavengedObjectListEntry_256 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_ScavengedObjectListEntry_256_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_EphemeronHashTable_128_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_EphemeronHashTable_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_HeapObject_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_HeapObject_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_JSFunction_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_JSFunction_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_JSWeakRef_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_JSWeakRef_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_SharedFunctionInfo_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_TransitionArray_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_TransitionArray_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_Tagged_WeakCell_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_Tagged_WeakCell_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_HeapObjectAndSlot_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_HeapObjectAndSlot_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_TrustedObjectAndSlot_64 {
    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_TrustedObjectAndSlot_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }
}

impl Worklist_void_ptr_ptr_256 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_TraceDescriptor_512 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_EphemeronPairItem_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_WeakCallbackItem_16 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_WeakCallbackItem_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_DispatchHandleAndCode_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Ephemeron_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_HeapObjectAndCode_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_MutablePage_ptr_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_ScavengedObjectListEntry_256 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_HeapObject_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_JSFunction_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_JSWeakRef_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_TransitionArray_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_Tagged_WeakCell_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_HeapObjectAndSlot_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_TrustedObjectAndSlot_64 {
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }
}

impl Worklist_void_ptr_ptr_256 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_TraceDescriptor_512 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_EphemeronPairItem_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_WeakCallbackItem_16 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_WeakCallbackItem_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_DispatchHandleAndCode_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Ephemeron_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_HeapObjectAndCode_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_MutablePage_ptr_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_ScavengedObjectListEntry_256 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_HeapObject_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_JSFunction_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_JSWeakRef_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_TransitionArray_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_Tagged_WeakCell_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_HeapObjectAndSlot_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_TrustedObjectAndSlot_64 {
    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }
}

impl Worklist_void_ptr_ptr_256 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_void_ptr_ptr_256_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_void_ptr_ptr_256_Segment>();
    }
}

impl Worklist_TraceDescriptor_512 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_TraceDescriptor_512_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_TraceDescriptor_512_Segment>();
    }
}

impl Worklist_HeapObjectHeader_ptr_16 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_HeapObjectHeader_ptr_16_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectHeader_ptr_16_Segment>();
    }
}

impl Worklist_HeapObjectHeader_ptr_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_HeapObjectHeader_ptr_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectHeader_ptr_64_Segment>();
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_ConcurrentMarkingBailoutItem_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_ConcurrentMarkingBailoutItem_64_Segment>();
    }
}

impl Worklist_EphemeronPairItem_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_EphemeronPairItem_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_EphemeronPairItem_64_Segment>();
    }
}

impl Worklist_WeakCallbackItem_16 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_WeakCallbackItem_16_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_WeakCallbackItem_16_Segment>();
    }
}

impl Worklist_WeakCallbackItem_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_WeakCallbackItem_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_WeakCallbackItem_64_Segment>();
    }
}

impl Worklist_DispatchHandleAndCode_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_DispatchHandleAndCode_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_DispatchHandleAndCode_64_Segment>();
    }
}

impl Worklist_Ephemeron_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Ephemeron_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Ephemeron_64_Segment>();
    }
}

impl Worklist_HeapObjectAndCode_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_HeapObjectAndCode_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectAndCode_64_Segment>();
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_EphemeronHashTable_128_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_128_Segment>();
    }
}

impl Worklist_Tagged_EphemeronHashTable_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_EphemeronHashTable_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_64_Segment>();
    }
}

impl Worklist_Tagged_HeapObject_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_HeapObject_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_HeapObject_64_Segment>();
    }
}

impl Worklist_Tagged_JSFunction_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_JSFunction_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_JSFunction_64_Segment>();
    }
}

impl Worklist_Tagged_JSWeakRef_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_JSWeakRef_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_JSWeakRef_64_Segment>();
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_SharedFunctionInfo_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_SharedFunctionInfo_64_Segment>();
    }
}

impl Worklist_Tagged_TransitionArray_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_TransitionArray_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_TransitionArray_64_Segment>();
    }
}

impl Worklist_Tagged_WeakCell_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_Tagged_WeakCell_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_Tagged_WeakCell_64_Segment>();
    }
}

impl Worklist_HeapObjectAndSlot_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_HeapObjectAndSlot_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_HeapObjectAndSlot_64_Segment>();
    }
}

impl Worklist_TrustedObjectAndSlot_64 {
    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_TrustedObjectAndSlot_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_TrustedObjectAndSlot_64_Segment>();
    }
}

impl Worklist_Tagged_EphemeronHashTable_128 {
    pub unsafe fn Iterate_Lambda(this: *const Self, callback: ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).lock_));
        let mut current = (*this).top_;
        while !current.is_null() {
            Worklist_Tagged_EphemeronHashTable_128_Segment::Iterate_Lambda(current, callback);
            current = (*current).next();
        }
    }
}

impl Worklist_EphemeronPairItem_64 {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        let mut other_top = std::ptr::null_mut::<Worklist_EphemeronPairItem_64_Segment>();
        let mut other_size: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*other).lock_));
            if (*other).top_.is_null() {
                return;
            }
            other_top = __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_3c560(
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
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
            __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, other_size, memory_order_relaxed);
            Worklist_EphemeronPairItem_64_Segment::set_next(end, (*this).top_);
            (*this).top_ = other_top;
        }
    }
}

impl Worklist_Ephemeron_64 {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        let mut other_top = std::ptr::null_mut::<Worklist_Ephemeron_64_Segment>();
        let mut other_size: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*other).lock_));
            if (*other).top_.is_null() {
                return;
            }
            other_top = __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_8ce74(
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
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
            __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, other_size, memory_order_relaxed);
            Worklist_Ephemeron_64_Segment::set_next(end, (*this).top_);
            (*this).top_ = other_top;
        }
    }
}

impl Worklist_Tagged_HeapObject_64 {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        let mut other_top = std::ptr::null_mut::<Worklist_Tagged_HeapObject_64_Segment>();
        let mut other_size: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*other).lock_));
            if (*other).top_.is_null() {
                return;
            }
            other_top = __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_1351c(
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
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
            __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, other_size, memory_order_relaxed);
            Worklist_Tagged_HeapObject_64_Segment::set_next(end, (*this).top_);
            (*this).top_ = other_top;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_void_ptr_ptr_256_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_void_ptr_ptr_256_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_TraceDescriptor_512_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_TraceDescriptor_512_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectHeader_ptr_16_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_HeapObjectHeader_ptr_16_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectHeader_ptr_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_HeapObjectHeader_ptr_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_EphemeronPairItem_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_EphemeronPairItem_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_WeakCallbackItem_16_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_WeakCallbackItem_16_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_WeakCallbackItem_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_WeakCallbackItem_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_DispatchHandleAndCode_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_DispatchHandleAndCode_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Ephemeron_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Ephemeron_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectAndCode_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_HeapObjectAndCode_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_MutablePage_ptr_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_MutablePage_ptr_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_ScavengedObjectListEntry_256_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_ScavengedObjectListEntry_256_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_EphemeronHashTable_128_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_EphemeronHashTable_128_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_EphemeronHashTable_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_EphemeronHashTable_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_HeapObject_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_HeapObject_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_JSFunction_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_JSFunction_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_JSWeakRef_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_JSWeakRef_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_SharedFunctionInfo_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_SharedFunctionInfo_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_TransitionArray_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_TransitionArray_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_WeakCell_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_Tagged_WeakCell_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectAndSlot_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_HeapObjectAndSlot_64_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_TrustedObjectAndSlot_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_TrustedObjectAndSlot_64_Segment,
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn Create(min_segment_size: u16) -> *mut Self {
        let wanted_bytes = Self::MallocSizeForCapacity(min_segment_size as usize);
        let mut result = AllocationResult_i8_ptr::new();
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
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<*mut *const rt::c_void>().wrapping_mul(num_entries))
    }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<TraceDescriptor>().wrapping_mul(num_entries))
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<*mut HeapObjectHeader>().wrapping_mul(num_entries))
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<*mut HeapObjectHeader>().wrapping_mul(num_entries))
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>()
            .wrapping_add(size_of::<MarkingWorklists_ConcurrentMarkingBailoutItem>().wrapping_mul(num_entries))
    }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<MarkingWorklists_EphemeronPairItem>().wrapping_mul(num_entries))
    }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<MarkingWorklists_WeakCallbackItem>().wrapping_mul(num_entries))
    }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<MarkingWorklists_WeakCallbackItem>().wrapping_mul(num_entries))
    }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<DispatchHandleAndCode>().wrapping_mul(num_entries))
    }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Ephemeron>().wrapping_mul(num_entries))
    }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<HeapObjectAndCode>().wrapping_mul(num_entries))
    }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<*mut MutablePage>().wrapping_mul(num_entries))
    }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Scavenger_ScavengedObjectListEntry>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_EphemeronHashTable>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_EphemeronHashTable>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_HeapObject>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_JSFunction>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_JSWeakRef>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_SharedFunctionInfo>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_TransitionArray>().wrapping_mul(num_entries))
    }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<Tagged_WeakCell>().wrapping_mul(num_entries))
    }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<HeapObjectAndSlot>().wrapping_mul(num_entries))
    }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<TrustedObjectAndSlot>().wrapping_mul(num_entries))
    }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<*mut *const rt::c_void>()
    }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<TraceDescriptor>()
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<*mut HeapObjectHeader>()
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<*mut HeapObjectHeader>()
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<MarkingWorklists_ConcurrentMarkingBailoutItem>()
    }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<MarkingWorklists_EphemeronPairItem>()
    }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<MarkingWorklists_WeakCallbackItem>()
    }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<MarkingWorklists_WeakCallbackItem>()
    }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<DispatchHandleAndCode>()
    }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Ephemeron>()
    }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<HeapObjectAndCode>()
    }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<*mut MutablePage>()
    }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Scavenger_ScavengedObjectListEntry>()
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_EphemeronHashTable>()
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_EphemeronHashTable>()
    }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_HeapObject>()
    }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_JSFunction>()
    }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_JSWeakRef>()
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_SharedFunctionInfo>()
    }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_TransitionArray>()
    }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<Tagged_WeakCell>()
    }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<HeapObjectAndSlot>()
    }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<TrustedObjectAndSlot>()
    }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut *mut *const rt::c_void {
        (this.add(1) as *mut *mut *const rt::c_void).add(index)
    }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut TraceDescriptor {
        (this.add(1) as *mut TraceDescriptor).add(index)
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut *mut HeapObjectHeader {
        (this.add(1) as *mut *mut HeapObjectHeader).add(index)
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut *mut HeapObjectHeader {
        (this.add(1) as *mut *mut HeapObjectHeader).add(index)
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut MarkingWorklists_ConcurrentMarkingBailoutItem {
        (this.add(1) as *mut MarkingWorklists_ConcurrentMarkingBailoutItem).add(index)
    }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut MarkingWorklists_EphemeronPairItem {
        (this.add(1) as *mut MarkingWorklists_EphemeronPairItem).add(index)
    }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut MarkingWorklists_WeakCallbackItem {
        (this.add(1) as *mut MarkingWorklists_WeakCallbackItem).add(index)
    }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut MarkingWorklists_WeakCallbackItem {
        (this.add(1) as *mut MarkingWorklists_WeakCallbackItem).add(index)
    }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut DispatchHandleAndCode {
        (this.add(1) as *mut DispatchHandleAndCode).add(index)
    }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Ephemeron { (this.add(1) as *mut Ephemeron).add(index) }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut HeapObjectAndCode {
        (this.add(1) as *mut HeapObjectAndCode).add(index)
    }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut *mut MutablePage {
        (this.add(1) as *mut *mut MutablePage).add(index)
    }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Scavenger_ScavengedObjectListEntry {
        (this.add(1) as *mut Scavenger_ScavengedObjectListEntry).add(index)
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_EphemeronHashTable {
        (this.add(1) as *mut Tagged_EphemeronHashTable).add(index)
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_EphemeronHashTable {
        (this.add(1) as *mut Tagged_EphemeronHashTable).add(index)
    }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_HeapObject {
        (this.add(1) as *mut Tagged_HeapObject).add(index)
    }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_JSFunction {
        (this.add(1) as *mut Tagged_JSFunction).add(index)
    }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_JSWeakRef {
        (this.add(1) as *mut Tagged_JSWeakRef).add(index)
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_SharedFunctionInfo {
        (this.add(1) as *mut Tagged_SharedFunctionInfo).add(index)
    }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_TransitionArray {
        (this.add(1) as *mut Tagged_TransitionArray).add(index)
    }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut Tagged_WeakCell {
        (this.add(1) as *mut Tagged_WeakCell).add(index)
    }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut HeapObjectAndSlot {
        (this.add(1) as *mut HeapObjectAndSlot).add(index)
    }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut TrustedObjectAndSlot {
        (this.add(1) as *mut TrustedObjectAndSlot).add(index)
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline]
    pub unsafe fn entry_const(this: *const Self, index: usize) -> *const Tagged_EphemeronHashTable {
        (this.add(1) as *const Tagged_EphemeronHashTable).add(index)
    }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: *mut *const rt::c_void) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: TraceDescriptor) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: *mut HeapObjectHeader) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: *mut HeapObjectHeader) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: MarkingWorklists_ConcurrentMarkingBailoutItem) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: MarkingWorklists_EphemeronPairItem) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: MarkingWorklists_WeakCallbackItem) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: MarkingWorklists_WeakCallbackItem) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: DispatchHandleAndCode) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Ephemeron) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: HeapObjectAndCode) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: *mut MutablePage) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Scavenger_ScavengedObjectListEntry) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        Scavenger_ScavengedObjectListEntry::op_assign(Self::entry(this, v_1 as usize), &raw const e);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_EphemeronHashTable) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_EphemeronHashTable) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_HeapObject) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_JSFunction) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_JSWeakRef) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_SharedFunctionInfo) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_TransitionArray) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: Tagged_WeakCell) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: HeapObjectAndSlot) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: TrustedObjectAndSlot) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }
}

impl Worklist_void_ptr_ptr_256_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut *mut *const rt::c_void) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_TraceDescriptor_512_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut TraceDescriptor) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut *mut HeapObjectHeader) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut *mut HeapObjectHeader) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut MarkingWorklists_ConcurrentMarkingBailoutItem) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_EphemeronPairItem_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut MarkingWorklists_EphemeronPairItem) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_WeakCallbackItem_16_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut MarkingWorklists_WeakCallbackItem) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_WeakCallbackItem_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut MarkingWorklists_WeakCallbackItem) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_DispatchHandleAndCode_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut DispatchHandleAndCode) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Ephemeron_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Ephemeron) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_HeapObjectAndCode_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut HeapObjectAndCode) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_MutablePage_ptr_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut *mut MutablePage) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_ScavengedObjectListEntry_256_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Scavenger_ScavengedObjectListEntry) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        Scavenger_ScavengedObjectListEntry::op_assign(e, Self::entry(this, (*this).base.index_ as usize));
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_EphemeronHashTable) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_EphemeronHashTable) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_HeapObject_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_HeapObject) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_JSFunction_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_JSFunction) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_JSWeakRef_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_JSWeakRef) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_SharedFunctionInfo) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_TransitionArray_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_TransitionArray) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_WeakCell_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut Tagged_WeakCell) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_HeapObjectAndSlot_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut HeapObjectAndSlot) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_TrustedObjectAndSlot_64_Segment {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut TrustedObjectAndSlot) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Segment {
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

// A thread-local on a given worklist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_void_ptr_ptr_256_Local {
    pub worklist_: *mut Worklist_void_ptr_ptr_256,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_void_ptr_ptr_256_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_void_ptr_ptr_256_Local) { Worklist_void_ptr_ptr_256_Local::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_TraceDescriptor_512_Local {
    pub worklist_: *mut Worklist_TraceDescriptor_512,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectHeader_ptr_16_Local {
    pub worklist_: *mut Worklist_HeapObjectHeader_ptr_16,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectHeader_ptr_64_Local {
    pub worklist_: *mut Worklist_HeapObjectHeader_ptr_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub worklist_: *mut Worklist_ConcurrentMarkingBailoutItem_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_EphemeronPairItem_64_Local {
    pub worklist_: *mut Worklist_EphemeronPairItem_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_WeakCallbackItem_16_Local {
    pub worklist_: *mut Worklist_WeakCallbackItem_16,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_WeakCallbackItem_64_Local {
    pub worklist_: *mut Worklist_WeakCallbackItem_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_WeakCallbackItem_64_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_WeakCallbackItem_64_Local) { Worklist_WeakCallbackItem_64_Local::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_DispatchHandleAndCode_64_Local {
    pub worklist_: *mut Worklist_DispatchHandleAndCode_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Ephemeron_64_Local {
    pub worklist_: *mut Worklist_Ephemeron_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectAndCode_64_Local {
    pub worklist_: *mut Worklist_HeapObjectAndCode_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_MutablePage_ptr_64_Local {
    pub worklist_: *mut Worklist_MutablePage_ptr_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_MutablePage_ptr_64_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_MutablePage_ptr_64_Local) { Worklist_MutablePage_ptr_64_Local::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_ScavengedObjectListEntry_256_Local {
    pub worklist_: *mut Worklist_ScavengedObjectListEntry_256,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_EphemeronHashTable_128_Local {
    pub worklist_: *mut Worklist_Tagged_EphemeronHashTable_128,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Tagged_EphemeronHashTable_128_Local) {
        Worklist_Tagged_EphemeronHashTable_128_Local::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_EphemeronHashTable_64_Local {
    pub worklist_: *mut Worklist_Tagged_EphemeronHashTable_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_HeapObject_64_Local {
    pub worklist_: *mut Worklist_Tagged_HeapObject_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_JSFunction_64_Local {
    pub worklist_: *mut Worklist_Tagged_JSFunction_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_JSWeakRef_64_Local {
    pub worklist_: *mut Worklist_Tagged_JSWeakRef_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_Tagged_JSWeakRef_64_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Tagged_JSWeakRef_64_Local) { Worklist_Tagged_JSWeakRef_64_Local::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_SharedFunctionInfo_64_Local {
    pub worklist_: *mut Worklist_Tagged_SharedFunctionInfo_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_TransitionArray_64_Local {
    pub worklist_: *mut Worklist_Tagged_TransitionArray_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Tagged_WeakCell_64_Local {
    pub worklist_: *mut Worklist_Tagged_WeakCell_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_Tagged_WeakCell_64_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Tagged_WeakCell_64_Local) { Worklist_Tagged_WeakCell_64_Local::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_HeapObjectAndSlot_64_Local {
    pub worklist_: *mut Worklist_HeapObjectAndSlot_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_TrustedObjectAndSlot_64_Local {
    pub worklist_: *mut Worklist_TrustedObjectAndSlot_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl Worklist_Tagged_HeapObject_64_Local {
    // Moving needs to specify whether the `worklist_` pointer is preserved or
    // not.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).worklist_ = (*other).worklist_;
        (*this).push_segment_ = std::ptr::null_mut::<SegmentBase>();
        (*this).pop_segment_ = std::ptr::null_mut::<SegmentBase>();
        swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*other).push_segment_);
        swap_SegmentBase_ptr(&raw mut (*this).pop_segment_, &raw mut (*other).pop_segment_);
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline]
    pub unsafe fn PushSegmentSize(this: *const Self) -> usize { (*(*this).push_segment_).Size() }
}

impl Worklist_void_ptr_ptr_256_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_void_ptr_ptr_256_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_void_ptr_ptr_256_Segment::Create(256)
    }
}

impl Worklist_TraceDescriptor_512_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_TraceDescriptor_512_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_TraceDescriptor_512_Segment::Create(512)
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_HeapObjectHeader_ptr_16_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_HeapObjectHeader_ptr_16_Segment::Create(16)
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_HeapObjectHeader_ptr_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_HeapObjectHeader_ptr_64_Segment::Create(64)
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_ConcurrentMarkingBailoutItem_64_Segment::Create(64)
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_EphemeronPairItem_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_EphemeronPairItem_64_Segment::Create(64)
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_WeakCallbackItem_16_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_WeakCallbackItem_16_Segment::Create(16)
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_WeakCallbackItem_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_WeakCallbackItem_64_Segment::Create(64)
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_DispatchHandleAndCode_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_DispatchHandleAndCode_64_Segment::Create(64)
    }
}

impl Worklist_Ephemeron_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Ephemeron_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Ephemeron_64_Segment::Create(64)
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_HeapObjectAndCode_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_HeapObjectAndCode_64_Segment::Create(64)
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_MutablePage_ptr_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_MutablePage_ptr_64_Segment::Create(64)
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_ScavengedObjectListEntry_256_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_ScavengedObjectListEntry_256_Segment::Create(256)
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_EphemeronHashTable_128_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_EphemeronHashTable_128_Segment::Create(128)
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_EphemeronHashTable_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_EphemeronHashTable_64_Segment::Create(64)
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_HeapObject_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_HeapObject_64_Segment::Create(64)
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_JSFunction_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_JSFunction_64_Segment::Create(64)
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_JSWeakRef_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_JSWeakRef_64_Segment::Create(64)
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_SharedFunctionInfo_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_SharedFunctionInfo_64_Segment::Create(64)
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_TransitionArray_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_TransitionArray_64_Segment::Create(64)
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_Tagged_WeakCell_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_Tagged_WeakCell_64_Segment::Create(64)
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_HeapObjectAndSlot_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_HeapObjectAndSlot_64_Segment::Create(64)
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_TrustedObjectAndSlot_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_TrustedObjectAndSlot_64_Segment::Create(64)
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_void_ptr_ptr_256_Segment::Delete(segment as *mut Worklist_void_ptr_ptr_256_Segment);
    }
}

impl Worklist_TraceDescriptor_512_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_TraceDescriptor_512_Segment::Delete(segment as *mut Worklist_TraceDescriptor_512_Segment);
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_HeapObjectHeader_ptr_16_Segment::Delete(segment as *mut Worklist_HeapObjectHeader_ptr_16_Segment);
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_HeapObjectHeader_ptr_64_Segment::Delete(segment as *mut Worklist_HeapObjectHeader_ptr_64_Segment);
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_ConcurrentMarkingBailoutItem_64_Segment::Delete(
            segment as *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment,
        );
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_EphemeronPairItem_64_Segment::Delete(segment as *mut Worklist_EphemeronPairItem_64_Segment);
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_WeakCallbackItem_16_Segment::Delete(segment as *mut Worklist_WeakCallbackItem_16_Segment);
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_WeakCallbackItem_64_Segment::Delete(segment as *mut Worklist_WeakCallbackItem_64_Segment);
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_DispatchHandleAndCode_64_Segment::Delete(segment as *mut Worklist_DispatchHandleAndCode_64_Segment);
    }
}

impl Worklist_Ephemeron_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Ephemeron_64_Segment::Delete(segment as *mut Worklist_Ephemeron_64_Segment);
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_HeapObjectAndCode_64_Segment::Delete(segment as *mut Worklist_HeapObjectAndCode_64_Segment);
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_MutablePage_ptr_64_Segment::Delete(segment as *mut Worklist_MutablePage_ptr_64_Segment);
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_ScavengedObjectListEntry_256_Segment::Delete(
            segment as *mut Worklist_ScavengedObjectListEntry_256_Segment,
        );
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_EphemeronHashTable_128_Segment::Delete(
            segment as *mut Worklist_Tagged_EphemeronHashTable_128_Segment,
        );
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_EphemeronHashTable_64_Segment::Delete(
            segment as *mut Worklist_Tagged_EphemeronHashTable_64_Segment,
        );
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_HeapObject_64_Segment::Delete(segment as *mut Worklist_Tagged_HeapObject_64_Segment);
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_JSFunction_64_Segment::Delete(segment as *mut Worklist_Tagged_JSFunction_64_Segment);
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_JSWeakRef_64_Segment::Delete(segment as *mut Worklist_Tagged_JSWeakRef_64_Segment);
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_SharedFunctionInfo_64_Segment::Delete(
            segment as *mut Worklist_Tagged_SharedFunctionInfo_64_Segment,
        );
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_TransitionArray_64_Segment::Delete(segment as *mut Worklist_Tagged_TransitionArray_64_Segment);
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_Tagged_WeakCell_64_Segment::Delete(segment as *mut Worklist_Tagged_WeakCell_64_Segment);
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_HeapObjectAndSlot_64_Segment::Delete(segment as *mut Worklist_HeapObjectAndSlot_64_Segment);
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_TrustedObjectAndSlot_64_Segment::Delete(segment as *mut Worklist_TrustedObjectAndSlot_64_Segment);
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_void_ptr_ptr_256_Segment {
        (*this).push_segment_ as *mut Worklist_void_ptr_ptr_256_Segment
    }
}

impl Worklist_TraceDescriptor_512_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_TraceDescriptor_512_Segment {
        (*this).push_segment_ as *mut Worklist_TraceDescriptor_512_Segment
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_16_Segment {
        (*this).push_segment_ as *mut Worklist_HeapObjectHeader_ptr_16_Segment
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_64_Segment {
        (*this).push_segment_ as *mut Worklist_HeapObjectHeader_ptr_64_Segment
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment {
        (*this).push_segment_ as *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_EphemeronPairItem_64_Segment {
        (*this).push_segment_ as *mut Worklist_EphemeronPairItem_64_Segment
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_WeakCallbackItem_16_Segment {
        (*this).push_segment_ as *mut Worklist_WeakCallbackItem_16_Segment
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_WeakCallbackItem_64_Segment {
        (*this).push_segment_ as *mut Worklist_WeakCallbackItem_64_Segment
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_DispatchHandleAndCode_64_Segment {
        (*this).push_segment_ as *mut Worklist_DispatchHandleAndCode_64_Segment
    }
}

impl Worklist_Ephemeron_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Ephemeron_64_Segment {
        (*this).push_segment_ as *mut Worklist_Ephemeron_64_Segment
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_HeapObjectAndCode_64_Segment {
        (*this).push_segment_ as *mut Worklist_HeapObjectAndCode_64_Segment
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_MutablePage_ptr_64_Segment {
        (*this).push_segment_ as *mut Worklist_MutablePage_ptr_64_Segment
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_ScavengedObjectListEntry_256_Segment {
        (*this).push_segment_ as *mut Worklist_ScavengedObjectListEntry_256_Segment
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_EphemeronHashTable_128_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_EphemeronHashTable_128_Segment
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_EphemeronHashTable_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_EphemeronHashTable_64_Segment
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_HeapObject_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_HeapObject_64_Segment
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_JSFunction_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_JSFunction_64_Segment
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_JSWeakRef_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_JSWeakRef_64_Segment
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_SharedFunctionInfo_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_SharedFunctionInfo_64_Segment
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_TransitionArray_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_TransitionArray_64_Segment
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_Tagged_WeakCell_64_Segment {
        (*this).push_segment_ as *mut Worklist_Tagged_WeakCell_64_Segment
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_HeapObjectAndSlot_64_Segment {
        (*this).push_segment_ as *mut Worklist_HeapObjectAndSlot_64_Segment
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_TrustedObjectAndSlot_64_Segment {
        (*this).push_segment_ as *mut Worklist_TrustedObjectAndSlot_64_Segment
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_void_ptr_ptr_256_Segment {
        (*this).pop_segment_ as *mut Worklist_void_ptr_ptr_256_Segment
    }
}

impl Worklist_TraceDescriptor_512_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_TraceDescriptor_512_Segment {
        (*this).pop_segment_ as *mut Worklist_TraceDescriptor_512_Segment
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_16_Segment {
        (*this).pop_segment_ as *mut Worklist_HeapObjectHeader_ptr_16_Segment
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_64_Segment {
        (*this).pop_segment_ as *mut Worklist_HeapObjectHeader_ptr_64_Segment
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment {
        (*this).pop_segment_ as *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_EphemeronPairItem_64_Segment {
        (*this).pop_segment_ as *mut Worklist_EphemeronPairItem_64_Segment
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_WeakCallbackItem_16_Segment {
        (*this).pop_segment_ as *mut Worklist_WeakCallbackItem_16_Segment
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_WeakCallbackItem_64_Segment {
        (*this).pop_segment_ as *mut Worklist_WeakCallbackItem_64_Segment
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_DispatchHandleAndCode_64_Segment {
        (*this).pop_segment_ as *mut Worklist_DispatchHandleAndCode_64_Segment
    }
}

impl Worklist_Ephemeron_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Ephemeron_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Ephemeron_64_Segment
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_HeapObjectAndCode_64_Segment {
        (*this).pop_segment_ as *mut Worklist_HeapObjectAndCode_64_Segment
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_MutablePage_ptr_64_Segment {
        (*this).pop_segment_ as *mut Worklist_MutablePage_ptr_64_Segment
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_ScavengedObjectListEntry_256_Segment {
        (*this).pop_segment_ as *mut Worklist_ScavengedObjectListEntry_256_Segment
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_EphemeronHashTable_128_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_EphemeronHashTable_128_Segment
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_EphemeronHashTable_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_EphemeronHashTable_64_Segment
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_HeapObject_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_HeapObject_64_Segment
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_JSFunction_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_JSFunction_64_Segment
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_JSWeakRef_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_JSWeakRef_64_Segment
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_SharedFunctionInfo_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_SharedFunctionInfo_64_Segment
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_TransitionArray_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_TransitionArray_64_Segment
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_Tagged_WeakCell_64_Segment {
        (*this).pop_segment_ as *mut Worklist_Tagged_WeakCell_64_Segment
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_HeapObjectAndSlot_64_Segment {
        (*this).pop_segment_ as *mut Worklist_HeapObjectAndSlot_64_Segment
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_TrustedObjectAndSlot_64_Segment {
        (*this).pop_segment_ as *mut Worklist_TrustedObjectAndSlot_64_Segment
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    pub unsafe fn new(worklist: *mut Worklist_void_ptr_ptr_256) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn new(worklist: *mut Worklist_TraceDescriptor_512) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn new(worklist: *mut Worklist_HeapObjectHeader_ptr_16) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_HeapObjectHeader_ptr_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_ConcurrentMarkingBailoutItem_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_EphemeronPairItem_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    pub unsafe fn new(worklist: *mut Worklist_WeakCallbackItem_16) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_WeakCallbackItem_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_DispatchHandleAndCode_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Ephemeron_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_HeapObjectAndCode_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_MutablePage_ptr_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    pub unsafe fn new(worklist: *mut Worklist_ScavengedObjectListEntry_256) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_EphemeronHashTable_128) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_EphemeronHashTable_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_HeapObject_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_JSFunction_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_JSWeakRef_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_SharedFunctionInfo_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_TransitionArray_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_Tagged_WeakCell_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_HeapObjectAndSlot_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    pub unsafe fn new(worklist: *mut Worklist_TrustedObjectAndSlot_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
        }
    }
}

impl Worklist_void_ptr_ptr_256_Local {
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
}

impl Worklist_TraceDescriptor_512_Local {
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
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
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
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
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
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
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
}

impl Worklist_EphemeronPairItem_64_Local {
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
}

impl Worklist_WeakCallbackItem_16_Local {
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
}

impl Worklist_WeakCallbackItem_64_Local {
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
}

impl Worklist_DispatchHandleAndCode_64_Local {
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
}

impl Worklist_Ephemeron_64_Local {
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
}

impl Worklist_HeapObjectAndCode_64_Local {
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
}

impl Worklist_MutablePage_ptr_64_Local {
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
}

impl Worklist_ScavengedObjectListEntry_256_Local {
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
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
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
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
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
}

impl Worklist_Tagged_HeapObject_64_Local {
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
}

impl Worklist_Tagged_JSFunction_64_Local {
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
}

impl Worklist_Tagged_JSWeakRef_64_Local {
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
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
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
}

impl Worklist_Tagged_TransitionArray_64_Local {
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
}

impl Worklist_Tagged_WeakCell_64_Local {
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
}

impl Worklist_HeapObjectAndSlot_64_Local {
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
}

impl Worklist_TrustedObjectAndSlot_64_Local {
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
}

impl Worklist_void_ptr_ptr_256_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: *mut *const rt::c_void) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_void_ptr_ptr_256_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_TraceDescriptor_512_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: TraceDescriptor) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_TraceDescriptor_512_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: *mut HeapObjectHeader) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_HeapObjectHeader_ptr_16_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: *mut HeapObjectHeader) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_HeapObjectHeader_ptr_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: MarkingWorklists_ConcurrentMarkingBailoutItem) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_ConcurrentMarkingBailoutItem_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: MarkingWorklists_EphemeronPairItem) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_EphemeronPairItem_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: MarkingWorklists_WeakCallbackItem) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_WeakCallbackItem_16_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: MarkingWorklists_WeakCallbackItem) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_WeakCallbackItem_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: DispatchHandleAndCode) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_DispatchHandleAndCode_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Ephemeron_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Ephemeron) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Ephemeron_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: HeapObjectAndCode) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_HeapObjectAndCode_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: *mut MutablePage) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_MutablePage_ptr_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Scavenger_ScavengedObjectListEntry) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_ScavengedObjectListEntry_256_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_EphemeronHashTable) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_EphemeronHashTable_128_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_EphemeronHashTable) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_EphemeronHashTable_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_HeapObject) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_HeapObject_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_JSFunction) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_JSFunction_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_JSWeakRef) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_JSWeakRef_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_SharedFunctionInfo) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_SharedFunctionInfo_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_TransitionArray) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_TransitionArray_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: Tagged_WeakCell) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_Tagged_WeakCell_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: HeapObjectAndSlot) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_HeapObjectAndSlot_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, entry: TrustedObjectAndSlot) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_TrustedObjectAndSlot_64_Segment::Push(Self::push_segment(this), entry);
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut *mut *const rt::c_void) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_void_ptr_ptr_256_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_TraceDescriptor_512_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut TraceDescriptor) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_TraceDescriptor_512_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut *mut HeapObjectHeader) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_HeapObjectHeader_ptr_16_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut *mut HeapObjectHeader) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_HeapObjectHeader_ptr_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut MarkingWorklists_ConcurrentMarkingBailoutItem) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_ConcurrentMarkingBailoutItem_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut MarkingWorklists_EphemeronPairItem) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_EphemeronPairItem_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut MarkingWorklists_WeakCallbackItem) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_WeakCallbackItem_16_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut MarkingWorklists_WeakCallbackItem) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_WeakCallbackItem_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut DispatchHandleAndCode) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_DispatchHandleAndCode_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Ephemeron_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Ephemeron) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Ephemeron_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut HeapObjectAndCode) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_HeapObjectAndCode_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut *mut MutablePage) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_MutablePage_ptr_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Scavenger_ScavengedObjectListEntry) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_ScavengedObjectListEntry_256_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_EphemeronHashTable) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_EphemeronHashTable_128_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_EphemeronHashTable) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_EphemeronHashTable_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_HeapObject) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_HeapObject_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_JSFunction) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_JSFunction_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_JSWeakRef) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_JSWeakRef_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_SharedFunctionInfo) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_SharedFunctionInfo_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_TransitionArray) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_TransitionArray_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut Tagged_WeakCell) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_Tagged_WeakCell_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut HeapObjectAndSlot) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_HeapObjectAndSlot_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut TrustedObjectAndSlot) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_TrustedObjectAndSlot_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn IsLocalAndGlobalEmpty(this: *const Self) -> bool {
        Self::IsLocalEmpty(this) && Self::IsGlobalEmpty(this)
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool { Worklist_TraceDescriptor_512::IsEmpty((*this).worklist_) }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool {
        Worklist_HeapObjectHeader_ptr_16::IsEmpty((*this).worklist_)
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool {
        Worklist_HeapObjectHeader_ptr_64::IsEmpty((*this).worklist_)
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool {
        Worklist_ConcurrentMarkingBailoutItem_64::IsEmpty((*this).worklist_)
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool { Worklist_EphemeronPairItem_64::IsEmpty((*this).worklist_) }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool { Worklist_Ephemeron_64::IsEmpty((*this).worklist_) }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool {
        Worklist_ScavengedObjectListEntry_256::IsEmpty((*this).worklist_)
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn IsGlobalEmpty(this: *const Self) -> bool { Worklist_Tagged_HeapObject_64::IsEmpty((*this).worklist_) }
}

impl Worklist_void_ptr_ptr_256_Local {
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
}

impl Worklist_TraceDescriptor_512_Local {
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
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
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
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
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
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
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
}

impl Worklist_EphemeronPairItem_64_Local {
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
}

impl Worklist_WeakCallbackItem_16_Local {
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
}

impl Worklist_WeakCallbackItem_64_Local {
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
}

impl Worklist_DispatchHandleAndCode_64_Local {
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
}

impl Worklist_Ephemeron_64_Local {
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
}

impl Worklist_HeapObjectAndCode_64_Local {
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
}

impl Worklist_MutablePage_ptr_64_Local {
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
}

impl Worklist_ScavengedObjectListEntry_256_Local {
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
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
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
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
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
}

impl Worklist_Tagged_HeapObject_64_Local {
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
}

impl Worklist_Tagged_JSFunction_64_Local {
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
}

impl Worklist_Tagged_JSWeakRef_64_Local {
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
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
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
}

impl Worklist_Tagged_TransitionArray_64_Local {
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
}

impl Worklist_Tagged_WeakCell_64_Local {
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
}

impl Worklist_HeapObjectAndSlot_64_Local {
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
}

impl Worklist_TrustedObjectAndSlot_64_Local {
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
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        Worklist_EphemeronPairItem_64::Merge((*this).worklist_, (*other).worklist_);
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        Worklist_Tagged_HeapObject_64::Merge((*this).worklist_, (*other).worklist_);
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_void_ptr_ptr_256::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_TraceDescriptor_512::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectHeader_ptr_16::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectHeader_ptr_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_ConcurrentMarkingBailoutItem_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_EphemeronPairItem_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_WeakCallbackItem_16::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_WeakCallbackItem_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_DispatchHandleAndCode_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Ephemeron_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectAndCode_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_MutablePage_ptr_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_ScavengedObjectListEntry_256::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_EphemeronHashTable_128::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_EphemeronHashTable_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_HeapObject_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_JSFunction_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_JSWeakRef_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_SharedFunctionInfo_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_TransitionArray_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_WeakCell_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectAndSlot_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    pub unsafe fn PublishPushSegment(this: *mut Self) {
        if (*this).push_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_TrustedObjectAndSlot_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_void_ptr_ptr_256::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_TraceDescriptor_512::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectHeader_ptr_16::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectHeader_ptr_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_ConcurrentMarkingBailoutItem_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_EphemeronPairItem_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_WeakCallbackItem_16::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_WeakCallbackItem_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_DispatchHandleAndCode_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Ephemeron_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectAndCode_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_MutablePage_ptr_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_ScavengedObjectListEntry_256::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_EphemeronHashTable_128::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_EphemeronHashTable_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_HeapObject_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_JSFunction_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_JSWeakRef_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_SharedFunctionInfo_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_TransitionArray_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_Tagged_WeakCell_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_HeapObjectAndSlot_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_TrustedObjectAndSlot_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }
}

impl Worklist_void_ptr_ptr_256_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_void_ptr_ptr_256::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_void_ptr_ptr_256_Segment =
            std::ptr::null_mut::<Worklist_void_ptr_ptr_256_Segment>();
        if Worklist_void_ptr_ptr_256::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_TraceDescriptor_512_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_TraceDescriptor_512::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_TraceDescriptor_512_Segment =
            std::ptr::null_mut::<Worklist_TraceDescriptor_512_Segment>();
        if Worklist_TraceDescriptor_512::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_HeapObjectHeader_ptr_16_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_HeapObjectHeader_ptr_16::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_HeapObjectHeader_ptr_16_Segment =
            std::ptr::null_mut::<Worklist_HeapObjectHeader_ptr_16_Segment>();
        if Worklist_HeapObjectHeader_ptr_16::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_HeapObjectHeader_ptr_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_HeapObjectHeader_ptr_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_HeapObjectHeader_ptr_64_Segment =
            std::ptr::null_mut::<Worklist_HeapObjectHeader_ptr_64_Segment>();
        if Worklist_HeapObjectHeader_ptr_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_ConcurrentMarkingBailoutItem_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_ConcurrentMarkingBailoutItem_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_ConcurrentMarkingBailoutItem_64_Segment =
            std::ptr::null_mut::<Worklist_ConcurrentMarkingBailoutItem_64_Segment>();
        if Worklist_ConcurrentMarkingBailoutItem_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_EphemeronPairItem_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_EphemeronPairItem_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_EphemeronPairItem_64_Segment =
            std::ptr::null_mut::<Worklist_EphemeronPairItem_64_Segment>();
        if Worklist_EphemeronPairItem_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_WeakCallbackItem_16_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_WeakCallbackItem_16::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_WeakCallbackItem_16_Segment =
            std::ptr::null_mut::<Worklist_WeakCallbackItem_16_Segment>();
        if Worklist_WeakCallbackItem_16::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_WeakCallbackItem_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_WeakCallbackItem_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_WeakCallbackItem_64_Segment =
            std::ptr::null_mut::<Worklist_WeakCallbackItem_64_Segment>();
        if Worklist_WeakCallbackItem_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_DispatchHandleAndCode_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_DispatchHandleAndCode_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_DispatchHandleAndCode_64_Segment =
            std::ptr::null_mut::<Worklist_DispatchHandleAndCode_64_Segment>();
        if Worklist_DispatchHandleAndCode_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Ephemeron_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Ephemeron_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Ephemeron_64_Segment = std::ptr::null_mut::<Worklist_Ephemeron_64_Segment>();
        if Worklist_Ephemeron_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_HeapObjectAndCode_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_HeapObjectAndCode_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_HeapObjectAndCode_64_Segment =
            std::ptr::null_mut::<Worklist_HeapObjectAndCode_64_Segment>();
        if Worklist_HeapObjectAndCode_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_MutablePage_ptr_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_MutablePage_ptr_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_MutablePage_ptr_64_Segment =
            std::ptr::null_mut::<Worklist_MutablePage_ptr_64_Segment>();
        if Worklist_MutablePage_ptr_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_ScavengedObjectListEntry_256_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_ScavengedObjectListEntry_256::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_ScavengedObjectListEntry_256_Segment =
            std::ptr::null_mut::<Worklist_ScavengedObjectListEntry_256_Segment>();
        if Worklist_ScavengedObjectListEntry_256::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_EphemeronHashTable_128_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_EphemeronHashTable_128::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_EphemeronHashTable_128_Segment =
            std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_128_Segment>();
        if Worklist_Tagged_EphemeronHashTable_128::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_EphemeronHashTable_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_EphemeronHashTable_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_EphemeronHashTable_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_EphemeronHashTable_64_Segment>();
        if Worklist_Tagged_EphemeronHashTable_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_HeapObject_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_HeapObject_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_HeapObject_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_HeapObject_64_Segment>();
        if Worklist_Tagged_HeapObject_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_JSFunction_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_JSFunction_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_JSFunction_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_JSFunction_64_Segment>();
        if Worklist_Tagged_JSFunction_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_JSWeakRef_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_JSWeakRef_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_JSWeakRef_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_JSWeakRef_64_Segment>();
        if Worklist_Tagged_JSWeakRef_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_SharedFunctionInfo_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_SharedFunctionInfo_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_SharedFunctionInfo_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_SharedFunctionInfo_64_Segment>();
        if Worklist_Tagged_SharedFunctionInfo_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_TransitionArray_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_TransitionArray_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_TransitionArray_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_TransitionArray_64_Segment>();
        if Worklist_Tagged_TransitionArray_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_Tagged_WeakCell_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_Tagged_WeakCell_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_Tagged_WeakCell_64_Segment =
            std::ptr::null_mut::<Worklist_Tagged_WeakCell_64_Segment>();
        if Worklist_Tagged_WeakCell_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_HeapObjectAndSlot_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_HeapObjectAndSlot_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_HeapObjectAndSlot_64_Segment =
            std::ptr::null_mut::<Worklist_HeapObjectAndSlot_64_Segment>();
        if Worklist_HeapObjectAndSlot_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}

impl Worklist_TrustedObjectAndSlot_64_Local {
    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_TrustedObjectAndSlot_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_TrustedObjectAndSlot_64_Segment =
            std::ptr::null_mut::<Worklist_TrustedObjectAndSlot_64_Segment>();
        if Worklist_TrustedObjectAndSlot_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }
}
