// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/main-allocator-inl.h, src/heap/main-allocator.cc, src/heap/main-allocator.h

use crate::include::v8_callbacks::kGCCallbackScheduleIdleGarbageCollection;
use crate::include::v8_internal::{KB, kNullAddress};
use crate::include::v8_platform::task_priority;
use crate::lib::__memory::unique_ptr::{unique_ptr_AllocatorPolicy, unique_ptr_PagedSpaceAllocatorPolicy};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_AllocationCounter_0,
    __optional_move_base_LinearAreaOriginalData_0, __optional_storage_base_AllocationCounter,
    __optional_storage_base_LinearAreaOriginalData, optional_MutexGuard, optional_VMState_1, optional_pair_usize_usize,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_a8df9, pair};
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag, IsNewGenerationTag};
use crate::src::base::build_config::kRegularPageSize;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_b5b25};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, CODE_SPACE, NEW_SPACE, SHARED_SPACE, ThreadKind,
    garbage_collector, kCodeAlignment, kDoubleAligned, kDoubleAlignmentMask, kDoubleSize, kDoubleUnaligned,
    kTaggedAligned, kTaggedSize, thread_kind,
};
use crate::src::copies::base::logging::CmpLTImpl_u32_i32;
use crate::src::copies::base::macros::RoundDown_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::free_list::FreeList;
use crate::src::heap::gc_tracer::GCTracer_Scope;
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, PagedNewSpace, PagedSpaceForNewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpaceBase, PagedSpaceBase_ConcurrentAllocationMutex, PagedSpaceBase_vtable};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::spaces::{PageIteratorImpl, SpaceWithLinearArea, SpaceWithLinearArea_vtable};
use crate::src::heap::sweeper::{Sweeper, Sweeper_SweepingMode, sweeper_sweeping_mode};
use crate::src::objects::heap_object::HeapObject;

