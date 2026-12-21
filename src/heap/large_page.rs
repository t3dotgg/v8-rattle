// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/large-page-inl.h, src/heap/large-page.cc, src/heap/large-page.h

use crate::include::v8_internal::MB;
use crate::src::base::flags::{Flags, bitor};
use crate::src::base::logging::fatal;
use crate::src::common::globals::{Executability, PageSize};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, EmptyBucketMode};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::objects::casting::{AllowFromWithPage, sbx_cast_ptr};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePage {
    pub base: MutablePage,
}

rt::derives!(LargePage, base: MutablePage);

impl LargePage {
    #[inline]
    pub unsafe fn destroy(&self) { MutablePage::destroy(self); }

    /// A limit to guarantee that we do not overflow typed slot offset in the old
    /// to old remembered set. Note that this limit is higher than what assembler
    /// already imposes on x64 and ia32 architectures.
    pub const MAX_CODE_PAGE_SIZE: i32 = 512 * MB;

    #[inline]
    pub unsafe fn get_object(&self) -> TaggedHeapObject { HeapObject::from_address(self.area_start()) }

    #[inline]
    pub unsafe fn next_page_mut(&self) -> Ptr<Self> {
        sbx_cast_ptr::<Self, _, CastTraitsLargePage>(self.list_node.next_mut())
    }

    #[inline]
    pub unsafe fn next_page(&self) -> Ptr<Self> { self.list_node.next().cast() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsLargePage {
    pub _empty: u8,
}

impl CastTraitsLargePage {
    #[inline]
    pub unsafe fn allow_from(page: Ptr<BasePage>) -> bool { page.is_large() }
}

rt::forward!(CastTraitsLargePage as AllowFromWithPage: allow_from(page: Ptr<BasePage>) -> bool = Self::allow_from);

impl LargePage {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn from_heap_object(i: Ptr<Isolate>, o: TaggedHeapObject) -> Ptr<Self> {
        sbx_cast_ptr::<Self, _, CastTraitsLargePage>(BasePage::from_heap_object_isolate(i, o))
    }

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        space: Ptr<BaseSpace>,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: Ptr<VirtualMemory>,
        executable: Executability,
        trusted_flags: Ptr<Flags<MemoryChunkFlag, usize>>,
    ) {
        {
            rt::object!(t = VirtualMemory::construct_move(reservation));
            MutablePage::construct(self, heap, space, chunk_size, area_start, area_end, t, PageSize::Large, executable);
        }
        const { assert!(Self::MAX_CODE_PAGE_SIZE <= TypedSlots::MAX_OFFSET) };
        if !matches!(executable, Executability::NOT_EXECUTABLE) && chunk_size > Self::MAX_CODE_PAGE_SIZE as usize {
            fatal!(c"Code page is too large.");
        }
        self.list_node().initialize();
        self.set_is_large();
        rt::dcheck!(BasePage::is_large(self));
        self.m().trusted_main_thread_flags = bitor(self.compute_initial_flags(executable), MemoryChunkFlag::LARGE_PAGE);
        *trusted_flags.m() = self.trusted_main_thread_flags;
    }

    pub unsafe fn clear_out_of_live_range_slots(&self, free_start: usize) {
        // DCHECK_NULL(slot_set<OLD_TO_NEW>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_NEW>());
        // DCHECK_NULL(slot_set<OLD_TO_NEW_BACKGROUND>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_NEW_BACKGROUND>());
        // DCHECK_NULL(slot_set<OLD_TO_OLD>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_OLD>());
        rt::dcheck!(!BasePage::is_trusted(self));
        // DCHECK_NULL(slot_set<TRUSTED_TO_TRUSTED>());
        // DCHECK_NULL(typed_slot_set<TRUSTED_TO_TRUSTED>());
        // DCHECK_NULL(slot_set<TRUSTED_TO_SHARED_TRUSTED>());
        // DCHECK_NULL(typed_slot_set<TRUSTED_TO_SHARED_TRUSTED>());
        // area_end() might not be aligned to a full bucket size with large objects.
        // Align it to bucket size such that the following remove_range invocation just
        // drops the whole bucket and the bucket is reset to nullptr.
        let aligned_area_end =
            self.chunk_address().wrapping_add(BasicSlotSet::<4>::offset_for_bucket(self.buckets_in_slot_set()));
        rt::dcheck!(BasePage::area_end(self) <= aligned_area_end);
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
            self.p().cast(),
            free_start,
            aligned_area_end,
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range_typed(
            self.p().cast(),
            free_start,
            self.area_end(),
        );
    }
}
