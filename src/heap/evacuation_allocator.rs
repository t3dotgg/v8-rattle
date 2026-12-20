// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/evacuation-allocator-inl.h, src/heap/evacuation-allocator.cc, src/heap/evacuation-allocator.h

use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_MainAllocator_0};
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, CODE_SPACE, CompactionSpaceKind, NEW_SPACE, OLD_SPACE,
    SHARED_SPACE, TRUSTED_SPACE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::allocation_result::{AllocationResult, allocation_origin};
use crate::src::heap::heap::Heap;
use crate::src::heap::main_allocator::{MainAllocator, MainAllocator_kInGC_};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::{CompactionSpaceCollection, PagedSpaceBase};
use crate::src::objects::tagged::Tagged_HeapObject;

impl EvacuationAllocator {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn Allocate(
        this: *mut Self,
        space: AllocationSpace,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        // TODO(425150995): We should have uint versions for allocation to avoid
        // introducing OOBs via sign-extended ints along the way.
        object_size = object_size;
        match space {
            NEW_SPACE => MainAllocator::AllocateRaw(
                Self::new_space_allocator(this),
                object_size,
                alignment,
                allocation_origin::kGC,
                AllocationHint::new(),
            ),
            OLD_SPACE => MainAllocator::AllocateRaw(
                Self::old_space_allocator(this),
                object_size,
                alignment,
                allocation_origin::kGC,
                AllocationHint::new(),
            ),
            CODE_SPACE => MainAllocator::AllocateRaw(
                Self::code_space_allocator(this),
                object_size,
                alignment,
                allocation_origin::kGC,
                AllocationHint::new(),
            ),
            SHARED_SPACE => MainAllocator::AllocateRaw(
                Self::shared_space_allocator(this),
                object_size,
                alignment,
                allocation_origin::kGC,
                AllocationHint::new(),
            ),
            TRUSTED_SPACE => MainAllocator::AllocateRaw(
                Self::trusted_space_allocator(this),
                object_size,
                alignment,
                allocation_origin::kGC,
                AllocationHint::new(),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn ctor(this: *mut Self, mut heap: *mut Heap, compaction_space_kind: CompactionSpaceKind) {
        (*this).heap_ = heap;
        (*this).new_space_ = Heap::new_space(heap);
        CompactionSpaceCollection::ctor(&raw mut (*this).compaction_spaces_, heap, compaction_space_kind);
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).new_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).old_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).code_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).shared_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::ctor(
            &raw mut (*this).trusted_space_allocator_,
        );
        if !(*this).new_space_.is_null() {
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_Heap_ptr_ref_db33(
                &raw mut (*this).new_space_allocator_,
                &raw mut heap,
                &raw const (*this).new_space_,
                MainAllocator_kInGC_.p(),
            );
        }
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_Heap_ptr_ref_438c(
            &raw mut (*this).old_space_allocator_,
            &raw mut heap,
            &mut CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, OLD_SPACE),
            MainAllocator_kInGC_.p(),
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_Heap_ptr_ref_438c(
            &raw mut (*this).code_space_allocator_,
            &raw mut heap,
            &mut CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, CODE_SPACE),
            MainAllocator_kInGC_.p(),
        );
        if Isolate::has_shared_space(Isolate::FromHeap((*this).heap_)) {
            __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_Heap_ptr_ref_438c(
                &raw mut (*this).shared_space_allocator_,
                &raw mut heap,
                &mut CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, SHARED_SPACE),
                MainAllocator_kInGC_.p(),
            );
        }
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::emplace_Heap_ptr_ref_438c(
            &raw mut (*this).trusted_space_allocator_,
            &raw mut heap,
            &mut CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, TRUSTED_SPACE),
            MainAllocator_kInGC_.p(),
        );
    }

    pub unsafe fn FreeLast(
        this: *mut Self,
        space: AllocationSpace,
        object: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) {
        // TODO(425150995): We should have uint versions for allocation to avoid
        // introducing OOBs via sign-extended ints along the way.
        let unsafe_object_size = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as i32;
        match space {
            NEW_SPACE => {
                Self::FreeLastInMainAllocator(this, Self::new_space_allocator(this), object, unsafe_object_size);
            }
            OLD_SPACE => {
                Self::FreeLastInMainAllocator(this, Self::old_space_allocator(this), object, unsafe_object_size);
            }
            SHARED_SPACE => {
                Self::FreeLastInMainAllocator(this, Self::shared_space_allocator(this), object, unsafe_object_size);
            }
            _ => {
                // Only new and old space supported.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn FreeLastInMainAllocator(
        this: *mut Self,
        allocator: *mut MainAllocator,
        object: Tagged_HeapObject,
        object_size: i32,
    ) {
        if !MainAllocator::TryFreeLast(allocator, object.address(), object_size) {
            // We couldn't free the last object so we have to write a proper filler.
            Heap::CreateFillerObjectAt(
                (*this).heap_,
                object.address(),
                object_size,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
        }
    }

    /// Needs to be called from the main thread to finalize this
    /// EvacuationAllocator.
    pub unsafe fn Finalize(this: *mut Self) {
        if !(*this).new_space_.is_null() {
            MainAllocator::FreeLinearAllocationArea(Self::new_space_allocator(this));
        }
        MainAllocator::FreeLinearAllocationArea(Self::old_space_allocator(this));
        PagedSpaceBase::MergeCompactionSpace(
            Heap::old_space((*this).heap_) as *mut PagedSpaceBase,
            CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, OLD_SPACE),
        );
        MainAllocator::FreeLinearAllocationArea(Self::code_space_allocator(this));
        PagedSpaceBase::MergeCompactionSpace(
            Heap::code_space((*this).heap_) as *mut PagedSpaceBase,
            CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, CODE_SPACE),
        );
        if __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_to_bool_const_a816d(
            &raw const (*this).shared_space_allocator_,
        ) {
            MainAllocator::FreeLinearAllocationArea(__Cr_optional_695cf::<
                MainAllocator,
                __optional_move_base_MainAllocator_0,
            >::__Cr_op_arrow_f3827(
                &raw mut (*this).shared_space_allocator_
            ));
            PagedSpaceBase::MergeCompactionSpace(
                Heap::shared_allocation_space((*this).heap_) as *mut PagedSpaceBase,
                CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, SHARED_SPACE),
            );
        }
        MainAllocator::FreeLinearAllocationArea(Self::trusted_space_allocator(this));
        PagedSpaceBase::MergeCompactionSpace(
            Heap::trusted_space((*this).heap_) as *mut PagedSpaceBase,
            CompactionSpaceCollection::Get(&raw mut (*this).compaction_spaces_, TRUSTED_SPACE),
        );
    }
}

/// Allocator encapsulating thread-local allocation durning collection. Assumes
/// that all other allocations also go through EvacuationAllocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationAllocator {
    pub heap_: *mut Heap,
    pub new_space_: *mut NewSpace,
    pub compaction_spaces_: CompactionSpaceCollection,
    pub new_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub old_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub code_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub shared_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
    pub trusted_space_allocator_: __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0>,
}

impl EvacuationAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).trusted_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).shared_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).code_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).old_space_allocator_,
        );
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_dtor_61341(
            &raw mut (*this).new_space_allocator_,
        );
        CompactionSpaceCollection::dtor(&raw mut (*this).compaction_spaces_);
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

    #[inline]
    pub unsafe fn trusted_space_allocator(this: *mut Self) -> *mut MainAllocator {
        __Cr_optional_695cf::<MainAllocator, __optional_move_base_MainAllocator_0>::__Cr_value_cbd4b(
            &raw mut (*this).trusted_space_allocator_,
        )
    }
}