impl MainAllocator {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        mut size_in_bytes: StrongAlias<HeapObjectSizeTag, u32>,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
        hint: AllocationHint,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        let result: AllocationResult = if alignment != kTaggedAligned {
            Self::AllocateFastAligned(
                this,
                size_in_bytes,
                std::ptr::null_mut::<StrongAlias<HeapObjectSizeTag, u32>>(),
                alignment,
                origin,
            )
        } else {
            Self::AllocateFastUnaligned(this, size_in_bytes, origin)
        };
        if result.IsFailure() {
            return Self::AllocateRawSlow(this, size_in_bytes, alignment, origin);
        }
        result
    }

    /// Allocates an object from the linear allocation area. Assumes that the
    /// linear allocation area is large enough to fit the object.
    #[inline(always)]
    pub unsafe fn AllocateFastUnaligned(
        this: *mut Self,
        mut size_in_bytes: StrongAlias<HeapObjectSizeTag, u32>,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        if !LinearAllocationArea::CanIncrementTop(
            Self::allocation_info(this),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes) as usize,
        ) {
            return AllocationResult::Failure();
        }
        let obj = HeapObject::FromAddress(LinearAllocationArea::IncrementTop(
            Self::allocation_info(this),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes) as usize,
        ));
        AllocationResult::FromObject(obj)
    }

    /// Tries to allocate an aligned object from the linear allocation area.
    /// Returns nullptr if the linear allocation area does not fit the object.
    /// Otherwise, returns the object pointer and writes the allocation size
    /// (object size + alignment filler size) to the result_aligned_size_in_bytes.
    #[inline(always)]
    pub unsafe fn AllocateFastAligned(
        this: *mut Self,
        mut size_in_bytes: StrongAlias<HeapObjectSizeTag, u32>,
        result_aligned_size_in_bytes: *mut StrongAlias<HeapObjectSizeTag, u32>,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        let top = LinearAllocationArea::top(Self::allocation_info(this));
        let filler_size = Self::GetFillToAlign(top, alignment);
        let mut aligned_size_in_bytes = StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
            (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes))
                .wrapping_add(filler_size as u32),
        );
        if !LinearAllocationArea::CanIncrementTop(
            Self::allocation_info(this),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut aligned_size_in_bytes) as usize,
        ) {
            return AllocationResult::Failure();
        }
        let mut obj = HeapObject::FromAddress(LinearAllocationArea::IncrementTop(
            Self::allocation_info(this),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut aligned_size_in_bytes) as usize,
        ));
        if !result_aligned_size_in_bytes.is_null() {
            *result_aligned_size_in_bytes = aligned_size_in_bytes;
        }
        if filler_size > 0 {
            obj = Heap::PrecedeWithFiller(Self::space_heap(this), obj, filler_size);
        }
        AllocationResult::FromObject(obj)
    }

    #[inline(always)]
    pub unsafe fn TryFreeLast(this: *mut Self, object_address: usize, object_size: i32) -> bool {
        if Self::top(this) != kNullAddress {
            return LinearAllocationArea::DecrementTopIfAdjacent(
                Self::allocation_info(this),
                object_address,
                object_size as usize,
            );
        }
        false
    }

    /// Calculates the actual amount of filler required for a given address at the
    /// given alignment.
    #[inline(always)]
    pub unsafe fn GetFillToAlign(address: usize, alignment: AllocationAlignment) -> i32 {
        if alignment == kDoubleAligned && (address & kDoubleAlignmentMask as usize) != 0 {
            return kTaggedSize;
        }
        if alignment == kDoubleUnaligned && (address & kDoubleAlignmentMask as usize) == 0 {
            return kDoubleSize - kTaggedSize;
        }
        0
    }

    #[inline]
    pub unsafe fn ComputeBlackAllocation(
        is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
    ) -> MainAllocator_BlackAllocation {
        if base_op_eq_T_T_b5b25::<IsNewGenerationTag>(is_new_generation, Self::kNewGeneration) {
            return main_allocator_black_allocation::kAlwaysDisabled;
        }
        if FlagValues::sticky_mark_bits.to_bool() {
            // Allocate black on all non-young spaces.
            return main_allocator_black_allocation::kAlwaysEnabled;
        }
        main_allocator_black_allocation::kEnabledOnMarking
    }

    pub unsafe fn ctor_LocalHeap_ptr(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        space: *mut SpaceWithLinearArea,
        is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
        allocation_info: *mut LinearAllocationArea,
    ) {
        (*this).local_heap_ = local_heap;
        (*this).isolate_heap_ = LocalHeap::heap(local_heap);
        (*this).space_ = space;
        (*this).allocation_counter_ =
            __Cr_optional_695cf::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_new_5e35f();
        (*this).allocation_info_ =
            if !allocation_info.is_null() { allocation_info } else { &raw mut (*this).owned_allocation_info_ };
        (*this).owned_allocation_info_ = LinearAllocationArea::new();
        (*this).extended_limit_ = kNullAddress;
        (*this).linear_area_original_data_ = __Cr_optional_695cf::<
            LinearAreaOriginalData,
            __optional_move_base_LinearAreaOriginalData_0,
        >::__Cr_new_5e35f();
        (*this).allocator_policy_ =
            unique_ptr_AllocatorPolicy::new_165(
                ((**(space as *const *const SpaceWithLinearArea_vtable)).CreateAllocatorPolicy)(space, this)
            );
        let this_1 = (*this).allocator_policy_.op_arrow() as *const AllocatorPolicy;
        (*this).supports_extending_lab_ =
            ((**(this_1 as *const *const AllocatorPolicy_vtable)).SupportsExtendingLAB)(this_1);
        (*this).black_allocation_ = Self::ComputeBlackAllocation(is_new_generation);
        (*this).young_pending_allocations_ = if BaseSpace::identity(&raw const (*space).base.base) == NEW_SPACE {
            Heap::young_pending_allocations((*this).isolate_heap_)
        } else {
            std::ptr::null_mut::<YoungPendingAllocations>()
        };
        rt::check!(!(*this).local_heap_.is_null(), V8_Fatal, c"(local_heap_) != nullptr");
        if LocalHeap::is_main_thread((*this).local_heap_) {
            __Cr_optional_695cf::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_emplace_0_467_0d734(&raw mut (*this).allocation_counter_);
            if BaseSpace::identity(&raw const (*(*this).space_).base.base) != NEW_SPACE {
                __Cr_optional_695cf::<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>::__Cr_emplace_0_467_d4b87(&raw mut (*this).linear_area_original_data_);
            }
        }
    }

    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, space: *mut SpaceWithLinearArea, p3: MainAllocator_InGCTag) {
        (*this).local_heap_ = std::ptr::null_mut::<LocalHeap>();
        (*this).isolate_heap_ = heap;
        (*this).space_ = space;
        (*this).allocation_counter_ =
            __Cr_optional_695cf::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_new_5e35f();
        (*this).allocation_info_ = &raw mut (*this).owned_allocation_info_;
        (*this).owned_allocation_info_ = LinearAllocationArea::new();
        (*this).extended_limit_ = kNullAddress;
        (*this).linear_area_original_data_ = __Cr_optional_695cf::<
            LinearAreaOriginalData,
            __optional_move_base_LinearAreaOriginalData_0,
        >::__Cr_new_5e35f();
        (*this).allocator_policy_ =
            unique_ptr_AllocatorPolicy::new_165(
                ((**(space as *const *const SpaceWithLinearArea_vtable)).CreateAllocatorPolicy)(space, this)
            );
        (*this).supports_extending_lab_ = false;
        (*this).black_allocation_ = main_allocator_black_allocation::kAlwaysDisabled;
        (*this).young_pending_allocations_ = std::ptr::null_mut::<YoungPendingAllocations>();
    }

    pub unsafe fn AlignTopForTesting(this: *mut Self, alignment: AllocationAlignment, offset: i32) -> usize {
        let filler_size = Self::GetFillToAlign(Self::top(this), alignment);
        if filler_size.wrapping_add(offset) != 0 {
            Heap::CreateFillerObjectAt(
                Self::space_heap(this),
                Self::top(this),
                filler_size.wrapping_add(offset),
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            LinearAllocationArea::IncrementTop(Self::allocation_info(this), filler_size.wrapping_add(offset) as usize);
        }
        Self::top(this)
    }

    pub unsafe fn AllocateRawForceAlignmentForTesting(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        let safe_size_in_bytes = StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(size_in_bytes as u32);
        let result = Self::AllocateFastAligned(
            this,
            safe_size_in_bytes,
            std::ptr::null_mut::<StrongAlias<HeapObjectSizeTag, u32>>(),
            alignment,
            origin,
        );
        if result.IsFailure() { Self::AllocateRawSlow(this, safe_size_in_bytes, alignment, origin) } else { result }
    }

    pub unsafe fn IsBlackAllocationEnabled(this: *const Self) -> bool {
        if (*this).black_allocation_ == main_allocator_black_allocation::kAlwaysDisabled {
            return false;
        }
        if (*this).black_allocation_ == main_allocator_black_allocation::kAlwaysEnabled {
            return true;
        }
        IncrementalMarking::black_allocation(Heap::incremental_marking(Self::space_heap(this)))
    }

    pub unsafe fn AddAllocationObserver(this: *mut Self, observer: *mut AllocationObserver) {
        // Adding an allocation observer may decrease the inline allocation limit, so
        // we check here that we don't have an existing LAB.
        rt::check!(
            !AllocationCounter::IsStepInProgress(Self::allocation_counter(this)),
            V8_Fatal,
            c"!allocation_counter().IsStepInProgress()"
        );
        AllocationCounter::AddAllocationObserver(Self::allocation_counter(this), observer);
    }

    pub unsafe fn RemoveAllocationObserver(this: *mut Self, observer: *mut AllocationObserver) {
        // AllocationObserver can remove themselves. So we can't CHECK here that no
        // allocation step is in progress. It is also okay if there are existing LABs
        // because removing an allocation observer can only increase the distance to
        // the next step.
        AllocationCounter::RemoveAllocationObserver(Self::allocation_counter(this), observer);
    }

    pub unsafe fn PauseAllocationObservers(this: *mut Self) {}

    pub unsafe fn ResumeAllocationObservers(this: *mut Self) {}

    pub unsafe fn AdvanceAllocationObservers(this: *mut Self) {
        if Self::SupportsAllocationObserver(this)
            && LinearAllocationArea::top(Self::allocation_info(this)) != 0
            && LinearAllocationArea::start(Self::allocation_info(this))
                != LinearAllocationArea::top(Self::allocation_info(this))
        {
            if Heap::IsAllocationObserverActive(Self::isolate_heap(this)) {
                AllocationCounter::AdvanceAllocationObservers(
                    Self::allocation_counter(this),
                    LinearAllocationArea::top(Self::allocation_info(this))
                        .wrapping_sub(LinearAllocationArea::start(Self::allocation_info(this))),
                );
            }
            Self::MarkLabStartInitialized(this);
        }
    }

    pub unsafe fn MarkLabStartInitialized(this: *mut Self) {
        LinearAllocationArea::ResetStart(Self::allocation_info(this));
    }

    /// Perform an allocation step when the step is reached. size_in_bytes is the
    /// actual size needed for the object (required for InvokeAllocationObservers).
    /// aligned_size_in_bytes is the size of the object including the filler right
    /// before it to reach the right alignment (required to DCHECK the start of the
    /// object). allocation_size is the size of the actual allocation which needs to
    /// be used for the accounting. It can be different from aligned_size_in_bytes in
    /// PagedSpace::AllocateRawAligned, where we have to overallocate in order to be
    /// able to align the allocation afterwards.
    pub unsafe fn InvokeAllocationObservers(
        this: *mut Self,
        soon_object: usize,
        size_in_bytes: usize,
        aligned_size_in_bytes: usize,
        allocation_size: usize,
    ) {
        if !Self::SupportsAllocationObserver(this) || !Heap::IsAllocationObserverActive(Self::isolate_heap(this)) {
            return;
        }
        if allocation_size >= AllocationCounter::NextBytes(Self::allocation_counter(this)) {
            // Only the first object in a LAB should reach the next step.
            // Right now the LAB only contains that one object.
            // Ensure that there is a valid object
            Heap::CreateFillerObjectAt(
                Self::space_heap(this),
                soon_object,
                size_in_bytes as i32,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            // Run AllocationObserver::Step through the AllocationCounter.
            AllocationCounter::InvokeAllocationObservers(
                Self::allocation_counter(this),
                soon_object,
                size_in_bytes,
                allocation_size,
            );
            // Ensure that start/top/limit didn't change.
        }
    }

    /// Slow path of allocation function
    #[inline(never)]
    pub unsafe fn AllocateRawSlow(
        this: *mut Self,
        mut size_in_bytes: StrongAlias<HeapObjectSizeTag, u32>,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        if !Self::EnsureAllocation(this, size_in_bytes, alignment, origin) {
            return AllocationResult::Failure();
        }
        let mut max_aligned_size = StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
            (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes))
                .wrapping_add(Self::GetMaximumFillToAlign(alignment) as u32),
        );
        let mut aligned_size_in_bytes = rt::room!(StrongAlias<HeapObjectSizeTag, u32>);
        let result = Self::AllocateFastAligned(this, size_in_bytes, &raw mut aligned_size_in_bytes, alignment, origin);
        Self::InvokeAllocationObservers(
            this,
            result.ToAddress(),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes) as usize,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut aligned_size_in_bytes) as usize,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut max_aligned_size) as usize,
        );
        result
    }

    pub unsafe fn MakeLinearAllocationAreaIterable(this: *mut Self) {
        if !Self::IsLabValid(this) {
            return;
        }
        let current_top = Self::top(this);
        let current_limit = Self::limit(this);
        if current_top != current_limit {
            Heap::CreateFillerObjectAt(
                Self::space_heap(this),
                current_top,
                current_limit.wrapping_sub(current_top) as i32,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
        }
    }

    pub unsafe fn MarkLinearAllocationAreaBlack(this: *mut Self) {
        let current_top = Self::top(this);
        let current_limit = Self::limit(this);
        if current_top != kNullAddress && current_top != current_limit {
            NormalPage::CreateBlackArea(NormalPage::FromAllocationAreaAddress(current_top), current_top, current_limit);
        }
    }

    pub unsafe fn UnmarkLinearAllocationArea(this: *mut Self) {
        let current_top = Self::top(this);
        let current_limit = Self::limit(this);
        if current_top != kNullAddress && current_top != current_limit {
            NormalPage::DestroyBlackArea(
                NormalPage::FromAllocationAreaAddress(current_top),
                current_top,
                current_limit,
            );
        }
    }

    pub unsafe fn FreeLinearAllocationAreaAndResetFreeList(this: *mut Self) {
        Self::FreeLinearAllocationArea(this);
        let main_space = Heap::paged_space(Self::space_heap(this), Self::identity(this) as i32) as *mut PagedSpaceBase;
        PagedSpaceBase::ResetFreeList(main_space);
    }

    pub unsafe fn MoveOriginalTopForward(this: *mut Self) {
        if Self::SupportsPendingAllocation(this) {
            LinearAreaOriginalData::SetTopAndLimit(
                Self::linear_area_original_data(this),
                Self::top(this),
                Self::extended_limit(this),
            );
        }
        if !(*this).young_pending_allocations_.is_null() {
            YoungPendingAllocations::UpdateLab(
                (*this).young_pending_allocations_,
                Self::top(this),
                Self::extended_limit(this),
            );
        }
    }

    pub unsafe fn ResetLab(this: *mut Self, start: usize, end: usize, extended_end: usize) {
        if Self::IsLabValid(this) {
            BasePage::UpdateHighWaterMark(Self::top(this));
        }
        // This is going to overestimate a bit of the total allocated bytes, since the
        // LAB was not used yet. However the leftover compared to the LAB itself is
        // quite small, so it seems tolerable.
        if !(*this).local_heap_.is_null() {
            Heap::AddTotalAllocatedBytes(LocalHeap::heap((*this).local_heap_), end.wrapping_sub(start));
        }
        LinearAllocationArea::Reset(Self::allocation_info(this), start, end);
        (*this).extended_limit_ = extended_end;
        if Self::SupportsPendingAllocation(this) {
            LinearAreaOriginalData::SetTopAndLimit(Self::linear_area_original_data(this), start, extended_end);
        }
        if !(*this).young_pending_allocations_.is_null() {
            YoungPendingAllocations::UpdateLab((*this).young_pending_allocations_, start, extended_end);
        }
    }

    pub unsafe fn IsPendingAllocation(this: *mut Self, object_address: usize) -> bool {
        let mut parts = LinearAreaOriginalData::GetTopAndLimit(Self::linear_area_original_data(this));
        let top = __Cr_get_T_610_8d36b::<usize, usize>(&raw mut parts);
        let limit = __Cr_get_T_610_04e97::<usize, usize>(&raw mut parts);
        *top != 0 && *top <= object_address && object_address < *limit
    }

    pub unsafe fn EnsureAllocation(
        this: *mut Self,
        mut size_in_bytes: StrongAlias<HeapObjectSizeTag, u32>,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        let _cmp = CmpLTImpl_u32_i32(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes),
            kRegularPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"size_in_bytes.value() < kRegularPageSize");
        let mut vmstate = optional_VMState_1::__Cr_new_5e35f();
        let _vmstate = rt::guard(&raw mut vmstate);
        if Self::is_main_thread(this) {
            optional_VMState_1::__Cr_emplace_Isolate_ptr_ref_467_47113(
                &raw mut vmstate,
                &mut Heap::isolate(Self::isolate_heap(this)),
            );
        }
        let this_1 = (*this).allocator_policy_.op_arrow();
        ((**(this_1 as *const *const AllocatorPolicy_vtable)).EnsureAllocation)(
            this_1,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size_in_bytes) as i32,
            alignment,
            origin,
        )
    }

    pub unsafe fn FreeLinearAllocationArea(this: *mut Self) {
        if !Self::IsLabValid(this) {
            return;
        }
        BasePage::UpdateHighWaterMark(Self::top(this));
        let this_1 = (*this).allocator_policy_.op_arrow();
        ((**(this_1 as *const *const AllocatorPolicy_vtable)).FreeLinearAllocationArea)(this_1);
        if !(*this).young_pending_allocations_.is_null() {
            YoungPendingAllocations::RemoveLab((*this).young_pending_allocations_);
        }
    }

    pub unsafe fn ExtendLAB(this: *mut Self, limit: usize) {
        LinearAllocationArea::SetLimit(Self::allocation_info(this), limit);
    }

    /// When allocation observers are active we may use a lower limit to allow the
    /// observers to 'interrupt' earlier than the natural limit. Given a linear
    /// area bounded by [start, end), this function computes the limit to use to
    /// allow proper observation based on existing observers. min_size specifies
    /// the minimum size that the limited area should have.
    pub unsafe fn ComputeLimit(this: *const Self, start: usize, end: usize, min_size: usize) -> usize {
        // Use the full LAB when allocation observers aren't enabled.
        if !Self::SupportsAllocationObserver(this) {
            return end;
        }
        // LABs with allocation observers are only used outside GC and on the main
        // thread.
        if !Heap::IsInlineAllocationEnabled(Self::isolate_heap(this)) {
            // LABs are disabled, so we fit the requested area exactly.
            return start.wrapping_add(min_size);
        }
        // When LABs are enabled, pick the largest possible LAB size by default.
        let mut step_size = end.wrapping_sub(start);
        if Heap::IsAllocationObserverActive(Self::isolate_heap(this)) {
            // Ensure there are no unaccounted allocations.
            let step = AllocationCounter::NextBytes(Self::allocation_counter_const(this));
            // Generated code may allocate inline from the linear allocation area. To
            // make sure we can observe these allocations, we use a lower limit.
            let rounded_step =
                RoundDown_i32(step.wrapping_sub(1) as i32, Self::ObjectAlignment(this) as isize) as usize;
            step_size = step_size.min(rounded_step);
        }
        if (*v8_flags.p()).stress_marking.to_u32() != 0 {
            step_size = step_size.min(64);
        }
        start.wrapping_add(step_size.max(min_size))
    }

    pub unsafe fn EnsureAllocationForTesting(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        Self::EnsureAllocation(
            this,
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(size_in_bytes as u32),
            alignment,
            origin,
        )
    }

    pub unsafe fn ObjectAlignment(this: *const Self) -> i32 {
        if Self::identity(this) == CODE_SPACE { kCodeAlignment as i32 } else { kTaggedSize }
    }

    pub unsafe fn GetMaximumFillToAlign(alignment: AllocationAlignment) -> i32 {
        match alignment {
            kTaggedAligned => 0,
            kDoubleAligned | kDoubleUnaligned => kDoubleSize - kTaggedSize,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn identity(this: *const Self) -> AllocationSpace {
        BaseSpace::identity(&raw const (*(*this).space_).base.base)
    }

    pub unsafe fn is_main_thread(this: *const Self) -> bool {
        !Self::in_gc(this) && LocalHeap::is_main_thread(Self::local_heap(this))
    }

    /// Returns true when this LAB is used during GC and the space is in the heap
    /// that is currently collected. This is needed because a GC can directly
    /// promote new space objects into shared space (which might not be currently
    /// collected in worker isolates).
    pub unsafe fn in_gc_for_space(this: *const Self) -> bool {
        Self::in_gc(this) && Self::isolate_heap(this) == Self::space_heap(this)
    }

    pub unsafe fn space_heap(this: *const Self) -> *mut Heap { BaseSpace::heap(&raw const (*(*this).space_).base.base) }
}

impl AllocatorPolicy {
    pub unsafe fn ctor(this: *mut Self, allocator: *mut MainAllocator) {
        (*this).vptr = &raw const AllocatorPolicy_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator_ = allocator;
    }

    pub unsafe fn space_heap(this: *const Self) -> *mut Heap { MainAllocator::space_heap((*this).allocator_) }

    pub unsafe fn isolate_heap(this: *const Self) -> *mut Heap { MainAllocator::isolate_heap((*this).allocator_) }
}

impl SemiSpaceNewSpaceAllocatorPolicy {
    pub unsafe fn EnsureAllocation(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        let mut guard = optional_MutexGuard::__Cr_new_5e35f();
        let _guard = rt::guard(&raw mut guard);
        if MainAllocator::in_gc((*this).base.allocator_) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut guard,
                &mut NewSpace::mutex((*this).space_ as *mut NewSpace),
            );
        }
        Self::FreeLinearAllocationAreaUnsynchronized(this);
        let mut allocation_result = SemiSpaceNewSpace::Allocate((*this).space_, size_in_bytes, alignment);
        if !optional_pair_usize_usize::__Cr_to_bool_const_f2ef7(&raw const allocation_result) {
            if !SemiSpaceNewSpace::ReachedTargetCapacity((*this).space_) {
                // If allocation failed even though we have not even grown the space to
                // its target capacity yet, we can bail out early.
                return false;
            }
            if !Heap::ShouldExpandYoungGenerationOnSlowAllocation(
                BaseSpace::heap((*this).space_ as *const BaseSpace),
                NormalPage::kPageSize as usize,
            ) {
                return false;
            }
            optional_pair_usize_usize::__Cr_op_assign_T_ade19(
                &raw mut allocation_result,
                &mut SemiSpaceNewSpace::AllocateOnNewPageBeyondCapacity((*this).space_, size_in_bytes, alignment),
            );
            if !optional_pair_usize_usize::__Cr_to_bool_const_f2ef7(&raw const allocation_result) {
                return false;
            }
        }
        let start = (*optional_pair_usize_usize::__Cr_op_arrow_27cff(&raw mut allocation_result)).first;
        let end = (*optional_pair_usize_usize::__Cr_op_arrow_27cff(&raw mut allocation_result)).second;
        let filler_size = MainAllocator::GetFillToAlign(start, alignment);
        let aligned_size_in_bytes = size_in_bytes.wrapping_add(filler_size);
        let limit: usize = if MainAllocator::in_gc((*this).base.allocator_) {
            // During GC we allow multiple LABs in new space and since Allocate() above
            // returns the whole remaining page by default, we limit the size of the LAB
            // here.
            let used = aligned_size_in_bytes.max(Self::kLabSizeInGC) as usize;
            end.min(start.wrapping_add(used))
        } else {
            MainAllocator::ComputeLimit((*this).base.allocator_, start, end, aligned_size_in_bytes as usize)
        };
        let _cmp = CmpLEImpl_usize_usize(limit, end);
        rt::check!(_cmp, V8_Fatal, c"limit <= end");
        if limit != end {
            SemiSpaceNewSpace::Free((*this).space_, limit, end);
        }
        MainAllocator::ResetLab((*this).base.allocator_, start, limit, limit);
        SemiSpace::AddRangeToActiveSystemPages(
            SemiSpaceNewSpace::to_space((*this).space_),
            MainAllocator::top((*this).base.allocator_),
            MainAllocator::limit((*this).base.allocator_),
        );
        true
    }

    pub unsafe fn FreeLinearAllocationArea(this: *mut Self) {
        if !MainAllocator::IsLabValid((*this).base.allocator_) {
            return;
        }
        let mut guard = optional_MutexGuard::__Cr_new_5e35f();
        let _guard = rt::guard(&raw mut guard);
        if MainAllocator::in_gc((*this).base.allocator_) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut guard,
                &mut NewSpace::mutex((*this).space_ as *mut NewSpace),
            );
        }
        Self::FreeLinearAllocationAreaUnsynchronized(this);
    }

    pub unsafe fn FreeLinearAllocationAreaUnsynchronized(this: *mut Self) {
        if !MainAllocator::IsLabValid((*this).base.allocator_) {
            return;
        }
        let current_top = MainAllocator::top((*this).base.allocator_);
        let current_limit = MainAllocator::limit((*this).base.allocator_);
        MainAllocator::AdvanceAllocationObservers((*this).base.allocator_);
        MainAllocator::ResetLab((*this).base.allocator_, kNullAddress, kNullAddress, kNullAddress);
        SemiSpaceNewSpace::Free((*this).space_, current_top, current_limit);
    }
}

