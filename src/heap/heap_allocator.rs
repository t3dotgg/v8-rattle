// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-allocator-inl.h, src/heap/heap-allocator.cc, src/heap/heap-allocator.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::{kNullAddress, kNullAddress_};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32, atomic_usize};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__atomic::support::__cxx_atomic_impl;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_MainAllocator_0,
};
use crate::lib::__vector::vector::vector_HeapObjectAllocationTracker_ptr;
use crate::opaque::{HeapObjectSizeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{CmpGTImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::assert_scope::internal_PerThreadAssertScope_989cf;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, FIRST_SPACE, GarbageCollectionReason,
    IsSharedAllocationType, LAST_SPACE, NEW_SPACE, OLD_SPACE, allocation_type, garbage_collection_reason,
    kMaxRegularHeapObjectSize, kTaggedAligned, requested_gc_kind,
};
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
use crate::src::heap::paged_spaces::{CodeSpace, PagedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::spaces::{Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapCodeBlock};
use crate::src::init::v8::{V8, V8_kHeapOOM};
use crate::src::objects::casting::TryCast_LargePage_BasePage;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;

impl HeapAllocator {
    // Include the non-inl header before the rest of the headers.

    /// Returns the maximum size a regular (non-large) object can have for the
    /// given allocation type. This takes into account allocating in the code
    /// space, for which the size of the allocatable space per V8 page may depend
    /// on the OS page size at runtime. You may use kMaxRegularHeapObjectSize as a
    /// constant instead if you know the allocation isn't in the code spaces.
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
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).pending_large_object_.base.base,
            memory_order_acquire,
        )
    }

    #[inline(always)]
    pub unsafe fn CanAllocateInReadOnlySpace(this: *const Self) -> bool {
        ReadOnlySpace::writable(Self::read_only_space(this))
    }

    /// Supports all `AllocationType` types. Use when type is statically known.
    ///
    /// Returns a failed result on an unsuccessful allocation attempt.
    #[inline(always)]
    pub unsafe fn AllocateRaw<const TYPE_: u8>(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::check!(
            internal_PerThreadAssertScope_989cf::<true, 2>::IsAllowed::<4, 0>(),
            V8_Fatal,
            c"AllowHeapAllocationInRelease::IsAllowed()"
        );
        // We need to have entered the isolate before allocating.
        if FlagValues::single_generation.value() && TYPE_ == allocation_type::kYoung {
            return Self::AllocateRaw_AllocationType(
                this,
                size_in_bytes,
                allocation_type::kOld,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout_.base.base.base.base.base.__Cr_has_value_const_bef97()
            && Self::ReachedAllocationTimeout(this)
        {
            return AllocationResult::Failure();
        }
        if Heap::CanSafepoint((*this).heap_) {
            LocalHeap::Safepoint((*this).local_heap_);
        }
        let large_object_threshold = Self::MaxRegularHeapObjectSize(this, TYPE_) as usize;
        let large_object = size_in_bytes as usize > large_object_threshold;
        let mut object = Tagged_HeapObject::new();
        let mut allocation = AllocationResult::new();
        if large_object {
            allocation = Self::AllocateRawLargeInternal(this, size_in_bytes, TYPE_, origin, alignment, hint);
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(size_in_bytes as u32);
            match TYPE_ as AllocationType {
                allocation_type::kYoung => {
                    allocation = MainAllocator::AllocateRaw(
                        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                            &raw mut (*this).new_space_allocator_,
                        ),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kMap | allocation_type::kOld => {
                    allocation = MainAllocator::AllocateRaw(
                        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                            &raw mut (*this).old_space_allocator_,
                        ),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kCode => {
                    allocation = MainAllocator::AllocateRaw(
                        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                            &raw mut (*this).code_space_allocator_,
                        ),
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
                        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                            &raw mut (*this).shared_space_allocator_,
                        ),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                            &raw mut (*this).trusted_space_allocator_,
                        ),
                        regular_size_in_bytes,
                        alignment,
                        origin,
                        hint,
                    );
                }
                allocation_type::kSharedTrusted => {
                    allocation = MainAllocator::AllocateRaw(
                        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                            &raw mut (*this).shared_trusted_space_allocator_,
                        ),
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
            if ShouldZapGarbage() && allocation_type::kCode == TYPE_ {
                ZapCodeBlock(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap_) {
                for tracker in rt::each(
                    vector_HeapObjectAllocationTracker_ptr::begin(&raw mut (*(*this).heap_).allocation_trackers_).__i_,
                    vector_HeapObjectAllocationTracker_ptr::end(&raw mut (*(*this).heap_).allocation_trackers_).__i_,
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

    /// Supports all `AllocationType` types and allows specifying retry handling.
    #[inline(always)]
    pub unsafe fn AllocateRawWith<const MODE: u32>(
        this: *mut Self,
        mut size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        size = size;
        let object = Self::TryBumpPointer(this, size, allocation, alignment);
        if object != kNullAddress {
            return HeapObject::FromAddress(object);
        }
        Self::AllocateRawOrRetry(this, MODE, size, allocation, origin, alignment, hint)
    }

    /// Supports all `AllocationType` types.
    ///
    /// Returns a failed result on an unsuccessful allocation attempt.
    #[inline(always)]
    pub unsafe fn AllocateRaw_AllocationType(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        match type_ {
            allocation_type::kYoung => return Self::AllocateRaw::<0>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kOld => return Self::AllocateRaw::<1>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kCode => return Self::AllocateRaw::<2>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kMap => return Self::AllocateRaw::<3>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kReadOnly => return Self::AllocateRaw::<4>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kSharedMap => return Self::AllocateRaw::<6>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kSharedOld => return Self::AllocateRaw::<5>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kTrusted => return Self::AllocateRaw::<8>(this, size_in_bytes, origin, alignment, hint),
            allocation_type::kSharedTrusted => {
                return Self::AllocateRaw::<7>(this, size_in_bytes, origin, alignment, hint);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Allocates in the linear allocation area of the young or the old space if
    /// nothing else has to be done, or gives null. AllocateRaw() does the same and
    /// everything else.
    #[inline(always)]
    pub unsafe fn TryBumpPointer(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> usize {
        // There is something to do for each allocation.
        kNullAddress
    }

    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).pending_large_object_ = atomic_usize::__Cr_new_T_c444d(kNullAddress);
        (*this).local_heap_ = local_heap;
        (*this).heap_ = LocalHeap::heap(local_heap);
        (*this).young_pending_allocations_ = std::ptr::null_mut::<YoungPendingAllocations>();
        (*this).max_regular_code_object_size_ = 0;
        (*this).read_only_space_ = std::ptr::null_mut::<ReadOnlySpace>();
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).new_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).old_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).trusted_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).code_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).shared_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).shared_trusted_space_allocator_,
        );
        (*this).shared_lo_space_ = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).shared_trusted_lo_space_ = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        (*this).last_young_allocation_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        (*this).last_young_allocation_pointer_ = std::ptr::null_mut::<usize>();
        (*this).allocation_timeout_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
    }

    /// Set up all LABs for this LocalHeap.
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
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_c309(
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
            __Cr_optional_15d95::<usize>::__Cr_emplace_T_467_d6367(
                &raw mut (*this).last_young_allocation_,
                kNullAddress_.p(),
            );
            (*this).last_young_allocation_pointer_ =
                __Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut (*this).last_young_allocation_);
        }
        let old_allocation_info: *mut LinearAllocationArea = if LocalHeap::is_main_thread((*this).local_heap_) {
            IsolateData::old_allocation_info(Isolate::isolate_data(Heap::isolate((*this).heap_)))
        } else {
            std::ptr::null_mut::<LinearAllocationArea>()
        };
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_3222(
            &raw mut (*this).old_space_allocator_,
            &raw mut (*this).local_heap_,
            &mut Heap::old_space((*this).heap_),
            MainAllocator_kOldGeneration_.p(),
            &raw const old_allocation_info,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration::<TrustedSpace>(&raw mut (*this).trusted_space_allocator_, &raw mut (*this).local_heap_, &mut Heap::trusted_space((*this).heap_), MainAllocator_kOldGeneration_.p());
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration::<CodeSpace>(&raw mut (*this).code_space_allocator_, &raw mut (*this).local_heap_, &mut Heap::code_space((*this).heap_), MainAllocator_kOldGeneration_.p());
        if Isolate::has_shared_space(Heap::isolate((*this).heap_)) {
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration::<PagedSpace>(&raw mut (*this).shared_space_allocator_, &raw mut (*this).local_heap_, &mut Heap::shared_allocation_space((*this).heap_), MainAllocator_kOldGeneration_.p());
            (*this).shared_lo_space_ = Heap::shared_lo_allocation_space((*this).heap_);
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration::<SharedTrustedSpace>(&raw mut (*this).shared_trusted_space_allocator_, &raw mut (*this).local_heap_, &mut Heap::shared_trusted_allocation_space((*this).heap_), MainAllocator_kOldGeneration_.p());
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
        let addr = object.address();
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).pending_large_object_.base.base,
            addr,
            memory_order_release,
        );
        if allocation == allocation_type::kYoung && !(*this).young_pending_allocations_.is_null() {
            YoungPendingAllocations::UpdateLargeObject((*this).young_pending_allocations_, addr);
        }
    }

    pub unsafe fn ResetPendingLargeObject(this: *mut Self) {
        <__Cr___atomic_base_65f19<usize>>::store(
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
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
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
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(false),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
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

    /// AllocateRawWith() where TryBumpPointer() didn't do.
    #[inline(never)]
    pub unsafe fn AllocateRawOrRetry(
        this: *mut Self,
        mode: HeapAllocator_AllocationRetryMode,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        let result = Self::AllocateRaw_AllocationType(this, size, allocation, origin, alignment, hint);
        let mut object = Tagged_HeapObject::new();
        if result.To_HeapObject(&raw mut object) {
            return object;
        }
        Self::AllocateRawSlowPath(this, mode, size, allocation, origin, alignment, hint)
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
        if retry_mode == Self::kLightRetry {
            Self::RetryCustomAllocateLight(
                this,
                FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_06ce1(&raw const allocate),
                allocation,
                garbage_collection_reason::kAllocationFailure,
            );
        } else {
            Self::RetryCustomAllocateOrFail(
                this,
                FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_06ce1(&raw const allocate),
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
        // Initially flags on the LocalHeap are always disabled. They are only
        // active while this method is running.
        LocalHeap::SetRetryOfFailedAllocation((*(*this).this_).local_heap_, true);
        *(*this).result = HeapAllocator::AllocateRaw_AllocationType(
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
    /// Returns true if a large object can be resized in-place to
    /// |new_object_size|. On failure the return value is false.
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

    /// Make all LABs iterable.
    pub unsafe fn MakeLinearAllocationAreasIterable(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::MakeLinearAllocationAreaIterable(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).new_space_allocator_
            ));
        }
        MainAllocator::MakeLinearAllocationAreaIterable(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).old_space_allocator_
        ));
        MainAllocator::MakeLinearAllocationAreaIterable(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).trusted_space_allocator_
        ));
        MainAllocator::MakeLinearAllocationAreaIterable(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).code_space_allocator_
        ));
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_space_allocator_,
        ) {
            MainAllocator::MakeLinearAllocationAreaIterable(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_space_allocator_
            ));
        }
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_trusted_space_allocator_,
        ) {
            MainAllocator::MakeLinearAllocationAreaIterable(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_trusted_space_allocator_
            ));
        }
    }

    /// Mark/Unmark all LABs except for new and shared space. Use for black
    /// allocation with sticky mark bits.
    pub unsafe fn MarkLinearAllocationAreasBlack(this: *mut Self) {
        MainAllocator::MarkLinearAllocationAreaBlack(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).old_space_allocator_
        ));
        MainAllocator::MarkLinearAllocationAreaBlack(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).trusted_space_allocator_
        ));
        MainAllocator::MarkLinearAllocationAreaBlack(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).code_space_allocator_
        ));
    }

    /// Mark/Unmark linear allocation areas in shared heap black. Used for black
    /// allocation with sticky mark bits.
    pub unsafe fn MarkSharedLinearAllocationAreasBlack(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_space_allocator_,
        ) {
            MainAllocator::MarkLinearAllocationAreaBlack(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_space_allocator_
            ));
        }
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_trusted_space_allocator_,
        ) {
            MainAllocator::MarkLinearAllocationAreaBlack(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_trusted_space_allocator_
            ));
        }
    }

    /// Free linear allocation areas and reset free-lists.
    pub unsafe fn FreeLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        MainAllocator::FreeLinearAllocationAreaAndResetFreeList(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).old_space_allocator_
        ));
        MainAllocator::FreeLinearAllocationAreaAndResetFreeList(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).trusted_space_allocator_
        ));
        MainAllocator::FreeLinearAllocationAreaAndResetFreeList(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).code_space_allocator_
        ));
    }

    pub unsafe fn FreeSharedLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_space_allocator_,
        ) {
            MainAllocator::FreeLinearAllocationAreaAndResetFreeList(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_space_allocator_
            ));
        }
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_trusted_space_allocator_,
        ) {
            MainAllocator::FreeLinearAllocationAreaAndResetFreeList(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_trusted_space_allocator_
            ));
        }
    }

    /// Give up all LABs. Used for e.g. full GCs.
    pub unsafe fn FreeLinearAllocationAreas(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).new_space_allocator_
            ));
        }
        MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).old_space_allocator_));
        MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).trusted_space_allocator_
        ));
        MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).code_space_allocator_));
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_space_allocator_,
        ) {
            MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_space_allocator_
            ));
        }
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_trusted_space_allocator_,
        ) {
            MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_trusted_space_allocator_
            ));
        }
        Self::ResetPendingLargeObject(this);
    }

    pub unsafe fn PublishPendingAllocations(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::MoveOriginalTopForward(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).new_space_allocator_
            ));
        }
        MainAllocator::MoveOriginalTopForward(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).old_space_allocator_,
            ),
        );
        MainAllocator::MoveOriginalTopForward(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).trusted_space_allocator_,
            ),
        );
        MainAllocator::MoveOriginalTopForward(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).code_space_allocator_,
            ),
        );
        Self::ResetPendingLargeObject(this);
    }

    pub unsafe fn AddAllocationObserver(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::AddAllocationObserver(
                __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                    &raw mut (*this).new_space_allocator_,
                ),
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
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).old_space_allocator_,
            ),
            observer,
        );
        LargeObjectSpace::AddAllocationObserver(Self::lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::AddAllocationObserver(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).trusted_space_allocator_,
            ),
            observer,
        );
        LargeObjectSpace::AddAllocationObserver(Self::trusted_lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::AddAllocationObserver(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).code_space_allocator_,
            ),
            observer,
        );
        LargeObjectSpace::AddAllocationObserver(Self::code_lo_space(this) as *mut LargeObjectSpace, observer);
    }

    pub unsafe fn RemoveAllocationObserver(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::RemoveAllocationObserver(
                __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                    &raw mut (*this).new_space_allocator_,
                ),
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
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).old_space_allocator_,
            ),
            observer,
        );
        LargeObjectSpace::RemoveAllocationObserver(Self::lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::RemoveAllocationObserver(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).trusted_space_allocator_,
            ),
            observer,
        );
        LargeObjectSpace::RemoveAllocationObserver(Self::trusted_lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::RemoveAllocationObserver(
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).code_space_allocator_,
            ),
            observer,
        );
        LargeObjectSpace::RemoveAllocationObserver(Self::code_lo_space(this) as *mut LargeObjectSpace, observer);
    }

    pub unsafe fn PauseAllocationObservers(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::PauseAllocationObservers(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).new_space_allocator_
            ));
        }
        MainAllocator::PauseAllocationObservers(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).old_space_allocator_));
        MainAllocator::PauseAllocationObservers(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).trusted_space_allocator_
        ));
        MainAllocator::PauseAllocationObservers(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).code_space_allocator_));
    }

    pub unsafe fn ResumeAllocationObservers(this: *mut Self) {
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).new_space_allocator_,
        ) {
            MainAllocator::ResumeAllocationObservers(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).new_space_allocator_
            ));
        }
        MainAllocator::ResumeAllocationObservers(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).old_space_allocator_));
        MainAllocator::ResumeAllocationObservers(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(
            &raw mut (*this).trusted_space_allocator_
        ));
        MainAllocator::ResumeAllocationObservers(__Cr_optional_695cf::<
            MainAllocator,
            __optional_move_base_MainAllocator_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).code_space_allocator_));
    }

    pub unsafe fn InitializeOncePerProcess() { Self::SetAllocationGcInterval((*v8_flags.p()).gc_interval.to_i32()); }

    pub unsafe fn SetAllocationGcInterval(allocation_gc_interval: i32) {
        <__Cr___atomic_base_65f19<i32>>::store(
            &raw mut (*HeapAllocator_allocation_gc_interval_.p()).base.base,
            allocation_gc_interval,
            memory_order_relaxed,
        );
    }
}

