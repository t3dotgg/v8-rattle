// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.h

use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::{FatalOOM, V8_Fatal, oom_type};
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::platform::memory::{AllocateAtLeast_i8, AllocationResult_i8_ptr};
use crate::src::copies::lib::__utility::swap::swap_SegmentBase_ptr;
use crate::src::heap::base::worklist::{SegmentBase, WorklistBase};
use crate::test_::common::copies::lib::__utility::exchange::exchange_Segment_ptr_mutrtcvoid;
use crate::test_::unittests::heap::base::worklist_unittest::{
    SomeObject, WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda, WorkListTest_GlobalUpdate_Test_TestBody_Lambda,
    WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda, WorkListTest_SegmentUpdate_Test_TestBody_Lambda,
};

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
pub struct Worklist_SomeObject_ptr_64 {
    pub lock_: Mutex,
    pub top_: *mut Worklist_SomeObject_ptr_64_Segment,
    pub size_: atomic_usize,
}

impl rt::Destroy for Worklist_SomeObject_ptr_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_SomeObject_ptr_64) { Worklist_SomeObject_ptr_64::dtor(this) }
}

impl Worklist_SomeObject_ptr_64 {
    pub const kMinSegmentSize: i32 = 64;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).top_ = std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
        (*this).size_ = atomic_usize::new_usize(0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::IsEmpty(this), V8_Fatal, c"IsEmpty()");
        Mutex::dtor(&raw mut (*this).lock_);
    }

    pub unsafe fn Push(this: *mut Self, segment: *mut Worklist_SomeObject_ptr_64_Segment) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        Worklist_SomeObject_ptr_64_Segment::set_next(segment, (*this).top_);
        (*this).top_ = segment;
        __atomic_base_usize_1::fetch_add(&raw mut (*this).size_.base, 1, memory_order_relaxed);
    }

    pub unsafe fn Pop(this: *mut Self, segment: *mut *mut Worklist_SomeObject_ptr_64_Segment) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        if (*this).top_.is_null() {
            return false;
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_relaxed);
        *segment = (*this).top_;
        (*this).top_ = (*(*this).top_).next();
        true
    }

    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::Size(this) == 0 }

    pub unsafe fn Size(this: *const Self) -> usize {
        // It is safe to read |size_| without a lock since this variable is
        // atomic, keeping in mind that threads may not immediately see the new
        // value when it is updated.
        __atomic_base_usize_0::load(&raw const (*this).size_.base.base, memory_order_relaxed)
    }

    pub unsafe fn Clear(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        __atomic_base_usize_0::store(&raw mut (*this).size_.base.base, 0, memory_order_relaxed);
        let mut current = (*this).top_;
        while !current.is_null() {
            let tmp = current;
            current = (*current).next();
            Worklist_SomeObject_ptr_64_Segment::Delete(tmp);
        }
        (*this).top_ = std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
    }

    pub unsafe fn base_Update_Lambda_Lambda_153_f0fa5(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        let mut prev: *mut Worklist_SomeObject_ptr_64_Segment =
            std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
        let mut current = (*this).top_;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            Worklist_SomeObject_ptr_64_Segment::base_Update_Lambda_Lambda_283_731d5(current, callback);
            if (*current).base.IsEmpty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top_ = (*current).next();
                } else {
                    Worklist_SomeObject_ptr_64_Segment::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                Worklist_SomeObject_ptr_64_Segment::Delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, num_deleted, memory_order_relaxed);
    }

    pub unsafe fn base_Update_Lambda_Lambda_153_27c15(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdate_Test_TestBody_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        let mut prev: *mut Worklist_SomeObject_ptr_64_Segment =
            std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
        let mut current = (*this).top_;
        let mut num_deleted: usize = 0;
        while !current.is_null() {
            Worklist_SomeObject_ptr_64_Segment::base_Update_Lambda_Lambda_283_4ecc0(current, callback);
            if (*current).base.IsEmpty() {
                num_deleted = num_deleted.wrapping_add(1);
                if prev.is_null() {
                    (*this).top_ = (*current).next();
                } else {
                    Worklist_SomeObject_ptr_64_Segment::set_next(prev, (*current).next());
                }
                let tmp = current;
                current = (*current).next();
                Worklist_SomeObject_ptr_64_Segment::Delete(tmp);
            } else {
                prev = current;
                current = (*current).next();
            }
        }
        __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, num_deleted, memory_order_relaxed);
    }

    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        let mut other_top = std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
        let mut other_size: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*other).lock_));
            if (*other).top_.is_null() {
                return;
            }
            other_top =
                exchange_Segment_ptr_mutrtcvoid(&raw mut (*other).top_, &mut std::ptr::null_mut::<rt::c_void>());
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
            Worklist_SomeObject_ptr_64_Segment::set_next(end, (*this).top_);
            (*this).top_ = other_top;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_SomeObject_ptr_64_Segment {
    pub base: SegmentBase,
    pub next_: *mut Worklist_SomeObject_ptr_64_Segment,
}