impl PagedNewSpaceAllocatorPolicy {
    pub unsafe fn ctor(this: *mut Self, space: *mut PagedNewSpace, allocator: *mut MainAllocator) {
        AllocatorPolicy::ctor(this as *mut AllocatorPolicy, allocator);
        (*this).base.vptr = &raw const PagedNewSpaceAllocatorPolicy_VTABLE.0.0.slots as *const rt::Table;
        (*this).space_ = space;
        let p_1 = rt::operator_new(size_of::<PagedSpaceAllocatorPolicy>()) as *mut PagedSpaceAllocatorPolicy;
        PagedSpaceAllocatorPolicy::ctor(p_1, PagedNewSpace::paged_space(space) as *mut PagedSpaceBase, allocator);
        (*this).paged_space_allocator_policy_ = unique_ptr_PagedSpaceAllocatorPolicy::new_165(p_1);
    }

    pub unsafe fn EnsureAllocation(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        if !(*PagedNewSpace::paged_space((*this).space_)).last_lab_page_.is_null() {
            MutablePage::DecreaseAllocatedLabSize(
                (*PagedNewSpace::paged_space((*this).space_)).last_lab_page_ as *mut MutablePage,
                MainAllocator::limit((*this).base.allocator_).wrapping_sub(MainAllocator::top((*this).base.allocator_)),
            );
            MainAllocator::ExtendLAB((*this).base.allocator_, MainAllocator::top((*this).base.allocator_));
            // No need to write a filler to the remaining lab because it will either be
            // reallocated if the lab can be extended or freed otherwise.
        }
        if !PagedSpaceAllocatorPolicy::EnsureAllocation(
            (*this).paged_space_allocator_policy_.op_arrow(),
            size_in_bytes,
            alignment,
            origin,
        ) {
            if !Self::TryAllocatePage(this, size_in_bytes, origin) {
                if !Self::WaitForSweepingForAllocation(this, size_in_bytes, origin) {
                    return false;
                }
            }
        }
        (*PagedNewSpace::paged_space((*this).space_)).last_lab_page_ =
            NormalPage::FromAllocationAreaAddress(MainAllocator::top((*this).base.allocator_));
        MutablePage::IncreaseAllocatedLabSize(
            (*PagedNewSpace::paged_space((*this).space_)).last_lab_page_ as *mut MutablePage,
            MainAllocator::limit((*this).base.allocator_).wrapping_sub(MainAllocator::top((*this).base.allocator_)),
        );
        if IncrementalMarking::IsMinorMarking(Heap::incremental_marking(AllocatorPolicy::space_heap(
            this as *const AllocatorPolicy,
        ))) {
            ConcurrentMarking::RescheduleJobIfNeeded(
                Heap::concurrent_marking(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
                garbage_collector::MINOR_MARK_SWEEPER,
                task_priority::kUserVisible,
            );
        }
        true
    }

    pub unsafe fn WaitForSweepingForAllocation(this: *mut Self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        // This method should be called only when there are no more pages for main
        // thread to sweep.
        if !(*v8_flags.p()).concurrent_sweeping.to_bool()
            || !Heap::sweeping_in_progress(AllocatorPolicy::space_heap(this as *const AllocatorPolicy))
        {
            return false;
        }
        let sweeper = Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy));
        if !Sweeper::AreMinorSweeperTasksRunning(sweeper) && !Sweeper::ShouldRefillFreelistForSpace(sweeper, NEW_SPACE)
        {
            // All pages are already swept and relinked to the free list
            return false;
        }
        // When getting here we know that any unswept new space page is currently
        // being handled by a concurrent sweeping thread. Rather than try to cancel
        // tasks and restart them, we wait "per page". This should be faster.
        let mut begin_1 = PagedNewSpace::begin((*this).space_);
        let end_1 = PagedNewSpace::end((*this).space_);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            if !MutablePage::SweepingDone(p as *const MutablePage) {
                Sweeper::WaitForPageToBeSwept(sweeper, p);
            }
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        PagedSpaceBase::RefillFreeList(PagedNewSpace::paged_space((*this).space_) as *mut PagedSpaceBase);
        PagedSpaceAllocatorPolicy::TryAllocationFromFreeList(
            (*this).paged_space_allocator_policy_.op_arrow(),
            size_in_bytes as usize,
            origin,
        )
    }
}