pub static HeapAllocator_allocation_gc_interval_: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __Cr___atomic_base_b8bb1::<i32> {
        base: __Cr___atomic_base_65f19::<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>> {
            __a_: __cxx_atomic_impl::<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>> {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<i32> { __a_value: -1 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

impl HeapAllocator {
    /// See `allocation_timeout_`.
    pub unsafe fn SetAllocationTimeout(this: *mut Self, allocation_timeout: i32) {
        if allocation_timeout > 0 {
            (*this).allocation_timeout_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(allocation_timeout);
        } else {
            __Cr___optional_destruct_base_48189::<i32>::reset(
                &raw mut (*this).allocation_timeout_.base.base.base.base.base.base,
            );
        }
    }

    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) {
        if (*v8_flags.p()).random_gc_interval.to_i32() > 0 {
            let new_timeout = RandomNumberGenerator::NextInt_i32(
                Isolate::fuzzer_rng(Heap::isolate((*this).heap_)),
                (*v8_flags.p()).random_gc_interval.to_i32(),
            )
            .wrapping_add(1);
            // Reset the allocation timeout, but make sure to allow at least a few
            // allocations after a collection. The reason for this is that we have a lot
            // of allocation sequences and we assume that a garbage collection will
            // allow the subsequent allocation attempts to go through.
            let kFewAllocationsHeadroom: i32 = 6;
            let timeout = kFewAllocationsHeadroom.max(new_timeout);
            Self::SetAllocationTimeout(this, timeout);
            return;
        }
        let timeout = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*HeapAllocator_allocation_gc_interval_.p()).base.base,
            memory_order_relaxed,
        );
        Self::SetAllocationTimeout(this, timeout);
    }

    pub unsafe fn ReachedAllocationTimeout(this: *mut Self) -> bool {
        if Heap::always_allocate((*this).heap_) || LocalHeap::IsRetryOfFailedAllocation((*this).local_heap_) {
            return false;
        }
        (*this).allocation_timeout_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
            (*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut (*this).allocation_timeout_))
                .wrapping_sub(1)
                .max(0),
        );
        *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut (*this).allocation_timeout_) <= 0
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
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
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
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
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
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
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

    /// Performs a GC and retries the allocation in a loop. The caller of this
    /// method needs to perform the heap limit check.
    pub unsafe fn CollectGarbageAndRetryAllocation(
        this: *mut Self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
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

/// Allocator for the main thread. All exposed functions internally call the
/// right bottleneck.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocator {
    pub pending_large_object_: atomic_usize,
    pub local_heap_: *mut LocalHeap,
    pub heap_: *mut Heap,
    pub young_pending_allocations_: *mut YoungPendingAllocations,
    pub max_regular_code_object_size_: i32,
    pub spaces_: [*mut Space; (LAST_SPACE as i32 + 1) as usize],
    pub read_only_space_: *mut ReadOnlySpace,
    pub new_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub old_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub trusted_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub code_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    /// Allocators and large-object spaces for the shared spaces. Remain
    /// std::nullopt / nullptr when `!isolate->has_shared_space()`; nullptr
    /// initialization is required so unexpected shared allocations triggered by
    /// in-sandbox corruption fail safely on a null dereference.
    pub shared_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub shared_trusted_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub shared_lo_space_: *mut OldLargeObjectSpace,
    pub shared_trusted_lo_space_: *mut SharedTrustedLargeObjectSpace,
    pub last_young_allocation_: __Cr_optional_15d95<usize>,
    pub last_young_allocation_pointer_: *mut usize,
    /// Specifies how many allocations should be performed until returning
    /// allocation failure (which will eventually lead to garbage collection).
    /// Allocation will fail for any values <=0. See `UpdateAllocationTimeout()`
    /// for how the new timeout is computed.
    pub allocation_timeout_: __Cr_optional_15d95<i32>,
}

