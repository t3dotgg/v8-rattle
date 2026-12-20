// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-allocator-inl.h, src/heap/heap-allocator.cc, src/heap/heap-allocator.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::{kNullAddress, kNullAddress_};
use crate::lib::__atomic::atomic::{
    __atomic_base_i32_0, __atomic_base_i32_1, __atomic_base_usize_0, atomic_i32, atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__atomic::support::__cxx_atomic_impl_i32;
use crate::lib::__atomic::support::c11::__cxx_atomic_base_impl_i32;
use crate::lib::__optional::optional::{__optional_destruct_base_i32_1, optional_i32, optional_usize};
use crate::src::base::functional::function_ref::base_FunctionRef_fn_1cb19;
use crate::src::base::logging::{CmpGTImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::assert_scope::AllowHeapAllocationInRelease;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, FIRST_SPACE, GarbageCollectionReason,
    IsSharedAllocationType, LAST_SPACE, NEW_SPACE, OLD_SPACE, allocation_type, garbage_collection_reason,
    kMaxRegularHeapObjectSize, kTaggedAligned, requested_gc_kind,
};
use crate::src::copies::lib::__optional::optional::optional_MainAllocator;
use crate::src::copies::lib::__vector::vector::vector_HeapObjectAllocationTracker_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::{Heap, HeapObjectAllocationTracker_vtable};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedTrustedLargeObjectSpace,
};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{MainAllocator, MainAllocator_kNewGeneration_, MainAllocator_kOldGeneration_};
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::spaces::{Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapCodeBlock};
use crate::src::init::v8::{V8, V8_kHeapOOM};
use crate::src::objects::casting::TryCast_LargePage_BasePage;
use crate::src::objects::tagged::Tagged_HeapObject;

impl HeapAllocator {
    #[inline(always)]
    pub unsafe fn MaxRegularHeapObjectSize(this: *const Self, allocation: AllocationType) -> i32 {
        if allocation == allocation_type::kCode {
            return (*this).max_regular_code_object_size_;
        }
        kMaxRegularHeapObjectSize
    }

    #[inline(always)]
    pub unsafe fn code_lo_space(this: *const Self) -> *mut CodeLargeObjectSpace {
        (*this).spaces_[9] as *mut CodeLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn lo_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).spaces_[8] as *mut OldLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn shared_lo_space(this: *const Self) -> *mut OldLargeObjectSpace { (*this).shared_lo_space_ }