pub unsafe fn IsPagedNewSpaceAtFullCapacity(space: *const PagedNewSpace) -> bool {
    let paged_space = PagedNewSpace::paged_space_const(space);
    if PagedSpaceForNewSpace::UsableCapacity(paged_space) < PagedSpaceForNewSpace::TotalCapacity(paged_space)
        && PagedSpaceForNewSpace::TotalCapacity(paged_space)
            .wrapping_sub(PagedSpaceForNewSpace::UsableCapacity(paged_space))
            >= NormalPage::kPageSize as usize
    {
        // Adding another page would exceed the target capacity of the space.
        return false;
    }
    true
}

impl PagedNewSpaceAllocatorPolicy {
    pub unsafe fn TryAllocatePage(this: *mut Self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        if IsPagedNewSpaceAtFullCapacity((*this).space_)
            && !Heap::ShouldExpandYoungGenerationOnSlowAllocation(
                BaseSpace::heap((*this).space_ as *const BaseSpace),
                NormalPage::kPageSize as usize,
            )
        {
            return false;
        }
        if !PagedSpaceForNewSpace::AllocatePage(PagedNewSpace::paged_space((*this).space_)) {
            return false;
        }
        PagedSpaceAllocatorPolicy::TryAllocationFromFreeList(
            (*this).paged_space_allocator_policy_.op_arrow(),
            size_in_bytes as usize,
            origin,
        )
    }

