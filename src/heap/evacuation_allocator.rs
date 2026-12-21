// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/evacuation-allocator-inl.h, src/heap/evacuation-allocator.cc, src/heap/evacuation-allocator.h

use crate::lib::optional::{OptionalMainAllocator, optional_2};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationSpace, CompactionSpaceKind};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::heap::Heap;
use crate::src::heap::main_allocator::{IN_GC_STATIC, MainAllocator};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::{CompactionSpace, CompactionSpaceCollection};
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

/// Allocator encapsulating thread-local allocation durning collection. Assumes
/// that all other allocations also go through EvacuationAllocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationAllocator {
    pub heap: Ptr<Heap>,
    pub new_space: Ptr<NewSpace>,
    pub compaction_spaces: CompactionSpaceCollection,
    pub new_space_allocator: OptionalMainAllocator,
    pub old_space_allocator: OptionalMainAllocator,
    pub code_space_allocator: OptionalMainAllocator,
    pub shared_space_allocator: OptionalMainAllocator,
    pub trusted_space_allocator: OptionalMainAllocator,
}

impl EvacuationAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.trusted_space_allocator.destroy();
        self.shared_space_allocator.destroy();
        self.code_space_allocator.destroy();
        self.old_space_allocator.destroy();
        self.new_space_allocator.destroy();
        self.compaction_spaces.destroy();
    }

    #[inline]
    pub unsafe fn new_space_allocator(&self) -> Ptr<MainAllocator> { self.new_space_allocator.value_mut_2() }

    pub unsafe fn new_space_allocator_raw(p0: *mut Self) -> *mut MainAllocator { (*p0).new_space_allocator().raw() }

    #[inline]
    pub unsafe fn old_space_allocator(&self) -> Ptr<MainAllocator> { self.old_space_allocator.value_mut_2() }

    pub unsafe fn old_space_allocator_raw(p0: *mut Self) -> *mut MainAllocator { (*p0).old_space_allocator().raw() }

    #[inline]
    pub unsafe fn code_space_allocator(&self) -> Ptr<MainAllocator> { self.code_space_allocator.value_mut_2() }

    #[inline]
    pub unsafe fn shared_space_allocator(&self) -> Ptr<MainAllocator> { self.shared_space_allocator.value_mut_2() }

    #[inline]
    pub unsafe fn trusted_space_allocator(&self) -> Ptr<MainAllocator> { self.trusted_space_allocator.value_mut_2() }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn allocate(
        &self,
        space: AllocationSpace,
        mut object_size: SafeHeapObjectSize,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        // TODO(425150995): We should have uint versions for allocation to avoid
        // introducing OOBs via sign-extended ints along the way.
        // DCHECK_IMPLIES(!shared_space_allocator, space != SHARED_SPACE);
        object_size = object_size;
        match space {
            AllocationSpace::NEW_SPACE => self.new_space_allocator().allocate_raw(
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::OLD_SPACE => self.old_space_allocator().allocate_raw(
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::CODE_SPACE => self.code_space_allocator().allocate_raw(
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::SHARED_SPACE => self.shared_space_allocator().allocate_raw(
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            AllocationSpace::TRUSTED_SPACE => self.trusted_space_allocator().allocate_raw(
                object_size,
                alignment,
                AllocationOrigin::GC,
                AllocationHint::new(),
            ),
            _ => unreachable!(),
        }
    }

    pub unsafe fn construct(&self, mut heap: Ptr<Heap>, compaction_space_kind: CompactionSpaceKind) {
        self.m().heap = heap;
        self.m().new_space = heap.new_space();
        self.compaction_spaces.construct(heap, compaction_space_kind);
        self.new_space_allocator.construct();
        self.old_space_allocator.construct();
        self.code_space_allocator.construct();
        self.shared_space_allocator.construct();
        self.trusted_space_allocator.construct();
        if !self.new_space.is_null() {
            rt::dcheck!(!self.heap.allocator().new_space_allocator().is_lab_valid());
            self.new_space_allocator.emplace::<_, _, _, Ptr<NewSpace>>(heap.p(), self.new_space.p(), IN_GC_STATIC.p());
        }
        self.old_space_allocator.emplace::<_, _, _, CompactionSpace>(
            heap.p(),
            Ptr::to(&mut self.compaction_spaces.get(AllocationSpace::OLD_SPACE)),
            IN_GC_STATIC.p(),
        );
        self.code_space_allocator.emplace::<_, _, _, CompactionSpace>(
            heap.p(),
            Ptr::to(&mut self.compaction_spaces.get(AllocationSpace::CODE_SPACE)),
            IN_GC_STATIC.p(),
        );
        if Isolate::from_heap(self.heap).has_shared_space() {
            self.shared_space_allocator.emplace::<_, _, _, CompactionSpace>(
                heap.p(),
                Ptr::to(&mut self.compaction_spaces.get(AllocationSpace::SHARED_SPACE)),
                IN_GC_STATIC.p(),
            );
        }
        self.trusted_space_allocator.emplace::<_, _, _, CompactionSpace>(
            heap.p(),
            Ptr::to(&mut self.compaction_spaces.get(AllocationSpace::TRUSTED_SPACE)),
            IN_GC_STATIC.p(),
        );
    }

    pub unsafe fn free_last(&self, space: AllocationSpace, object: TaggedHeapObject, object_size: SafeHeapObjectSize) {
        // DCHECK_IMPLIES(!shared_space_allocator, space != SHARED_SPACE);
        // TODO(425150995): We should have uint versions for allocation to avoid
        // introducing OOBs via sign-extended ints along the way.
        let unsafe_object_size = *object_size.value_mut() as i32;
        match space {
            AllocationSpace::NEW_SPACE => {
                self.free_last_in_main_allocator(self.new_space_allocator(), object, unsafe_object_size);
            }
            AllocationSpace::OLD_SPACE => {
                self.free_last_in_main_allocator(self.old_space_allocator(), object, unsafe_object_size);
            }
            AllocationSpace::SHARED_SPACE => {
                self.free_last_in_main_allocator(self.shared_space_allocator(), object, unsafe_object_size);
            }
            _ => {
                // Only new and old space supported.
                unreachable!();
            }
        }
    }

    pub unsafe fn free_last_in_main_allocator(
        &self,
        allocator: Ptr<MainAllocator>,
        object: TaggedHeapObject,
        object_size: i32,
    ) {
        if !allocator.try_free_last(object.address(), object_size) {
            // We couldn't free the last object so we have to write a proper filler.
            self.heap.create_filler_object_at(
                object.address(),
                object_size,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
        }
    }

    /// Needs to be called from the main thread to finalize this
    /// EvacuationAllocator.
    pub unsafe fn finalize(&self) {
        if !self.new_space.is_null() {
            self.new_space_allocator().free_linear_allocation_area();
        }
        self.old_space_allocator().free_linear_allocation_area();
        self.heap.old_space().merge_compaction_space(self.compaction_spaces.get(AllocationSpace::OLD_SPACE));
        self.code_space_allocator().free_linear_allocation_area();
        self.heap.code_space().merge_compaction_space(self.compaction_spaces.get(AllocationSpace::CODE_SPACE));
        if self.shared_space_allocator.to_bool_2() {
            self.shared_space_allocator.arrow_mut().free_linear_allocation_area();
            self.heap
                .shared_allocation_space()
                .merge_compaction_space(self.compaction_spaces.get(AllocationSpace::SHARED_SPACE));
        }
        self.trusted_space_allocator().free_linear_allocation_area();
        self.heap.trusted_space().merge_compaction_space(self.compaction_spaces.get(AllocationSpace::TRUSTED_SPACE));
    }
}