impl HeapAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).shared_trusted_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).shared_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).code_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).trusted_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).old_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).new_space_allocator_,
        );
    }
}

pub type HeapAllocator_AllocationRetryMode = u32;
impl HeapAllocator {
    pub const kLightRetry: HeapAllocator_AllocationRetryMode = 0;
    pub const kRetryOrFail: HeapAllocator_AllocationRetryMode = 1;

    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(this: *const Self) -> __Cr_optional_15d95<i32> {
        (*this).allocation_timeout_
    }

    #[inline]
    pub unsafe fn new_space_allocator(this: *mut Self) -> *mut MainAllocator {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_value_cbd4b(
            &raw mut (*this).new_space_allocator_,
        )
    }

    #[inline]
    pub unsafe fn old_space_allocator(this: *mut Self) -> *mut MainAllocator {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_value_cbd4b(
            &raw mut (*this).old_space_allocator_,
        )
    }

    #[inline]
    pub unsafe fn trusted_space_allocator(this: *mut Self) -> *mut MainAllocator {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_value_cbd4b(
            &raw mut (*this).trusted_space_allocator_,
        )
    }

    #[inline]
    pub unsafe fn code_space_allocator(this: *mut Self) -> *mut MainAllocator {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_value_cbd4b(
            &raw mut (*this).code_space_allocator_,
        )
    }

    #[inline]
    pub unsafe fn shared_space_allocator(this: *mut Self) -> *mut MainAllocator {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_value_cbd4b(
            &raw mut (*this).shared_space_allocator_,
        )
    }
}