    pub unsafe fn FreeLinearAllocationArea(this: *mut Self) {
        if !MainAllocator::IsLabValid((*this).base.allocator_) {
            return;
        }
        MutablePage::DecreaseAllocatedLabSize(
            NormalPage::FromAllocationAreaAddress(MainAllocator::top((*this).base.allocator_)) as *mut MutablePage,
            MainAllocator::limit((*this).base.allocator_).wrapping_sub(MainAllocator::top((*this).base.allocator_)),
        );
        PagedSpaceAllocatorPolicy::FreeLinearAllocationAreaUnsynchronized(
            (*this).paged_space_allocator_policy_.op_arrow(),
        );
    }
}

impl PagedSpaceAllocatorPolicy {
    pub unsafe fn EnsureAllocation(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        if MainAllocator::identity((*this).base.allocator_) == NEW_SPACE {
            Heap::StartMinorMSConcurrentMarkingIfNeeded(AllocatorPolicy::space_heap(this as *const AllocatorPolicy));
        }
        if MainAllocator::identity((*this).base.allocator_) != NEW_SPACE
            && !MainAllocator::in_gc((*this).base.allocator_)
        {
            // Start incremental marking before the actual allocation, this allows the
            // allocation function to mark the object black when incremental marking is
            // running.
            Heap::StartIncrementalMarkingIfAllocationLimitIsReached(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                MainAllocator::local_heap((*this).base.allocator_),
                Heap::GCFlagsForIncrementalMarking(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
                kGCCallbackScheduleIdleGarbageCollection,
            );
        }
        // We don't know exactly how much filler we need to align until space is
        // allocated, so assume the worst case.
        size_in_bytes = size_in_bytes.wrapping_add(MainAllocator::GetMaximumFillToAlign(alignment));
        if LinearAllocationArea::top(MainAllocator::allocation_info((*this).base.allocator_))
            .wrapping_add(size_in_bytes as usize)
            <= LinearAllocationArea::limit(MainAllocator::allocation_info((*this).base.allocator_))
        {
            return true;
        }
        Self::RefillLab(this, size_in_bytes, origin)
    }

    pub unsafe fn RefillLab(this: *mut Self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        // Allocation in this space has failed.
        if Self::TryExtendLAB(this, size_in_bytes) {
            return true;
        }
        if Self::TryAllocationFromFreeList(this, size_in_bytes as usize, origin) {
            return true;
        }
        // Don't steal pages from the shared space of the main isolate if running as a
        // client. The issue is that the concurrent marker may be running on the main
        // isolate and may reach the page and read its flags, which will then end up
        // in a race, when the page of the compaction space will be merged back to the
        // main space. For the same reason, don't take swept pages from the main
        // shared space.
        let running_from_client_isolate_and_allocating_in_shared_space =
            MainAllocator::identity((*this).base.allocator_) == SHARED_SPACE
                && !Isolate::is_shared_space_isolate(Heap::isolate(AllocatorPolicy::isolate_heap(
                    this as *const AllocatorPolicy,
                )));
        if running_from_client_isolate_and_allocating_in_shared_space {
            // Avoid OOM crash in the GC in order to invoke NearHeapLimitCallback after
            // GC and give it a chance to increase the heap limit.
            if !Heap::force_oom(AllocatorPolicy::isolate_heap(this as *const AllocatorPolicy))
                && Self::TryExpandAndAllocate(this, size_in_bytes as usize, origin)
            {
                return true;
            }
            return false;
        }
        // Sweeping is still in progress. The sweeper doesn't work with black
        // allocated pages, so it's fine for the compaction space to refill the
        // freelist from just swept pages.
        if Heap::sweeping_in_progress(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)) {
            // First try to refill the free-list, concurrent sweeper threads
            // may have freed some objects in the meantime.
            if Sweeper::ShouldRefillFreelistForSpace(
                Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
                MainAllocator::identity((*this).base.allocator_),
            ) {
                ((**((*this).space_ as *const *const PagedSpaceBase_vtable)).RefillFreeList)((*this).space_);
                // Retry the free list allocation.
                if Self::TryAllocationFromFreeList(this, size_in_bytes as usize, origin) {
                    return true;
                }
            }
            if Self::ContributeToSweeping(this, PagedSpaceAllocatorPolicy_RefillLab_kMaxPagesToSweep as u32) {
                if Self::TryAllocationFromFreeList(this, size_in_bytes as usize, origin) {
                    return true;
                }
            }
        }
        // If there is not enough memory in the compaction space left, try to steal
        // a page from the corresponding "regular" page space.
        // Don't do this though when black allocated pages are enabled and incremental
        // marking is in progress, because otherwise evacuating into a black allocated
        // page will cause the marker to miss the object.
        let incremental_marking_with_black_allocated_pages_is_running = FlagValues::black_allocated_pages.to_bool()
            && IncrementalMarking::IsMajorMarking(Heap::incremental_marking(AllocatorPolicy::space_heap(
                this as *const AllocatorPolicy,
            )));
        if !incremental_marking_with_black_allocated_pages_is_running
            && PagedSpaceBase::is_compaction_space((*this).space_)
        {
            let main_space = Heap::paged_space(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                MainAllocator::identity((*this).base.allocator_) as i32,
            ) as *mut PagedSpaceBase;
            let page = PagedSpaceBase::RemovePageSafe(main_space, size_in_bytes);
            if !page.is_null() {
                // Make sure we don't evacuate into a black allocated page.
                ((**((*this).space_ as *const *const PagedSpaceBase_vtable)).AddPage)((*this).space_, page);
                if Self::TryAllocationFromFreeList(this, size_in_bytes as usize, origin) {
                    return true;
                }
            }
        }
        if MainAllocator::identity((*this).base.allocator_) != NEW_SPACE
            && Heap::ShouldExpandOldGenerationOnSlowAllocation(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                MainAllocator::local_heap((*this).base.allocator_),
                origin,
            )
            && Heap::CanExpandOldGeneration(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                PagedSpaceBase::AreaSize((*this).space_) as usize,
            )
        {
            if Self::TryExpandAndAllocate(this, size_in_bytes as usize, origin) {
                return true;
            }
        }
        // Try sweeping all pages.
        if Self::ContributeToSweeping(this, u32::MAX) {
            if Self::TryAllocationFromFreeList(this, size_in_bytes as usize, origin) {
                return true;
            }
        }
        if MainAllocator::identity((*this).base.allocator_) != NEW_SPACE
            && MainAllocator::in_gc((*this).base.allocator_)
            && !Heap::force_oom(AllocatorPolicy::space_heap(this as *const AllocatorPolicy))
        {
            // Avoid OOM crash in the GC in order to invoke NearHeapLimitCallback after
            // GC and give it a chance to increase the heap limit.
            if Self::TryExpandAndAllocate(this, size_in_bytes as usize, origin) {
                return true;
            }
        }
        false
    }
}