impl Worklist_SomeObject_ptr_64_Segment {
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

    #[inline]
    pub unsafe fn Delete(segment: *mut Self) { Free(segment as *mut rt::c_void); }

    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next_ }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, segment: *mut Self) { (*this).next_ = segment; }

    #[inline]
    pub unsafe fn MallocSizeForCapacity(num_entries: usize) -> usize {
        size_of::<Self>().wrapping_add(size_of::<*mut SomeObject>().wrapping_mul(num_entries))
    }

    #[inline]
    pub unsafe fn CapacityForMallocSize(malloc_size: usize) -> usize {
        malloc_size.wrapping_sub(size_of::<Self>()) / size_of::<*mut SomeObject>()
    }

    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { base: SegmentBase::new(capacity as u16), next_: std::ptr::null_mut::<Self>() }
    }

    #[inline]
    pub unsafe fn entry(this: *mut Self, index: usize) -> *mut *mut SomeObject {
        (this.add(1) as *mut *mut SomeObject).add(index)
    }

    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, e: *mut SomeObject) {
        let v_1 = (*this).base.index_;
        (*this).base.index_ = v_1.wrapping_add(1);
        *Self::entry(this, v_1 as usize) = e;
    }

    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, e: *mut *mut SomeObject) {
        (*this).base.index_ = (*this).base.index_.wrapping_sub(1);
        *e = *Self::entry(this, (*this).base.index_ as usize);
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_731d5(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        for i in 0..(*this).base.index_ as usize {
            if WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
        }
        (*this).base.index_ = new_index as u16;
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_4ecc0(
        this: *mut Self,
        callback: WorkListTest_GlobalUpdate_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        let mut i: usize = 0;
        while i < (*this).base.index_ as usize {
            if WorkListTest_GlobalUpdate_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        (*this).base.index_ = new_index as u16;
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_cd5cc(
        this: *mut Self,
        callback: WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        for i in 0..(*this).base.index_ as usize {
            if WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
        }
        (*this).base.index_ = new_index as u16;
    }

    pub unsafe fn base_Update_Lambda_Lambda_283_1061c(
        this: *mut Self,
        callback: WorkListTest_SegmentUpdate_Test_TestBody_Lambda,
    ) {
        let mut new_index: usize = 0;
        let mut i: usize = 0;
        while i < (*this).base.index_ as usize {
            if WorkListTest_SegmentUpdate_Test_TestBody_Lambda::call(
                &raw const callback,
                *Self::entry(this, i),
                Self::entry(this, new_index),
            ) {
                new_index = new_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        (*this).base.index_ = new_index as u16;
    }
}

// A thread-local on a given worklist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_SomeObject_ptr_64_Local {
    pub worklist_: *mut Worklist_SomeObject_ptr_64,
    pub push_segment_: *mut SegmentBase,
    pub pop_segment_: *mut SegmentBase,
}

impl rt::Destroy for Worklist_SomeObject_ptr_64_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_SomeObject_ptr_64_Local) { Worklist_SomeObject_ptr_64_Local::dtor(this) }
}

impl Worklist_SomeObject_ptr_64_Local {
    #[inline]
    pub unsafe fn NewSegment(this: *const Self) -> *mut Worklist_SomeObject_ptr_64_Segment {
        // Bottleneck for filtering in crash dumps.
        Worklist_SomeObject_ptr_64_Segment::Create(64)
    }

    #[inline]
    pub unsafe fn DeleteSegment(this: *const Self, segment: *mut SegmentBase) {
        if segment == SegmentBase::GetSentinelSegmentAddress() {
            return;
        }
        Worklist_SomeObject_ptr_64_Segment::Delete(segment as *mut Worklist_SomeObject_ptr_64_Segment);
    }

    #[inline]
    pub unsafe fn push_segment(this: *mut Self) -> *mut Worklist_SomeObject_ptr_64_Segment {
        (*this).push_segment_ as *mut Worklist_SomeObject_ptr_64_Segment
    }

    #[inline]
    pub unsafe fn pop_segment(this: *mut Self) -> *mut Worklist_SomeObject_ptr_64_Segment {
        (*this).pop_segment_ as *mut Worklist_SomeObject_ptr_64_Segment
    }

    pub unsafe fn new(worklist: *mut Worklist_SomeObject_ptr_64) -> Self {
        Self {
            worklist_: worklist,
            push_segment_: SegmentBase::GetSentinelSegmentAddress(),
            pop_segment_: SegmentBase::GetSentinelSegmentAddress(),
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
    pub unsafe fn Push(this: *mut Self, entry: *mut SomeObject) {
        if (*(*this).push_segment_).IsFull() {
            Self::PublishPushSegment(this);
            (*this).push_segment_ = Self::NewSegment(this) as *mut SegmentBase;
        }
        Worklist_SomeObject_ptr_64_Segment::Push(Self::push_segment(this), entry);
    }

    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self, entry: *mut *mut SomeObject) -> bool {
        if (*(*this).pop_segment_).IsEmpty() {
            if !(*(*this).push_segment_).IsEmpty() {
                swap_SegmentBase_ptr(&raw mut (*this).push_segment_, &raw mut (*this).pop_segment_);
            } else if !Self::StealPopSegment(this) {
                return false;
            }
        }
        Worklist_SomeObject_ptr_64_Segment::Pop(Self::pop_segment(this), entry);
        true
    }

    pub unsafe fn IsLocalEmpty(this: *const Self) -> bool {
        (*(*this).push_segment_).IsEmpty() && (*(*this).pop_segment_).IsEmpty()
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
            Worklist_SomeObject_ptr_64::Push((*this).worklist_, Self::push_segment(this));
        }
    }

    pub unsafe fn PublishPopSegment(this: *mut Self) {
        if (*this).pop_segment_ != SegmentBase::GetSentinelSegmentAddress() {
            Worklist_SomeObject_ptr_64::Push((*this).worklist_, Self::pop_segment(this));
        }
    }

    pub unsafe fn StealPopSegment(this: *mut Self) -> bool {
        if Worklist_SomeObject_ptr_64::IsEmpty((*this).worklist_) {
            return false;
        }
        let mut new_segment: *mut Worklist_SomeObject_ptr_64_Segment =
            std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>();
        if Worklist_SomeObject_ptr_64::Pop((*this).worklist_, &raw mut new_segment) {
            Self::DeleteSegment(this, (*this).pop_segment_);
            (*this).pop_segment_ = new_segment as *mut SegmentBase;
            return true;
        }
        false
    }

    pub unsafe fn Clear(this: *mut Self) {
        SegmentBase::Clear((*this).push_segment_);
        SegmentBase::Clear((*this).pop_segment_);
    }
}