    #[inline(always)]
    pub unsafe fn new_lo_space(this: *const Self) -> *mut NewLargeObjectSpace {
        (*this).spaces_[7] as *mut NewLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn read_only_space(this: *const Self) -> *mut ReadOnlySpace { (*this).read_only_space_ }

    #[inline(always)]
    pub unsafe fn trusted_lo_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).spaces_[12] as *mut OldLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn shared_trusted_lo_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).shared_trusted_lo_space_ as *mut OldLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn pending_large_object(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).pending_large_object_.base.base, memory_order_acquire)
    }

    #[inline(always)]
    pub unsafe fn CanAllocateInReadOnlySpace(this: *const Self) -> bool {
        ReadOnlySpace::writable(Self::read_only_space(this))
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_2(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 2 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 2) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 2, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 2 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 2 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_3(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 3 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 3) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 3, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 3 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 3 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_1(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 1 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 1) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 1, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 1 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 1 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_4(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 4 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 4) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 4, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 4 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 4 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_6(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 6 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 6) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 6, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 6 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 6 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_5(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 5 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 5) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 5, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 5 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 5 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_7(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 7 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 7) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 7, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 7 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 7 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_8(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 8 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 8) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 8, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 8 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 8 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw_0(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(AllowHeapAllocationInRelease::IsAllowed(), V8_Fatal, c"AllowHeapAllocationInRelease::IsAllowed()");
        if FlagValues::single_generation.value() && 0 == allocation_type::kYoung {
            return Self::AllocateRaw(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, 0) as usize;
        let large_object: bool = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, 0, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::base_new_u32_ref_d5f9d(size_in_bytes as u32);
            match 0 as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
                        regular_size_in_bytes,
                        kTaggedAligned,
                        origin,
                        hint,
                    );
                }
                allocation_type::kReadOnly => {
                    allocation = ReadOnlySpace::AllocateRaw(Self::read_only_space(this), size_in_bytes, alignment);
                }
                allocation_type::kSharedMap | allocation_type::kSharedOld => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        optional_MainAllocator::op_arrow(&raw mut (*this).shared_trusted_space_allocator_),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                _ => {}
            }
        }
        if allocation.To_HeapObject(&raw mut object) {
            if ShouldZapGarbage() && allocation_type::kCode == 0 {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                let range_1: *mut vector_HeapObjectAllocationTracker_ptr =
                    &raw mut (*(*this).heap_).allocation_trackers_;
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(range_1).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(range_1).__i_,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTracker_vtable)).AllocationEvent)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    #[inline(always)]
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        match type_ {
            allocation_type::kYoung => return Self::AllocateRaw_0(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kOld => return Self::AllocateRaw_1(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kCode => return Self::AllocateRaw_2(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kMap => return Self::AllocateRaw_3(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kReadOnly => return Self::AllocateRaw_4(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kSharedMap => return Self::AllocateRaw_6(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kSharedOld => return Self::AllocateRaw_5(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kTrusted => return Self::AllocateRaw_8(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kSharedTrusted => {
                return Self::AllocateRaw_7(this, size_in_bytes, origin, alignment, hint);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn AllocateRawWith_0(
        this: *mut Self,
        mut size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        let mut result = AllocationResult::new();
        let mut object = Tagged_HeapObject::new();
        size = size;
        if allocation == allocation_type::kYoung {
            result = Self::AllocateRaw_0(this, size, origin, alignment, hint);
            if result.To_HeapObject(&raw mut object) {
                return object;
            }
        } else if allocation == allocation_type::kOld {
            result = Self::AllocateRaw_1(this, size, origin, alignment, hint);
            if result.To_HeapObject(&raw mut object) {
                return object;
            }
        } else {
            result = Self::AllocateRaw(this, size, allocation, origin, alignment, hint);
            if result.To_HeapObject(&raw mut object) {
                return object;
            }
        }
        Self::AllocateRawSlowPath(this, 0, size, allocation, origin, alignment, hint)
    }

    #[inline(always)]
    pub unsafe fn AllocateRawWith_1(
        this: *mut Self,
        mut size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        let mut result = AllocationResult::new();
        let mut object = Tagged_HeapObject::new();
        size = size;
        if allocation == allocation_type::kYoung {
            result = Self::AllocateRaw_0(this, size, origin, alignment, hint);
            if result.To_HeapObject(&raw mut object) {
                return object;
            }
        } else if allocation == allocation_type::kOld {
            result = Self::AllocateRaw_1(this, size, origin, alignment, hint);
            if result.To_HeapObject(&raw mut object) {
                return object;
            }
        } else {
            result = Self::AllocateRaw(this, size, allocation, origin, alignment, hint);
            if result.To_HeapObject(&raw mut object) {
                return object;
            }
        }
        Self::AllocateRawSlowPath(this, 1, size, allocation, origin, alignment, hint)
    }

    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).pending_large_object_ = atomic_usize::new_usize(kNullAddress);
        (*this).local_heap_ = local_heap;
        (*this).heap_ = LocalHeap::heap(local_heap);
        (*this).young_pending_allocations_ = std::ptr::null_mut::<YoungPendingAllocations>();
        (*this).max_regular_code_object_size_ = 0;
        (*this).read_only_space_ = std::ptr::null_mut::<ReadOnlySpace>();
        optional_MainAllocator::ctor(&raw mut (*this).new_space_allocator_);
        optional_MainAllocator::ctor(&raw mut (*this).old_space_allocator_);
        optional_MainAllocator::ctor(&raw mut (*this).trusted_space_allocator_);
        optional_MainAllocator::ctor(&raw mut (*this).code_space_allocator_);
        optional_MainAllocator::ctor(&raw mut (*this).shared_space_allocator_);
        optional_MainAllocator::ctor(&raw mut (*this).shared_trusted_space_allocator_);
        (*this).shared_lo_space_ = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).shared_trusted_lo_space_ = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        (*this).last_young_allocation_ = optional_usize::new();
        (*this).last_young_allocation_pointer_ = std::ptr::null_mut::<usize>();
        (*this).allocation_timeout_ = optional_i32::__Cr_new_c1160();
    }

    pub unsafe fn Setup(this: *mut Self) {
        (*this).max_regular_code_object_size_ = MemoryChunkLayout::MaxRegularCodeObjectSize();
        let mut i = FIRST_SPACE as i32;
        while i <= LAST_SPACE as i32 {
            *(&raw mut (*this).spaces_ as *mut *mut Space).offset(i as isize) = Heap::space((*this).heap_, i);
            i = i.wrapping_add(1);
        }
        if (!Heap::new_space((*this).heap_).is_null() || FlagValues::sticky_mark_bits.to_bool())
            && LocalHeap::is_main_thread((*this).local_heap_)
        {
            let new_allocation_info =
                IsolateData::new_allocation_info(Isolate::isolate_data(Heap::isolate((*this).heap_)));
            (*this).young_pending_allocations_ = Heap::young_pending_allocations((*this).heap_);
            optional_MainAllocator::emplace_c309(
                &raw mut (*this).new_space_allocator_,
                &raw mut (*this).local_heap_,
                &mut if FlagValues::sticky_mark_bits.to_bool() {
                    Heap::sticky_space((*this).heap_) as *mut SpaceWithLinearArea
                } else {
                    Heap::new_space((*this).heap_) as *mut SpaceWithLinearArea
                },
                MainAllocator_kNewGeneration_.p(),
                &raw const new_allocation_info,
            );
        }
        if LocalHeap::is_main_thread((*this).local_heap_) {
            (*this).last_young_allocation_pointer_ =
                IsolateData::last_young_allocation_address(Isolate::isolate_data(Heap::isolate((*this).heap_)))
                    as *mut usize;
        } else {
            optional_usize::__Cr_emplace_usize_ref_0_usize_ref_467_5b54b(
                &raw mut (*this).last_young_allocation_,
                kNullAddress_.p(),
            );
            (*this).last_young_allocation_pointer_ = optional_usize::value(&raw mut (*this).last_young_allocation_);
        }
        let old_allocation_info: *mut LinearAllocationArea = if LocalHeap::is_main_thread((*this).local_heap_) {
            IsolateData::old_allocation_info(Isolate::isolate_data(Heap::isolate((*this).heap_)))
        } else {
            std::ptr::null_mut::<LinearAllocationArea>()
        };
        optional_MainAllocator::emplace_3222(
            &raw mut (*this).old_space_allocator_,
            &raw mut (*this).local_heap_,
            &mut Heap::old_space((*this).heap_),
            MainAllocator_kOldGeneration_.p(),
            &raw const old_allocation_info,
        );
        optional_MainAllocator::emplace_909e(
            &raw mut (*this).trusted_space_allocator_,
            &raw mut (*this).local_heap_,
            &mut Heap::trusted_space((*this).heap_),
            MainAllocator_kOldGeneration_.p(),
        );
        optional_MainAllocator::emplace_21c2(
            &raw mut (*this).code_space_allocator_,
            &raw mut (*this).local_heap_,
            &mut Heap::code_space((*this).heap_),
            MainAllocator_kOldGeneration_.p(),
        );
        if Isolate::has_shared_space(Heap::isolate((*this).heap_)) {
            optional_MainAllocator::emplace_ac23(
                &raw mut (*this).shared_space_allocator_,
                &raw mut (*this).local_heap_,
                &mut Heap::shared_allocation_space((*this).heap_),
                MainAllocator_kOldGeneration_.p(),
            );
            (*this).shared_lo_space_ = Heap::shared_lo_allocation_space((*this).heap_);
            optional_MainAllocator::emplace_a8e9(
                &raw mut (*this).shared_trusted_space_allocator_,
                &raw mut (*this).local_heap_,
                &mut Heap::shared_trusted_allocation_space((*this).heap_),
                MainAllocator_kOldGeneration_.p(),
            );
            (*this).shared_trusted_lo_space_ = Heap::shared_trusted_lo_allocation_space((*this).heap_);
        }
    }

    pub unsafe fn SetReadOnlySpace(this: *mut Self, read_only_space: *mut ReadOnlySpace) {
        (*this).read_only_space_ = read_only_space;
    }

    pub unsafe fn AllocateRawLargeInternal(
        this: *mut Self,
        size_in_bytes: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        let mut allocation_result = AllocationResult::new();
        match allocation {
            allocation_type::kYoung => {
                allocation_result = NewLargeObjectSpace::AllocateRaw(
                    Self::new_lo_space(this),
                    (*this).local_heap_,
                    size_in_bytes,
                    hint,
                );
            }
            allocation_type::kOld => {
                allocation_result =
                    OldLargeObjectSpace::AllocateRaw(Self::lo_space(this), (*this).local_heap_, size_in_bytes, hint);
            }
            allocation_type::kCode => {
                allocation_result = CodeLargeObjectSpace::AllocateRaw(
                    Self::code_lo_space(this),
                    (*this).local_heap_,
                    size_in_bytes,
                    hint,
                );
            }
            allocation_type::kSharedOld => {
                allocation_result = OldLargeObjectSpace::AllocateRaw(
                    Self::shared_lo_space(this),
                    (*this).local_heap_,
                    size_in_bytes,
                    hint,
                );
            }
            allocation_type::kTrusted => {
                allocation_result = OldLargeObjectSpace::AllocateRaw(
                    Self::trusted_lo_space(this),
                    (*this).local_heap_,
                    size_in_bytes,
                    hint,
                );
            }
            allocation_type::kSharedTrusted => {
                allocation_result = OldLargeObjectSpace::AllocateRaw(
                    Self::shared_trusted_lo_space(this),
                    (*this).local_heap_,
                    size_in_bytes,
                    hint,
                );
            }
            allocation_type::kMap | allocation_type::kReadOnly | allocation_type::kSharedMap => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if !allocation_result.IsFailure() {
            let allocated_size = size_in_bytes;
            Heap::AddTotalAllocatedBytes((*this).heap_, allocated_size as usize);
            Self::UpdatePendingLargeObject(this, allocation_result.ToObject(), allocation);
        }
        allocation_result
    }

    pub unsafe fn UpdatePendingLargeObject(this: *mut Self, object: Tagged_HeapObject, allocation: AllocationType) {
        let addr: usize = object.address();
        __atomic_base_usize_0::store(&raw mut (*this).pending_large_object_.base.base, addr, memory_order_release);
        if allocation == allocation_type::kYoung && !(*this).young_pending_allocations_.is_null() {
            YoungPendingAllocations::UpdateLargeObject((*this).young_pending_allocations_, addr);
        }
    }

    pub unsafe fn ResetPendingLargeObject(this: *mut Self) {
        __atomic_base_usize_0::store(
            &raw mut (*this).pending_large_object_.base.base,
            kNullAddress,
            memory_order_release,
        );
        if !(*this).young_pending_allocations_.is_null() {
            YoungPendingAllocations::RemoveLargeObject((*this).young_pending_allocations_);
        }
    }
}

#[inline]
pub unsafe fn AllocationTypeToGCSpace(type_: AllocationType) -> AllocationSpace {
    match type_ {
        allocation_type::kYoung => return NEW_SPACE,
        allocation_type::kOld
        | allocation_type::kCode
        | allocation_type::kMap
        | allocation_type::kTrusted
        | allocation_type::kSharedMap
        | allocation_type::kSharedOld
        | allocation_type::kSharedTrusted => {
            // OLD_SPACE indicates full GC.
            return OLD_SPACE;
        }
        allocation_type::kReadOnly => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl HeapAllocator {
    pub unsafe fn CollectGarbage(this: *mut Self, allocation: AllocationType, gc_reason: GarbageCollectionReason) {
        if IsSharedAllocationType(allocation) {
            let isolate = Heap::isolate((*this).heap_);
            if Isolate::shared_space_isolate(isolate) == isolate && LocalHeap::is_main_thread((*this).local_heap_) {
                let space_to_gc = AllocationTypeToGCSpace(allocation);
                Heap::CollectGarbage(
                    (*this).heap_,
                    space_to_gc,
                    gc_reason,
                    kNoGCCallbackFlags,
                    PerformHeapLimitCheck::new(false),
                    PerformIneffectiveMarkCompactCheck::new(true),
                );
            } else {
                Heap::TriggerAndWaitForGCFromBackgroundThread(
                    Isolate::heap(Isolate::shared_space_isolate(isolate)),
                    (*this).local_heap_,
                    requested_gc_kind::kMajor,
                );
            }
        } else if LocalHeap::is_main_thread((*this).local_heap_) {
            // On the main thread we can directly start the GC.
            let space_to_gc = AllocationTypeToGCSpace(allocation);
            Heap::CollectGarbage(
                (*this).heap_,
                space_to_gc,
                gc_reason,
                kNoGCCallbackFlags,
                PerformHeapLimitCheck::new(false),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        } else {
            // Request GC from main thread.
            Heap::TriggerAndWaitForGCFromBackgroundThread(
                (*this).heap_,
                (*this).local_heap_,
                requested_gc_kind::kMajor,
            );
        }
    }

    pub unsafe fn CollectAllAvailableGarbage(this: *mut Self, allocation: AllocationType) {
        if IsSharedAllocationType(allocation) {
            let isolate = Heap::isolate((*this).heap_);
            if Isolate::shared_space_isolate(isolate) == isolate && LocalHeap::is_main_thread((*this).local_heap_) {
                Heap::CollectAllAvailableGarbage((*this).heap_, garbage_collection_reason::kLastResort);
            } else {
                Heap::TriggerAndWaitForGCFromBackgroundThread(
                    Isolate::heap(Isolate::shared_space_isolate(isolate)),
                    (*this).local_heap_,
                    requested_gc_kind::kLastResort,
                );
            }
        } else if LocalHeap::is_main_thread((*this).local_heap_) {
            Heap::CollectAllAvailableGarbage((*this).heap_, garbage_collection_reason::kLastResort);
        } else {
            // Request GC from main thread.
            Heap::TriggerAndWaitForGCFromBackgroundThread(
                (*this).heap_,
                (*this).local_heap_,
                requested_gc_kind::kLastResort,
            );
        }
    }

    pub unsafe fn AllocateRawSlowPath(
        this: *mut Self,
        retry_mode: HeapAllocator_AllocationRetryMode,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        let mut result = AllocationResult::new();
        let allocate = HeapAllocator_AllocateRawSlowPath_Lambda {
            result: &raw mut result,
            size,
            allocation,
            origin,
            alignment,
            hint,
            this_: this,
        };
        if retry_mode as i32 == Self::kLightRetry as i32 {
            Self::RetryCustomAllocateLight(
                this,
                base_FunctionRef_fn_1cb19::base_new_Lambda_Lambda_ref_102_9506c(&raw const allocate),
                allocation,
                garbage_collection_reason::kAllocationFailure,
            );
        } else {
            Self::RetryCustomAllocateOrFail(
                this,
                base_FunctionRef_fn_1cb19::base_new_Lambda_Lambda_ref_102_9506c(&raw const allocate),
                allocation,
                garbage_collection_reason::kAllocationFailure,
            );
        }
        let mut object = Tagged_HeapObject::new();
        if result.To_HeapObject(&raw mut object) {
            return object;
        }
        Tagged_HeapObject::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocator_AllocateRawSlowPath_Lambda {
    pub result: *mut AllocationResult,
    pub size: i32,
    pub allocation: AllocationType,
    pub origin: AllocationOrigin,
    pub alignment: AllocationAlignment,
    pub hint: AllocationHint,
    pub this_: *mut HeapAllocator,
}

impl HeapAllocator_AllocateRawSlowPath_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        LocalHeap::SetRetryOfFailedAllocation((*(*this).this_).local_heap_, true);
        *(*this).result = HeapAllocator::AllocateRaw(
            (*this).this_,
            (*this).size,
            (*this).allocation,
            (*this).origin,
            (*this).alignment,
            (*this).hint,
        );
        LocalHeap::SetRetryOfFailedAllocation((*(*this).this_).local_heap_, false);
        !(*(*this).result).IsFailure()
    }
}

impl HeapAllocator {
    pub unsafe fn TryResizeLargeObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        old_object_size: usize,
        new_object_size: usize,
    ) -> bool {
        if !(*v8_flags.p()).resize_large_object.to_bool() {
            return false;
        }
        let mut page = std::ptr::null_mut::<LargePage>();
        if !TryCast_LargePage_BasePage(
            BasePage::FromHeapObject_Isolate_ptr(Heap::isolate((*this).heap_), object),
            &raw mut page,
        ) {
            return false;
        }
        let _cmp = CmpGTImpl_usize_usize(new_object_size, old_object_size);
        rt::check!(_cmp, V8_Fatal, c"new_object_size > old_object_size");
        if !MemoryAllocator::ResizeLargePage(
            Heap::memory_allocator((*this).heap_),
            page,
            old_object_size,
            new_object_size,
        ) {
            if (*v8_flags.p()).trace_resize_large_object.to_bool() {
                Isolate::PrintWithTimestamp(
                    Heap::isolate((*this).heap_),
                    c"resizing large object failed: allocation could not be extended\n".as_ptr(),
                    rt::va!(),
                );
            }
            return false;
        }
        let large_space = MutablePage::owner(page as *const MutablePage) as *mut LargeObjectSpace;
        LargeObjectSpace::UpdateAccountingAfterResizingObject(large_space, old_object_size, new_object_size);
        true
    }

    pub unsafe fn MakeLinearAllocationAreasIterable(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::MakeLinearAllocationAreaIterable(optional_MainAllocator::op_arrow(
                &raw mut (*this).new_space_allocator_,
            ));
        }
        MainAllocator::MakeLinearAllocationAreaIterable(optional_MainAllocator::op_arrow(
            &raw mut (*this).old_space_allocator_,
        ));
        MainAllocator::MakeLinearAllocationAreaIterable(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::MakeLinearAllocationAreaIterable(optional_MainAllocator::op_arrow(
            &raw mut (*this).code_space_allocator_,
        ));
        if optional_MainAllocator::to_bool(&raw const (*this).shared_space_allocator_) {
            MainAllocator::MakeLinearAllocationAreaIterable(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_space_allocator_,
            ));
        }
        if optional_MainAllocator::to_bool(&raw const (*this).shared_trusted_space_allocator_) {
            MainAllocator::MakeLinearAllocationAreaIterable(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_trusted_space_allocator_,
            ));
        }
    }

    pub unsafe fn MarkLinearAllocationAreasBlack(this: *mut Self) {
        MainAllocator::MarkLinearAllocationAreaBlack(optional_MainAllocator::op_arrow(
            &raw mut (*this).old_space_allocator_,
        ));
        MainAllocator::MarkLinearAllocationAreaBlack(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::MarkLinearAllocationAreaBlack(optional_MainAllocator::op_arrow(
            &raw mut (*this).code_space_allocator_,
        ));
    }

    pub unsafe fn MarkSharedLinearAllocationAreasBlack(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).shared_space_allocator_) {
            MainAllocator::MarkLinearAllocationAreaBlack(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_space_allocator_,
            ));
        }
        if optional_MainAllocator::to_bool(&raw const (*this).shared_trusted_space_allocator_) {
            MainAllocator::MarkLinearAllocationAreaBlack(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_trusted_space_allocator_,
            ));
        }
    }

    pub unsafe fn FreeLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        MainAllocator::FreeLinearAllocationAreaAndResetFreeList(optional_MainAllocator::op_arrow(
            &raw mut (*this).old_space_allocator_,
        ));
        MainAllocator::FreeLinearAllocationAreaAndResetFreeList(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::FreeLinearAllocationAreaAndResetFreeList(optional_MainAllocator::op_arrow(
            &raw mut (*this).code_space_allocator_,
        ));
    }

    pub unsafe fn FreeSharedLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).shared_space_allocator_) {
            MainAllocator::FreeLinearAllocationAreaAndResetFreeList(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_space_allocator_,
            ));
        }
        if optional_MainAllocator::to_bool(&raw const (*this).shared_trusted_space_allocator_) {
            MainAllocator::FreeLinearAllocationAreaAndResetFreeList(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_trusted_space_allocator_,
            ));
        }
    }

    pub unsafe fn FreeLinearAllocationAreas(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::FreeLinearAllocationArea(optional_MainAllocator::op_arrow(
                &raw mut (*this).new_space_allocator_,
            ));
        }
        MainAllocator::FreeLinearAllocationArea(optional_MainAllocator::op_arrow(
            &raw mut (*this).old_space_allocator_,
        ));
        MainAllocator::FreeLinearAllocationArea(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::FreeLinearAllocationArea(optional_MainAllocator::op_arrow(
            &raw mut (*this).code_space_allocator_,
        ));
        if optional_MainAllocator::to_bool(&raw const (*this).shared_space_allocator_) {
            MainAllocator::FreeLinearAllocationArea(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_space_allocator_,
            ));
        }
        if optional_MainAllocator::to_bool(&raw const (*this).shared_trusted_space_allocator_) {
            MainAllocator::FreeLinearAllocationArea(optional_MainAllocator::op_arrow(
                &raw mut (*this).shared_trusted_space_allocator_,
            ));
        }
        Self::ResetPendingLargeObject(this);
    }

    pub unsafe fn PublishPendingAllocations(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::MoveOriginalTopForward(optional_MainAllocator::op_arrow(
                &raw mut (*this).new_space_allocator_,
            ));
        }
        MainAllocator::MoveOriginalTopForward(optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_));
        MainAllocator::MoveOriginalTopForward(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::MoveOriginalTopForward(optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_));
        Self::ResetPendingLargeObject(this);
    }

    pub unsafe fn AddAllocationObserver(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::AddAllocationObserver(
                optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                new_space_observer,
            );
        }
        if !Self::new_lo_space(this).is_null() {
            LargeObjectSpace::AddAllocationObserver(
                Self::new_lo_space(this) as *mut LargeObjectSpace,
                new_space_observer,
            );
        }
        MainAllocator::AddAllocationObserver(
            optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
            observer,
        );
        LargeObjectSpace::AddAllocationObserver(Self::lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::AddAllocationObserver(
            optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
            observer,
        );
        LargeObjectSpace::AddAllocationObserver(Self::trusted_lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::AddAllocationObserver(
            optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
            observer,
        );
        LargeObjectSpace::AddAllocationObserver(Self::code_lo_space(this) as *mut LargeObjectSpace, observer);
    }

    pub unsafe fn RemoveAllocationObserver(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::RemoveAllocationObserver(
                optional_MainAllocator::op_arrow(&raw mut (*this).new_space_allocator_),
                new_space_observer,
            );
        }
        if !Self::new_lo_space(this).is_null() {
            LargeObjectSpace::RemoveAllocationObserver(
                Self::new_lo_space(this) as *mut LargeObjectSpace,
                new_space_observer,
            );
        }
        MainAllocator::RemoveAllocationObserver(
            optional_MainAllocator::op_arrow(&raw mut (*this).old_space_allocator_),
            observer,
        );
        LargeObjectSpace::RemoveAllocationObserver(Self::lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::RemoveAllocationObserver(
            optional_MainAllocator::op_arrow(&raw mut (*this).trusted_space_allocator_),
            observer,
        );
        LargeObjectSpace::RemoveAllocationObserver(Self::trusted_lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::RemoveAllocationObserver(
            optional_MainAllocator::op_arrow(&raw mut (*this).code_space_allocator_),
            observer,
        );
        LargeObjectSpace::RemoveAllocationObserver(Self::code_lo_space(this) as *mut LargeObjectSpace, observer);
    }

    pub unsafe fn PauseAllocationObservers(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::PauseAllocationObservers(optional_MainAllocator::op_arrow(
                &raw mut (*this).new_space_allocator_,
            ));
        }
        MainAllocator::PauseAllocationObservers(optional_MainAllocator::op_arrow(
            &raw mut (*this).old_space_allocator_,
        ));
        MainAllocator::PauseAllocationObservers(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::PauseAllocationObservers(optional_MainAllocator::op_arrow(
            &raw mut (*this).code_space_allocator_,
        ));
    }

    pub unsafe fn ResumeAllocationObservers(this: *mut Self) {
        if optional_MainAllocator::to_bool(&raw const (*this).new_space_allocator_) {
            MainAllocator::ResumeAllocationObservers(optional_MainAllocator::op_arrow(
                &raw mut (*this).new_space_allocator_,
            ));
        }
        MainAllocator::ResumeAllocationObservers(optional_MainAllocator::op_arrow(
            &raw mut (*this).old_space_allocator_,
        ));
        MainAllocator::ResumeAllocationObservers(optional_MainAllocator::op_arrow(
            &raw mut (*this).trusted_space_allocator_,
        ));
        MainAllocator::ResumeAllocationObservers(optional_MainAllocator::op_arrow(
            &raw mut (*this).code_space_allocator_,
        ));
    }

    // static
    pub unsafe fn InitializeOncePerProcess() { Self::SetAllocationGcInterval((*v8_flags.p()).gc_interval.to_i32()); }

    // static
    pub unsafe fn SetAllocationGcInterval(allocation_gc_interval: i32) {
        __atomic_base_i32_0::store(
            &raw mut (*HeapAllocator_allocation_gc_interval_.p()).base.base,
            allocation_gc_interval,
            memory_order_relaxed,
        );
    }
}

// static
pub static HeapAllocator_allocation_gc_interval_: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __atomic_base_i32_1 {
        base: __atomic_base_i32_0 {
            __a_: __cxx_atomic_impl_i32 { base: __cxx_atomic_base_impl_i32 { __a_value: -1 } },
        },
    },
});