pub const PagedSpaceAllocatorPolicy_RefillLab_kMaxPagesToSweep: i32 = 1;

impl PagedSpaceAllocatorPolicy {
    pub unsafe fn TryExpandAndAllocate(this: *mut Self, size_in_bytes: usize, origin: AllocationOrigin) -> bool {
        // Run in a loop because concurrent threads might allocate from the new free
        // list entries before this thread gets a chance.
        while PagedSpaceBase::TryExpand((*this).space_, MainAllocator::local_heap((*this).base.allocator_), origin) {
            if Self::TryAllocationFromFreeList(this, size_in_bytes, origin) {
                return true;
            }
        }
        false
    }

    /// Returns true if allocation may be possible after sweeping.
    pub unsafe fn ContributeToSweeping(this: *mut Self, max_pages: u32) -> bool {
        if !Heap::sweeping_in_progress_for_space(
            AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
            MainAllocator::identity((*this).base.allocator_),
        ) {
            return false;
        }
        if Sweeper::IsSweepingDoneForSpace(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            MainAllocator::identity((*this).base.allocator_),
        ) {
            return false;
        }
        let is_main_thread = MainAllocator::is_main_thread((*this).base.allocator_)
            || (MainAllocator::in_gc((*this).base.allocator_)
                && Heap::IsMainThread(AllocatorPolicy::isolate_heap(this as *const AllocatorPolicy)));
        let sweeping_scope_kind: ThreadKind =
            if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground };
        let sweeping_scope_id = Sweeper::GetTracingScope(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            MainAllocator::identity((*this).base.allocator_),
            is_main_thread,
        );
        let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer(AllocatorPolicy::isolate_heap(this as *const AllocatorPolicy)),
            sweeping_scope_id,
            sweeping_scope_kind,
        ));
        // Cleanup invalidated old-to-new refs for compaction space in the
        // final atomic pause.
        let sweeping_mode: Sweeper_SweepingMode = if MainAllocator::in_gc_for_space((*this).base.allocator_) {
            sweeper_sweeping_mode::kEagerDuringGC
        } else {
            sweeper_sweeping_mode::kLazyOrConcurrent
        };
        if !Sweeper::ParallelSweepSpace(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            MainAllocator::identity((*this).base.allocator_),
            sweeping_mode,
            is_main_thread,
            max_pages,
        ) {
            return false;
        }
        ((**((*this).space_ as *const *const PagedSpaceBase_vtable)).RefillFreeList)((*this).space_);
        true
    }

    pub unsafe fn SetLinearAllocationArea(this: *mut Self, top: usize, limit: usize, end: usize) {
        MainAllocator::ResetLab((*this).base.allocator_, top, limit, end);
        if FlagValues::black_allocated_pages.to_bool() {
            return;
        }
        if top != kNullAddress && top != limit {
            let page = NormalPage::FromAllocationAreaAddress(top);
            if MainAllocator::IsBlackAllocationEnabled((*this).base.allocator_) {
                NormalPage::CreateBlackArea(page, top, limit);
            }
        }
    }

    pub unsafe fn TryAllocationFromFreeList(this: *mut Self, size_in_bytes: usize, origin: AllocationOrigin) -> bool {
        rt::local!(guard, PagedSpaceBase_ConcurrentAllocationMutex);
        PagedSpaceBase_ConcurrentAllocationMutex::ctor(guard, (*this).space_);
        let _guard = rt::guard(guard);
        // Don't free list allocate if there is linear space available.
        let mut new_node_size: usize = 0;
        let new_node = FreeList::Allocate(
            (*(*this).space_).base.base.free_list_.op_arrow(),
            BaseSpace::heap((*this).space_ as *const BaseSpace),
            size_in_bytes,
            &raw mut new_node_size,
            origin,
        );
        if new_node.base.is_null() {
            return false;
        }
        // The old-space-step might have finished sweeping and restarted marking.
        // Verify that it did not turn the page of the new node into an evacuation
        // candidate.
        // Mark the old linear allocation area with a free space map so it can be
        // skipped when scanning the heap.  This also puts it back in the free list
        // if it is big enough.
        Self::FreeLinearAllocationAreaUnsynchronized(this);
        // Memory in the linear allocation area is counted as allocated.  We may free
        // a little of this again immediately - see below.
        let page = NormalPage::FromHeapObject(new_node.base);
        PagedSpaceBase::IncreaseAllocatedBytes((*this).space_, new_node_size, page);
        let start = new_node.base.address();
        let mut end = new_node.base.address().wrapping_add(new_node_size);
        let limit = MainAllocator::ComputeLimit((*this).base.allocator_, start, end, size_in_bytes);
        if limit != end {
            if !MainAllocator::supports_extending_lab((*this).base.allocator_) {
                PagedSpaceBase::Free((*this).space_, limit, end.wrapping_sub(limit));
                end = limit;
            } else {
                Heap::CreateFillerObjectAt(
                    AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                    limit,
                    end.wrapping_sub(limit) as i32,
                    StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                    __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                );
            }
        }
        Self::SetLinearAllocationArea(this, start, limit, end);
        PagedSpaceBase::AddRangeToActiveSystemPages((*this).space_, page, start, limit);
        true
    }

    pub unsafe fn TryExtendLAB(this: *mut Self, size_in_bytes: i32) -> bool {
        if !MainAllocator::supports_extending_lab((*this).base.allocator_) {
            return false;
        }
        let current_top = MainAllocator::top((*this).base.allocator_);
        if current_top == kNullAddress {
            return false;
        }
        let current_limit = MainAllocator::limit((*this).base.allocator_);
        let max_limit = MainAllocator::extended_limit((*this).base.allocator_);
        if current_top.wrapping_add(size_in_bytes as usize) > max_limit {
            return false;
        }
        MainAllocator::AdvanceAllocationObservers((*this).base.allocator_);
        let new_limit =
            MainAllocator::ComputeLimit((*this).base.allocator_, current_top, max_limit, size_in_bytes as usize);
        MainAllocator::ExtendLAB((*this).base.allocator_, new_limit);
        Heap::CreateFillerObjectAt(
            AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
            new_limit,
            max_limit.wrapping_sub(new_limit) as i32,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        let page = NormalPage::FromAddress(current_top);
        // No need to create a black allocation area since new space doesn't use
        // black allocation.
        PagedSpaceBase::AddRangeToActiveSystemPages((*this).space_, page, current_limit, new_limit);
        true
    }

    pub unsafe fn FreeLinearAllocationArea(this: *mut Self) {
        if !MainAllocator::IsLabValid((*this).base.allocator_) {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex((*this).space_)));
        Self::FreeLinearAllocationAreaUnsynchronized(this);
    }

    pub unsafe fn FreeLinearAllocationAreaUnsynchronized(this: *mut Self) {
        if !MainAllocator::IsLabValid((*this).base.allocator_) {
            return;
        }
        let current_top = MainAllocator::top((*this).base.allocator_);
        let current_limit = MainAllocator::limit((*this).base.allocator_);
        let current_max_limit = MainAllocator::extended_limit((*this).base.allocator_);
        MainAllocator::AdvanceAllocationObservers((*this).base.allocator_);
        if !FlagValues::black_allocated_pages.to_bool() {
            if current_top != current_limit && MainAllocator::IsBlackAllocationEnabled((*this).base.allocator_) {
                NormalPage::DestroyBlackArea(NormalPage::FromAddress(current_top), current_top, current_limit);
            }
        }
        MainAllocator::ResetLab((*this).base.allocator_, kNullAddress, kNullAddress, kNullAddress);
        PagedSpaceBase::Free((*this).space_, current_top, current_max_limit.wrapping_sub(current_top));
    }
}

