// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/large-page-inl.h, src/heap/large-page.cc, src/heap/large-page.h

use crate::include::v8_internal::MB;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{Executability, page_size};
use crate::src::copies::base::flags::op_or;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, FREE_EMPTY_BUCKETS};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::list::ListNode;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunk_Flag};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::objects::casting::{SbxCast_LargePage_BasePage, SbxCast_LargePage_MutablePage};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::allocation::VirtualMemory;

impl LargePage {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn FromHeapObject(i: *mut Isolate, o: Tagged_HeapObject) -> *mut Self {
        SbxCast_LargePage_BasePage(BasePage::FromHeapObject_Isolate_ptr(i, o), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        executable: Executability,
        trusted_flags: *mut Flags<MemoryChunk_Flag>,
    ) {
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), reservation);
            MutablePage::ctor(
                this as *mut MutablePage,
                heap,
                space,
                chunk_size,
                area_start,
                area_end,
                t_1.live(),
                page_size::kLarge,
                executable,
            );
        }
        const { assert!(Self::kMaxCodePageSize <= TypedSlots::kMaxOffset) };
        if executable != 0 && chunk_size > Self::kMaxCodePageSize as usize {
            rt::fatal!(V8_Fatal, c"Code page is too large.");
        }
        ListNode::<MutablePage>::Initialize(MutablePage::list_node(this as *mut MutablePage));
        BasePage::set_is_large(this as *mut BasePage);
        (*this).base.trusted_main_thread_flags_ =
            op_or(MutablePage::ComputeInitialFlags(this as *const MutablePage, executable), MemoryChunk::LARGE_PAGE);
        *trusted_flags = (*this).base.trusted_main_thread_flags_;
    }

    pub unsafe fn ClearOutOfLiveRangeSlots(this: *mut Self, free_start: usize) {
        // area_end() might not be aligned to a full bucket size with large objects.
        // Align it to bucket size such that the following RemoveRange invocation just
        // drops the whole bucket and the bucket is reset to nullptr.
        let aligned_area_end = BasePage::ChunkAddress(this as *const BasePage).wrapping_add(
            BasicSlotSet::<4>::OffsetForBucket(MutablePage::BucketsInSlotSet(this as *const MutablePage)),
        );
        RememberedSet::<3>::RemoveRange::<3>(
            this as *mut MutablePage,
            free_start,
            aligned_area_end,
            FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<3>::RemoveRangeTyped::<3>(
            this as *mut MutablePage,
            free_start,
            BasePage::area_end(this as *const BasePage),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePage {
    pub base: MutablePage,
}

impl LargePage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutablePage::dtor(this as *mut MutablePage); }

    /// A limit to guarantee that we do not overflow typed slot offset in the old
    /// to old remembered set. Note that this limit is higher than what assembler
    /// already imposes on x64 and ia32 architectures.
    pub const kMaxCodePageSize: i32 = 512 * MB;

    #[inline]
    pub unsafe fn GetObject(this: *const Self) -> Tagged_HeapObject {
        HeapObject::FromAddress(BasePage::area_start(this as *const BasePage))
    }

    #[inline]
    pub unsafe fn next_page(this: *mut Self) -> *mut Self {
        SbxCast_LargePage_MutablePage(
            ListNode::<MutablePage>::next(&raw mut (*this).base.list_node_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn next_page_const(this: *const Self) -> *const Self {
        (*this).base.list_node_.next_const() as *const Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_LargePage {
    pub _empty: u8,
}

impl CastTraits_LargePage {
    #[inline]
    pub unsafe fn AllowFrom(page: *const BasePage) -> bool { BasePage::is_large(page) }
}