impl HeapAllocator {
    pub unsafe fn SetAllocationTimeout(this: *mut Self, allocation_timeout: i32) {
        if allocation_timeout > 0 {
            (*this).allocation_timeout_ = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(allocation_timeout);
        } else {
            __optional_destruct_base_i32_1::reset(&raw mut (*this).allocation_timeout_.base.base.base.base.base.base);
        }
    }

    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) {
        if (*v8_flags.p()).random_gc_interval.to_i32() > 0 {
            let new_timeout: i32 = RandomNumberGenerator::NextInt_i32(
                Isolate::fuzzer_rng(Heap::isolate((*this).heap_)),
                (*v8_flags.p()).random_gc_interval.to_i32(),
            )
            .wrapping_add(1);
            // Reset the allocation timeout, but make sure to allow at least a few
            // allocations after a collection. The reason for this is that we have a lot
            // of allocation sequences and we assume that a garbage collection will
            // allow the subsequent allocation attempts to go through.
            let kFewAllocationsHeadroom: i32 = 6;
            let timeout: i32 = kFewAllocationsHeadroom.max(new_timeout);
            Self::SetAllocationTimeout(this, timeout);
            return;
        }
        let timeout = __atomic_base_i32_0::load(
            &raw const (*HeapAllocator_allocation_gc_interval_.p()).base.base,
            memory_order_relaxed,
        );
        Self::SetAllocationTimeout(this, timeout);
    }

    pub unsafe fn ReachedAllocationTimeout(this: *mut Self) -> bool {
        if Heap::always_allocate((*this).heap_) || LocalHeap::IsRetryOfFailedAllocation((*this).local_heap_) {
            return false;
        }
        (*this).allocation_timeout_ = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_7ad88(
            (*optional_i32::value(&raw mut (*this).allocation_timeout_)).wrapping_sub(1).max(0),
        );
        *optional_i32::value(&raw mut (*this).allocation_timeout_) <= 0
    }

    pub unsafe fn heap_for_allocation(this: *mut Self, allocation: AllocationType) -> *mut Heap {
        if IsSharedAllocationType(allocation) {
            Isolate::heap(Isolate::shared_space_isolate(Heap::isolate((*this).heap_)))
        } else {
            (*this).heap_
        }
    }

    pub unsafe fn RetryCustomAllocate(
        this: *mut Self,
        allocate: base_FunctionRef_fn_1cb19,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        if Self::CollectGarbageAndRetryAllocation(this, allocate, allocation, gc_reason) {
            return true;
        }
        // In the case of young allocations, the GCs above were minor GCs. Try "light"
        // full GCs before performing the last-resort GCs.
        if allocation == allocation_type::kYoung {
            if Self::CollectGarbageAndRetryAllocation(this, allocate, allocation_type::kOld, gc_reason) {
                return true;
            }
        }
        // Perform last resort GC. This call will clear more caches and perform more
        // GCs. It will also enforce the heap limit if still violated.
        Self::CollectAllAvailableGarbage(this, allocation);
        allocate.call()
    }

    pub unsafe fn RetryCustomAllocateOrFail(
        this: *mut Self,
        allocate: base_FunctionRef_fn_1cb19,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) {
        if Self::RetryCustomAllocate(this, allocate, allocation, gc_reason) {
            return;
        }
        V8::FatalProcessOutOfMemory(Heap::isolate((*this).heap_), c"CALL_AND_RETRY_LAST".as_ptr(), V8_kHeapOOM.p())
    }

    pub unsafe fn RetryCustomAllocateLight(
        this: *mut Self,
        allocate: base_FunctionRef_fn_1cb19,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        let result = Self::CollectGarbageAndRetryAllocation(this, allocate, allocation, gc_reason);
        if result {
            return result;
        }
        if Heap::ReachedHeapLimit(Self::heap_for_allocation(this, allocation)) {
            Self::CollectAllAvailableGarbage(this, allocation);
            return allocate.call();
        }
        false
    }

    pub unsafe fn CollectGarbageAndRetryAllocation(
        this: *mut Self,
        allocate: base_FunctionRef_fn_1cb19,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        for _ in 0..2i32 {
            if allocation != allocation_type::kYoung
                && Heap::HasConsecutiveIneffectiveMarkCompact(Self::heap_for_allocation(this, allocation))
            {
                return false;
            }
            // Skip the heap limit check in the GC. The heap limit needs to be enforced
            // by the caller.
            Self::CollectGarbage(this, allocation, gc_reason);
            // As long as we are at or above the heap limit, we definitely need another
            // GC.
            if Heap::ReachedHeapLimit(Self::heap_for_allocation(this, allocation)) {
                continue;
            }
            if allocate.call() {
                return true;
            }
        }
        false
    }
}