impl LinearAreaOriginalData {
    pub unsafe fn GetTopAndLimit(this: *const Self) -> pair<usize, usize> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*(this as *mut Self)).mutex_));
        __Cr_make_pair_T_T_525_a8df9::<usize, usize>((*this).original_top_, (*this).original_limit_)
    }

    pub unsafe fn SetTopAndLimit(this: *mut Self, top: usize, limit: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).mutex_));
        (*this).original_top_ = top;
        (*this).original_limit_ = limit;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorPolicy_vtable {
    pub destroy: unsafe fn(*mut AllocatorPolicy),
    pub delete: unsafe fn(*mut AllocatorPolicy),
    pub EnsureAllocation: unsafe fn(*mut AllocatorPolicy, i32, AllocationAlignment, AllocationOrigin) -> bool,
    pub FreeLinearAllocationArea: unsafe fn(*mut AllocatorPolicy),
    pub SupportsExtendingLAB: unsafe fn(*const AllocatorPolicy) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorPolicy {
    pub vptr: *const rt::Table,
    pub allocator_: *mut MainAllocator,
}

pub static AllocatorPolicy_VTABLE: rt::Const<(rt::VTable<AllocatorPolicy_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocatorPolicy_vtable {
        destroy: AllocatorPolicy::dtor,
        delete: |p0| unsafe {
            AllocatorPolicy::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EnsureAllocation: |p0, p1, p2, p3| rt::pure_virtual(),
        FreeLinearAllocationArea: |p0| rt::pure_virtual(),
        SupportsExtendingLAB: AllocatorPolicy::SupportsExtendingLAB,
    },
},));

impl AllocatorPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn SupportsExtendingLAB(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space_: *mut SemiSpaceNewSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpaceAllocatorPolicy_vtable {
    pub destroy: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy),
    pub delete: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy),
    pub EnsureAllocation:
        unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy, i32, AllocationAlignment, AllocationOrigin) -> bool,
    pub FreeLinearAllocationArea: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy),
    pub SupportsExtendingLAB: unsafe fn(*const SemiSpaceNewSpaceAllocatorPolicy) -> bool,
}

pub static SemiSpaceNewSpaceAllocatorPolicy_VTABLE: rt::Const<(rt::VTable<SemiSpaceNewSpaceAllocatorPolicy_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SemiSpaceNewSpaceAllocatorPolicy_vtable {
            destroy: SemiSpaceNewSpaceAllocatorPolicy::dtor,
            delete: |p0| unsafe {
                SemiSpaceNewSpaceAllocatorPolicy::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EnsureAllocation: SemiSpaceNewSpaceAllocatorPolicy::EnsureAllocation,
            FreeLinearAllocationArea: SemiSpaceNewSpaceAllocatorPolicy::FreeLinearAllocationArea,
            SupportsExtendingLAB: |p0| unsafe { AllocatorPolicy::SupportsExtendingLAB(p0 as *const AllocatorPolicy) },
        },
    },));

impl SemiSpaceNewSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocatorPolicy::dtor(this as *mut AllocatorPolicy); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, space: *mut SemiSpaceNewSpace, allocator: *mut MainAllocator) {
        AllocatorPolicy::ctor(this as *mut AllocatorPolicy, allocator);
        (*this).base.vptr = &raw const SemiSpaceNewSpaceAllocatorPolicy_VTABLE.0.0.slots as *const rt::Table;
        (*this).space_ = space;
    }

    pub const kLabSizeInGC: i32 = 32 * KB;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space_: *mut PagedSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceAllocatorPolicy_vtable {
    pub destroy: unsafe fn(*mut PagedSpaceAllocatorPolicy),
    pub delete: unsafe fn(*mut PagedSpaceAllocatorPolicy),
    pub EnsureAllocation: unsafe fn(*mut PagedSpaceAllocatorPolicy, i32, AllocationAlignment, AllocationOrigin) -> bool,
    pub FreeLinearAllocationArea: unsafe fn(*mut PagedSpaceAllocatorPolicy),
    pub SupportsExtendingLAB: unsafe fn(*const PagedSpaceAllocatorPolicy) -> bool,
}

pub static PagedSpaceAllocatorPolicy_VTABLE: rt::Const<(rt::VTable<PagedSpaceAllocatorPolicy_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PagedSpaceAllocatorPolicy_vtable {
            destroy: PagedSpaceAllocatorPolicy::dtor,
            delete: |p0| unsafe {
                PagedSpaceAllocatorPolicy::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EnsureAllocation: PagedSpaceAllocatorPolicy::EnsureAllocation,
            FreeLinearAllocationArea: PagedSpaceAllocatorPolicy::FreeLinearAllocationArea,
            SupportsExtendingLAB: |p0| unsafe { AllocatorPolicy::SupportsExtendingLAB(p0 as *const AllocatorPolicy) },
        },
    },));

