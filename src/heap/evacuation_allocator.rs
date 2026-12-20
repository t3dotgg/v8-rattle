// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/evacuation-allocator-inl.h, src/heap/evacuation-allocator.cc, src/heap/evacuation-allocator.h

use crate::lib::optional::{OptionalMoveBaseMainAllocator, optional, optional_2};
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, CompactionSpaceKind,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::heap::Heap;
use crate::src::heap::main_allocator::{IN_GC_STATIC, InGCTag, MainAllocator};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::{CompactionSpace, CompactionSpaceCollection, PagedSpaceBase};
use crate::src::objects::tagged::TaggedHeapObject;

/// Allocator encapsulating thread-local allocation durning collection. Assumes
/// that all other allocations also go through EvacuationAllocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationAllocator {
    pub heap: *mut Heap,
    pub new_space: *mut NewSpace,
    pub compaction_spaces: CompactionSpaceCollection,
    pub new_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub old_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub code_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub shared_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub trusted_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
}

impl EvacuationAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).trusted_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).shared_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).code_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).old_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).new_space_allocator);
        CompactionSpaceCollection::destroy(&raw mut (*this).compaction_spaces);
    }

    #[inline]
    pub unsafe fn new_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).new_space_allocator)
    }

    #[inline]
    pub unsafe fn old_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).old_space_allocator)
    }

    #[inline]
    pub unsafe fn code_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).code_space_allocator)
    }

    #[inline]
    pub unsafe fn shared_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).shared_space_allocator)
    }

    #[inline]
    pub unsafe fn trusted_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(
            &raw mut (*this).trusted_space_allocator,
        )
    }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        space: AllocationSpace,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        // TODO(425150995): We should have uint versions for allocation to avoid
        // introducing OOBs via sign-extended ints along the way.
        object_size = object_size;
        match space {
            AllocationSpace::NEW_SPACE => MainAllocator::allocate_raw(
                Self::new_space_allocator(this),
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::OLD_SPACE => MainAllocator::allocate_raw(
                Self::old_space_allocator(this),
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::CODE_SPACE => MainAllocator::allocate_raw(
                Self::code_space_allocator(this),
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::SHARED_SPACE => MainAllocator::allocate_raw(
                Self::shared_space_allocator(this),
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::TRUSTED_SPACE => MainAllocator::allocate_raw(
                Self::trusted_space_allocator(this),
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            _ => unreachable!(),
        }
    }

    pub unsafe fn construct(this: *mut Self, mut heap: *mut Heap, compaction_space_kind: CompactionSpaceKind) {
        (*this).heap = heap;
        (*this).new_space = Heap::new_space(heap);
        CompactionSpaceCollection::construct(&raw mut (*this).compaction_spaces, heap, compaction_space_kind);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).new_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).old_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).code_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).shared_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).trusted_space_allocator);
        if !(*this).new_space.is_null() {
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_heap_ptr_ref(
                &raw mut (*this).new_space_allocator,
                &raw mut heap,
                &raw const (*this).new_space,
                IN_GC_STATIC.p(),
            );
        }
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<Heap, CompactionSpace, InGCTag>(
            &raw mut (*this).old_space_allocator,
            &raw mut heap,
            &mut CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::OLD_SPACE),
            IN_GC_STATIC.p(),
        );
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<Heap, CompactionSpace, InGCTag>(
            &raw mut (*this).code_space_allocator,
            &raw mut heap,
            &mut CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::CODE_SPACE),
            IN_GC_STATIC.p(),
        );
        if Isolate::has_shared_space(Isolate::from_heap((*this).heap)) {
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<
                Heap,
                CompactionSpace,
                InGCTag,
            >(
                &raw mut (*this).shared_space_allocator,
                &raw mut heap,
                &mut CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::SHARED_SPACE),
                IN_GC_STATIC.p(),
            );
        }
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<Heap, CompactionSpace, InGCTag>(
            &raw mut (*this).trusted_space_allocator,
            &raw mut heap,
            &mut CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::TRUSTED_SPACE),
            IN_GC_STATIC.p(),
        );
    }

    pub unsafe fn free_last(
        this: *mut Self,
        space: AllocationSpace,
        object: TaggedHeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) {
        // TODO(425150995): We should have uint versions for allocation to avoid
        // introducing OOBs via sign-extended ints along the way.
        let unsafe_object_size = *StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size) as i32;
        match space {
            AllocationSpace::NEW_SPACE => {
                Self::free_last_in_main_allocator(this, Self::new_space_allocator(this), object, unsafe_object_size);
            }
            AllocationSpace::OLD_SPACE => {
                Self::free_last_in_main_allocator(this, Self::old_space_allocator(this), object, unsafe_object_size);
            }
            AllocationSpace::SHARED_SPACE => {
                Self::free_last_in_main_allocator(this, Self::shared_space_allocator(this), object, unsafe_object_size);
            }
            _ => {
                // Only new and old space supported.
                unreachable!();
            }
        }
    }

    pub unsafe fn free_last_in_main_allocator(
        this: *mut Self,
        allocator: *mut MainAllocator,
        object: TaggedHeapObject,
        object_size: i32,
    ) {
        if !MainAllocator::try_free_last(allocator, object.address(), object_size) {
            // We couldn't free the last object so we have to write a proper filler.
            Heap::create_filler_object_at(
                (*this).heap,
                object.address(),
                object_size,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                optional::<AllocationType>::new_allocation_type(),
            );
        }
    }

    /// Needs to be called from the main thread to finalize this
    /// EvacuationAllocator.
    pub unsafe fn finalize(this: *mut Self) {
        if !(*this).new_space.is_null() {
            MainAllocator::free_linear_allocation_area(Self::new_space_allocator(this));
        }
        MainAllocator::free_linear_allocation_area(Self::old_space_allocator(this));
        PagedSpaceBase::merge_compaction_space(
            Heap::old_space((*this).heap) as *mut PagedSpaceBase,
            CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::OLD_SPACE),
        );
        MainAllocator::free_linear_allocation_area(Self::code_space_allocator(this));
        PagedSpaceBase::merge_compaction_space(
            Heap::code_space((*this).heap) as *mut PagedSpaceBase,
            CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::CODE_SPACE),
        );
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_space_allocator,
        ) {
            MainAllocator::free_linear_allocation_area(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).shared_space_allocator,
                ),
            );
            PagedSpaceBase::merge_compaction_space(
                Heap::shared_allocation_space((*this).heap) as *mut PagedSpaceBase,
                CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::SHARED_SPACE),
            );
        }
        MainAllocator::free_linear_allocation_area(Self::trusted_space_allocator(this));
        PagedSpaceBase::merge_compaction_space(
            Heap::trusted_space((*this).heap) as *mut PagedSpaceBase,
            CompactionSpaceCollection::get(&raw mut (*this).compaction_spaces, AllocationSpace::TRUSTED_SPACE),
        );
    }
}