// Allocator for the main thread. All exposed functions internally call the
// right bottleneck.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocator {
    pub pending_large_object_: atomic_usize,
    pub local_heap_: *mut LocalHeap,
    pub heap_: *mut Heap,
    pub young_pending_allocations_: *mut YoungPendingAllocations,
    pub max_regular_code_object_size_: i32,
    pub spaces_: [*mut Space; 13],
    pub read_only_space_: *mut ReadOnlySpace,
    pub new_space_allocator_: optional_MainAllocator,
    pub old_space_allocator_: optional_MainAllocator,
    pub trusted_space_allocator_: optional_MainAllocator,
    pub code_space_allocator_: optional_MainAllocator,
    // Allocators and large-object spaces for the shared spaces. Remain
    // std::nullopt / nullptr when `!isolate->has_shared_space()`; nullptr
    // initialization is required so unexpected shared allocations triggered by
    // in-sandbox corruption fail safely on a null dereference.
    pub shared_space_allocator_: optional_MainAllocator,
    pub shared_trusted_space_allocator_: optional_MainAllocator,
    pub shared_lo_space_: *mut OldLargeObjectSpace,
    pub shared_trusted_lo_space_: *mut SharedTrustedLargeObjectSpace,
    pub last_young_allocation_: optional_usize,
    pub last_young_allocation_pointer_: *mut usize,
    // Specifies how many allocations should be performed until returning
    // allocation failure (which will eventually lead to garbage collection).
    // Allocation will fail for any values <=0. See `UpdateAllocationTimeout()`
    // for how the new timeout is computed.
    pub allocation_timeout_: optional_i32,
}