impl PagedSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocatorPolicy::dtor(this as *mut AllocatorPolicy); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, space: *mut PagedSpaceBase, allocator: *mut MainAllocator) {
        AllocatorPolicy::ctor(this as *mut AllocatorPolicy, allocator);
        (*this).base.vptr = &raw const PagedSpaceAllocatorPolicy_VTABLE.0.0.slots as *const rt::Table;
        (*this).space_ = space;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space_: *mut PagedNewSpace,
    pub paged_space_allocator_policy_: unique_ptr_PagedSpaceAllocatorPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpaceAllocatorPolicy_vtable {
    pub destroy: unsafe fn(*mut PagedNewSpaceAllocatorPolicy),
    pub delete: unsafe fn(*mut PagedNewSpaceAllocatorPolicy),
    pub EnsureAllocation:
        unsafe fn(*mut PagedNewSpaceAllocatorPolicy, i32, AllocationAlignment, AllocationOrigin) -> bool,
    pub FreeLinearAllocationArea: unsafe fn(*mut PagedNewSpaceAllocatorPolicy),
    pub SupportsExtendingLAB: unsafe fn(*const PagedNewSpaceAllocatorPolicy) -> bool,
}

pub static PagedNewSpaceAllocatorPolicy_VTABLE: rt::Const<(rt::VTable<PagedNewSpaceAllocatorPolicy_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PagedNewSpaceAllocatorPolicy_vtable {
            destroy: PagedNewSpaceAllocatorPolicy::dtor,
            delete: |p0| unsafe {
                PagedNewSpaceAllocatorPolicy::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EnsureAllocation: PagedNewSpaceAllocatorPolicy::EnsureAllocation,
            FreeLinearAllocationArea: PagedNewSpaceAllocatorPolicy::FreeLinearAllocationArea,
            SupportsExtendingLAB: PagedNewSpaceAllocatorPolicy::SupportsExtendingLAB,
        },
    },));

impl PagedNewSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PagedSpaceAllocatorPolicy::__Cr_dtor_20e26(&raw mut (*this).paged_space_allocator_policy_);
        AllocatorPolicy::dtor(this as *mut AllocatorPolicy);
    }

    #[inline]
    pub unsafe fn SupportsExtendingLAB(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearAreaOriginalData {
    /// The top and the limit at the time of setting the linear allocation area.
    /// These values can be accessed by background tasks. Protected by mutex_.
    pub original_top_: usize,
    pub original_limit_: usize,
    /// Protects original_top_ and original_limit_.
    pub mutex_: Mutex,
}

impl LinearAreaOriginalData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).original_top_ = 0;
        (*this).original_limit_ = 0;
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).mutex_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainAllocator {
    /// The current main or background thread's LocalHeap. nullptr for GC threads.
    pub local_heap_: *mut LocalHeap,
    pub isolate_heap_: *mut Heap,
    pub space_: *mut SpaceWithLinearArea,
    pub allocation_counter_: __Cr_optional_695cf<AllocationCounter, __optional_move_base_AllocationCounter_0>,
    pub allocation_info_: *mut LinearAllocationArea,
    /// This memory is used if no LinearAllocationArea& is passed in as argument.
    pub owned_allocation_info_: LinearAllocationArea,
    /// Some spaces support "extending" of LABs (see supports_extending_lab()).
    /// This helps to avoid fragmentation on pages due to LAB allocation. It is
    /// also a fast path for allocation that avoids free list allocation.
    pub extended_limit_: usize,
    pub linear_area_original_data_:
        __Cr_optional_695cf<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>,
    pub allocator_policy_: unique_ptr_AllocatorPolicy,
    pub supports_extending_lab_: bool,
    pub black_allocation_: MainAllocator_BlackAllocation,
    pub young_pending_allocations_: *mut YoungPendingAllocations,
}

impl rt::Destroy for MainAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MainAllocator) { MainAllocator::dtor(this) }
}

impl MainAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AllocatorPolicy::__Cr_dtor_158c7(&raw mut (*this).allocator_policy_);
        __Cr_optional_695cf::<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>::__Cr_dtor_95a2d(
            &raw mut (*this).linear_area_original_data_,
        );
        __Cr_optional_695cf::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_dtor_98bc0(
            &raw mut (*this).allocation_counter_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainAllocator_InGCTag {
    pub _empty: u8,
}

impl MainAllocator {
    pub const kInGC: MainAllocator_InGCTag = MainAllocator_InGCTag { _empty: 0 };
}

pub static MainAllocator_kInGC_: rt::Const<MainAllocator_InGCTag> = rt::Const::new(MainAllocator::kInGC);

impl MainAllocator {
    pub const kNewGeneration: StrongAlias<IsNewGenerationTag, bool> =
        StrongAlias::<IsNewGenerationTag, bool> { value_: true, _of: std::marker::PhantomData };
}

pub static MainAllocator_kNewGeneration_: rt::Const<StrongAlias<IsNewGenerationTag, bool>> =
    rt::Const::new(MainAllocator::kNewGeneration);

impl MainAllocator {
    pub const kOldGeneration: StrongAlias<IsNewGenerationTag, bool> =
        StrongAlias::<IsNewGenerationTag, bool> { value_: false, _of: std::marker::PhantomData };
}

pub static MainAllocator_kOldGeneration_: rt::Const<StrongAlias<IsNewGenerationTag, bool>> =
    rt::Const::new(MainAllocator::kOldGeneration);

impl MainAllocator {
    #[inline]
    pub unsafe fn top(this: *const Self) -> usize { LinearAllocationArea::top((*this).allocation_info_) }

    #[inline]
    pub unsafe fn limit(this: *const Self) -> usize { LinearAllocationArea::limit((*this).allocation_info_) }

    #[inline]
    pub unsafe fn allocation_info(this: *mut Self) -> *mut LinearAllocationArea { (*this).allocation_info_ }

    #[inline]
    pub unsafe fn allocation_counter(this: *mut Self) -> *mut AllocationCounter {
        __Cr_optional_695cf::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_value_cbd4b(
            &raw mut (*this).allocation_counter_,
        )
    }

    #[inline]
    pub unsafe fn allocation_counter_const(this: *const Self) -> *const AllocationCounter {
        __Cr_optional_695cf::<AllocationCounter, __optional_move_base_AllocationCounter_0>::__Cr_value_const_742f3(
            &raw const (*this).allocation_counter_,
        )
    }

    /// Checks whether the LAB is currently in use.
    #[inline(always)]
    pub unsafe fn IsLabValid(this: *const Self) -> bool {
        LinearAllocationArea::top((*this).allocation_info_) != kNullAddress
    }
}

pub type MainAllocator_BlackAllocation = i32;
pub mod main_allocator_black_allocation {
    pub const kAlwaysEnabled: i32 = 0;
    pub const kAlwaysDisabled: i32 = 1;
    pub const kEnabledOnMarking: i32 = 2;
}

impl MainAllocator {
    #[inline]
    pub unsafe fn linear_area_original_data(this: *mut Self) -> *mut LinearAreaOriginalData {
        __Cr_optional_695cf::<LinearAreaOriginalData, __optional_move_base_LinearAreaOriginalData_0>::__Cr_value_cdb01(
            &raw mut (*this).linear_area_original_data_,
        )
    }

    #[inline]
    pub unsafe fn SupportsAllocationObserver(this: *const Self) -> bool {
        __optional_storage_base_AllocationCounter::__Cr_has_value_const_c7ad7(
            &raw const (*this).allocation_counter_.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn SupportsPendingAllocation(this: *const Self) -> bool {
        __optional_storage_base_LinearAreaOriginalData::__Cr_has_value_const_c7ad7(
            &raw const (*this).linear_area_original_data_.base.base.base.base.base,
        )
    }

    /// Returns true when this LAB is used during GC.
    #[inline]
    pub unsafe fn in_gc(this: *const Self) -> bool { (*this).local_heap_.is_null() }

    #[inline]
    pub unsafe fn extended_limit(this: *const Self) -> usize { (*this).extended_limit_ }

    #[inline]
    pub unsafe fn supports_extending_lab(this: *const Self) -> bool { (*this).supports_extending_lab_ }

    #[inline]
    pub unsafe fn local_heap(this: *const Self) -> *mut LocalHeap { (*this).local_heap_ }

    /// The heap for the current thread (respectively LocalHeap). See comment for
    /// `space_heap()` as well.
    #[inline]
    pub unsafe fn isolate_heap(this: *const Self) -> *mut Heap { (*this).isolate_heap_ }
}