impl HeapAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_MainAllocator::dtor(&raw mut (*this).shared_trusted_space_allocator_);
        optional_MainAllocator::dtor(&raw mut (*this).shared_space_allocator_);
        optional_MainAllocator::dtor(&raw mut (*this).code_space_allocator_);
        optional_MainAllocator::dtor(&raw mut (*this).trusted_space_allocator_);
        optional_MainAllocator::dtor(&raw mut (*this).old_space_allocator_);
        optional_MainAllocator::dtor(&raw mut (*this).new_space_allocator_);
    }
}

pub type HeapAllocator_AllocationRetryMode = u32;
impl HeapAllocator {
    pub const kLightRetry: HeapAllocator_AllocationRetryMode = 0;
    pub const kRetryOrFail: HeapAllocator_AllocationRetryMode = 1;

    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(this: *const Self) -> optional_i32 { (*this).allocation_timeout_ }

    #[inline]
    pub unsafe fn new_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_MainAllocator::value(&raw mut (*this).new_space_allocator_)
    }

    #[inline]
    pub unsafe fn old_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_MainAllocator::value(&raw mut (*this).old_space_allocator_)
    }

    #[inline]
    pub unsafe fn trusted_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_MainAllocator::value(&raw mut (*this).trusted_space_allocator_)
    }

    #[inline]
    pub unsafe fn code_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_MainAllocator::value(&raw mut (*this).code_space_allocator_)
    }

    #[inline]
    pub unsafe fn shared_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_MainAllocator::value(&raw mut (*this).shared_space_allocator_)
    }
}
