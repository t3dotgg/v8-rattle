// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compactor.cc, src/heap/cppgc-internal/compactor.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{Heap_MarkingType, heap_marking_type};
use crate::lib::__memory::unique_ptr::unique_ptr_CompactionWorklists;
use crate::lib::__numeric::accumulate::accumulate_e2c8;
use crate::lib::__tree::{__tree_iterator_5588, __tree_node_a66a};
use crate::lib::__vector::vector::{__Cr_vector_NormalPage_ptr_9e04b, vector_BasePage_ptr, vector_NormalPageSpace_ptr};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_void_ptr_ptr_u8_ptr};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_const_void_ptr_void_ptr_ptr};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::copies::base::logging::{CmpEQImpl_5a6c, CmpEQImpl_void_ptr_ptr_void_ptr_ptr};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_CompactionWorklists_0;
use crate::src::heap::base::worklist::{Worklist, Worklist_Local};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::globals::kKB;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, StickyBits, sticky_bits};
use crate::src::heap::cppgc_internal::heap_config::{
    SweepingConfig_CompactableSpaceHandling, sweeping_config_compactable_space_handling,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::memory::SetMemoryInaccessible;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_InternalScope};

/// Freelist size threshold that must be exceeded before compaction
/// should be considered.
pub const kFreeListSizeThreshold: usize = 512 * kKB;

/// The real worker behind heap compaction, recording references to movable
/// objects ("slots".) When the objects end up being compacted and moved,
/// relocate() will adjust the slots to point to the new location of the
/// object along with handling references for interior pointers.
///
/// The MovableReferences object is created and maintained for the lifetime
/// of one heap compaction-enhanced GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovableReferences {
    pub heap_: *mut HeapBase,
    /// Map from movable reference (value) to its slot. Upon moving an object its
    /// slot pointing to it requires updating. Movable reference should currently
    /// have only a single movable reference to them registered.
    pub movable_references_: unordered_map_const_void_ptr_void_ptr_ptr,
    /// Map of interior slots to their final location. Needs to be an ordered map
    /// as it is used to walk through slots starting at a given memory address.
    /// Requires log(n) lookup to make the early bailout reasonably fast.
    ///
    /// - The initial value for a given key is nullptr.
    /// - Upon moving an object this value is adjusted accordingly.
    pub interior_movable_references_: map_void_ptr_ptr_u8_ptr,
    pub heap_has_move_listeners_: bool,
}

impl rt::Destroy for MovableReferences {
    #[inline(always)]
    unsafe fn destroy(this: *mut MovableReferences) { MovableReferences::dtor(this) }
}

impl MovableReferences {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_void_ptr_ptr_u8_ptr::__Cr_dtor_d75ed(&raw mut (*this).interior_movable_references_);
        unordered_map_const_void_ptr_void_ptr_ptr::__Cr_dtor_0fbf7(&raw mut (*this).movable_references_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap_ = heap;
        (*this).movable_references_ = unordered_map_const_void_ptr_void_ptr_ptr::new();
        map_void_ptr_ptr_u8_ptr::ctor(&raw mut (*this).interior_movable_references_);
        (*this).heap_has_move_listeners_ = HeapBase::HasMoveListeners(heap);
    }

    /// Adds a slot for compaction. Filters slots in dead objects.
    pub unsafe fn AddOrFilter(this: *mut Self, mut slot: *mut *const rt::c_void) {
        let slot_page =
            BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea((*this).heap_, slot as *mut rt::c_void)
                as *const BasePage;
        rt::check!(!slot_page.is_null(), V8_Fatal, c"(slot_page) != nullptr");
        let mut value = *slot;
        if value.is_null() {
            return;
        }
        // All slots and values are part of Oilpan's heap.
        // - Slots may be contained within dead objects if e.g. the write barrier
        //   registered the slot while backing itself has not been marked live in
        //   time. Slots in dead objects are filtered below.
        // - Values may only be contained in or point to live objects.

        let slot_header =
            BasePage::ObjectHeaderFromInnerAddress::<0>(slot_page, slot as *mut rt::c_void) as *const HeapObjectHeader;
        // Filter the slot since the object that contains the slot is dead.
        if !HeapObjectHeader::IsMarked_0(slot_header) {
            return;
        }
        let value_page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_16d2f((*this).heap_, value);
        rt::check!(!value_page.is_null(), V8_Fatal, c"(value_page) != nullptr");
        // The following cases are not compacted and do not require recording:
        // - Compactable object on large pages.
        // - Compactable object on non-compactable spaces.
        if BasePage::is_large(value_page) || !BaseSpace::is_compactable(BasePage::space(value_page)) {
            return;
        }
        // Slots must reside in and values must point to live objects at this
        // point. |value| usually points to a separate object but can also point
        // to the an interior pointer in the same object storage which is why the
        // dynamic header lookup is required.
        let value_header = BasePage::ObjectHeaderFromInnerAddress_342::<0>(value_page, value);
        rt::check!(HeapObjectHeader::IsMarked_0(value_header), V8_Fatal, c"value_header.IsMarked()");
        // Slots may have been recorded already but must point to the same value.
        let reference_it = unordered_map_const_void_ptr_void_ptr_ptr::__Cr_find_T_d7085(
            &raw mut (*this).movable_references_,
            &raw const value,
        );
        if !__Cr_op_eq_T_T_95895::<*const rt::c_void, *mut *const rt::c_void>(
            reference_it,
            unordered_map_const_void_ptr_void_ptr_ptr::end(&raw mut (*this).movable_references_),
        ) {
            let _cmp = CmpEQImpl_void_ptr_ptr_void_ptr_ptr(slot, (*reference_it.op_arrow()).second);
            rt::check!(_cmp, V8_Fatal, c"slot == reference_it->second");
            return;
        }
        // Add regular movable reference.
        unordered_map_const_void_ptr_void_ptr_ptr::emplace_void_ptr_ref_void_ptr_ptr_ref(
            &raw mut (*this).movable_references_,
            &raw mut value,
            &raw mut slot,
        );
        // Check whether the slot itself resides on a page that is compacted.
        if !BaseSpace::is_compactable(BasePage::space(slot_page)) {
            return;
        }
        let _cmp = CmpEQImpl_5a6c(
            map_void_ptr_ptr_u8_ptr::end::<__tree_node_a66a>(&raw mut (*this).interior_movable_references_),
            map_void_ptr_ptr_u8_ptr::__Cr_find_T_395df(&raw mut (*this).interior_movable_references_, &raw const slot),
        );
        rt::check!(_cmp, V8_Fatal, c"interior_movable_references_.end() == interior_movable_references_.find(slot)");
        map_void_ptr_ptr_u8_ptr::emplace_void_ptr_ptr_ref_mutrtcvoid(
            &raw mut (*this).interior_movable_references_,
            &raw mut slot,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
    }

    /// Relocates a backing store |from| -> |to|.
    pub unsafe fn Relocate(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        if (*this).heap_has_move_listeners_ {
            HeapBase::CallMoveListeners(
                (*this).heap_,
                from.offset((size_of::<HeapObjectHeader>() as isize).wrapping_neg()),
                to.offset((size_of::<HeapObjectHeader>() as isize).wrapping_neg()),
                size_including_header,
            );
        }
        // Interior slots always need to be processed for moved objects.
        // Consider an object A with slot A.x pointing to value B where A is
        // allocated on a movable page itself. When B is finally moved, it needs to
        // find the corresponding slot A.x. Object A may be moved already and the
        // memory may have been freed, which would result in a crash.
        if !map_void_ptr_ptr_u8_ptr::empty(&raw const (*this).interior_movable_references_) {
            let header =
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(to as *mut rt::c_void) as *const HeapObjectHeader;
            let size = HeapObjectHeader::ObjectSize_0(header);
            Self::RelocateInteriorReferences(this, from, to, size);
        }
        let it = unordered_map_const_void_ptr_void_ptr_ptr::__Cr_find_T_d7085(
            &raw mut (*this).movable_references_,
            &(from as *const rt::c_void),
        );
        // This means that there is no corresponding slot for a live object.
        // This may happen because a mutator may change the slot to point to a
        // different object because e.g. incremental marking marked an object
        // as live that was later on replaced.
        if __Cr_op_eq_T_T_95895::<*const rt::c_void, *mut *const rt::c_void>(
            it,
            unordered_map_const_void_ptr_void_ptr_ptr::end(&raw mut (*this).movable_references_),
        ) {
            return;
        }
        // If the object is referenced by a slot that is contained on a compacted
        // area itself, check whether it can be updated already.
        let mut slot = (*it.op_arrow()).second;
        let interior_it =
            map_void_ptr_ptr_u8_ptr::__Cr_find_T_395df(&raw mut (*this).interior_movable_references_, &raw const slot);
        if __Cr_op_ne_T_T_c0603::<*mut *const rt::c_void, *mut u8, __tree_node_a66a>(
            interior_it,
            map_void_ptr_ptr_u8_ptr::end::<__tree_node_a66a>(&raw mut (*this).interior_movable_references_),
        ) {
            let slot_location =
                (*__map_iterator::<__tree_iterator_5588>::__Cr_op_arrow_const_f7497(&raw const interior_it)).second
                    as *mut *const rt::c_void;
            if slot_location.is_null() {
                (*__map_iterator::<__tree_iterator_5588>::__Cr_op_arrow_const_f7497(&raw const interior_it)).second =
                    to;
            } else {
                slot = slot_location;
            }
        }
        // Compaction is atomic so slot should not be updated during compaction.
        // Update the slots new value.
        *slot = to as *const rt::c_void;
    }

    /// Relocates interior slots in a backing store that is moved |from| -> |to|.
    pub unsafe fn RelocateInteriorReferences(this: *mut Self, from: *mut u8, to: *mut u8, size: usize) {
        // |from| is a valid address for a slot.
        let mut interior_it = map_void_ptr_ptr_u8_ptr::lower_bound_void_ptr_ptr_ref(
            &raw mut (*this).interior_movable_references_,
            &(from as *mut *const rt::c_void),
        );
        if __Cr_op_eq_T_T_414b9::<*mut *const rt::c_void, *mut u8, __tree_node_a66a>(
            interior_it,
            map_void_ptr_ptr_u8_ptr::end::<__tree_node_a66a>(&raw mut (*this).interior_movable_references_),
        ) {
            return;
        }
        let mut offset = rt::ptr_diff(
            (*__map_iterator::<__tree_iterator_5588>::__Cr_op_arrow_const_f7497(&raw const interior_it)).first
                as *const u8,
            from,
        ) as usize;
        while offset < size {
            if (*__map_iterator::<__tree_iterator_5588>::__Cr_op_arrow_const_f7497(&raw const interior_it))
                .second
                .is_null()
            {
                // Update the interior reference value, so that when the object the slot
                // is pointing to is moved, it can reuse this value.
                let reference = to.add(offset);
                (*__map_iterator::<__tree_iterator_5588>::__Cr_op_arrow_const_f7497(&raw const interior_it)).second =
                    reference;
                // If the |slot|'s content is pointing into the region [from, from +
                // size) we are dealing with an interior pointer that does not point to
                // a valid HeapObjectHeader. Such references need to be fixed up
                // immediately.
                let reference_contents = reference as *mut *mut u8;
                if *reference_contents > from && *reference_contents < from.add(size) {
                    *reference_contents = to.offset(rt::ptr_diff(*reference_contents, from));
                }
            }
            __map_iterator::<__tree_iterator_5588>::op_post_inc(&raw mut interior_it, 0);
            if __Cr_op_eq_T_T_414b9::<*mut *const rt::c_void, *mut u8, __tree_node_a66a>(
                interior_it,
                map_void_ptr_ptr_u8_ptr::end::<__tree_node_a66a>(&raw mut (*this).interior_movable_references_),
            ) {
                return;
            }
            offset = rt::ptr_diff(
                (*__map_iterator::<__tree_iterator_5588>::__Cr_op_arrow_const_f7497(&raw const interior_it)).first
                    as *const u8,
                from,
            ) as usize;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionState {
    pub space_: *mut NormalPageSpace,
    pub movable_references_: *mut MovableReferences,
    /// Page into which compacted object will be written to.
    pub current_page_: *mut NormalPage,
    /// Offset into |current_page_| to the next free address.
    pub used_bytes_in_current_page_: usize,
    /// Additional pages in the current space that can be used as compaction
    /// targets. Pages that remain available at the compaction can be released.
    pub available_pages_: __Cr_vector_NormalPage_ptr_9e04b,
}

impl rt::Destroy for CompactionState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompactionState) { CompactionState::dtor(this) }
}

impl CompactionState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_NormalPage_ptr_9e04b::__Cr_dtor_6810b(&raw mut (*this).available_pages_);
    }

    #[inline]
    pub unsafe fn new(space: *mut NormalPageSpace, movable_references: *mut MovableReferences) -> Self {
        Self {
            space_: space,
            movable_references_: movable_references,
            current_page_: std::ptr::null_mut::<NormalPage>(),
            used_bytes_in_current_page_: 0,
            available_pages_: __Cr_vector_NormalPage_ptr_9e04b::new(),
        }
    }

    #[inline]
    pub unsafe fn AddPage(this: *mut Self, page: *mut NormalPage) {
        // If not the first page, add |page| onto the available pages chain.
        if (*this).current_page_.is_null() {
            (*this).current_page_ = page;
        } else {
            __Cr_vector_NormalPage_ptr_9e04b::__Cr_push_back_T_7444b(&raw mut (*this).available_pages_, page);
        }
    }

    #[inline]
    pub unsafe fn RelocateObject(this: *mut Self, page: *const NormalPage, header: *mut u8, size: usize) {
        // Allocate and copy over the live object.
        let mut compact_frontier =
            NormalPage::PayloadStart((*this).current_page_).add((*this).used_bytes_in_current_page_);
        if compact_frontier.add(size) > NormalPage::PayloadEnd((*this).current_page_) {
            // Can't fit on current page. Add remaining onto the freelist and advance
            // to next available page.
            Self::ReturnCurrentPageToSpace(this);
            (*this).current_page_ = *__Cr_vector_NormalPage_ptr_9e04b::back(&raw mut (*this).available_pages_);
            __Cr_vector_NormalPage_ptr_9e04b::__Cr_pop_back_a6347(&raw mut (*this).available_pages_);
            (*this).used_bytes_in_current_page_ = 0;
            compact_frontier = NormalPage::PayloadStart((*this).current_page_);
        }
        if compact_frontier != header {
            // Use a non-overlapping copy, if possible.
            if (*this).current_page_ as *const NormalPage == page {
                rt::memmove(compact_frontier as *mut rt::c_void, header as *const rt::c_void, size);
            } else {
                rt::memcpy(compact_frontier as *mut rt::c_void, header as *const rt::c_void, size);
            }
            MovableReferences::Relocate(
                (*this).movable_references_,
                header.add(size_of::<HeapObjectHeader>()),
                compact_frontier.add(size_of::<HeapObjectHeader>()),
                size,
            );
        }
        ObjectStartBitmap::SetBit::<0>(NormalPage::object_start_bitmap((*this).current_page_), compact_frontier);
        (*this).used_bytes_in_current_page_ = (*this).used_bytes_in_current_page_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn FinishCompactingSpace(this: *mut Self) {
        // If the current page hasn't been allocated into, add it to the available
        // list, for subsequent release below.
        if (*this).used_bytes_in_current_page_ == 0 {
            __Cr_vector_NormalPage_ptr_9e04b::__Cr_push_back_T_7444b(
                &raw mut (*this).available_pages_,
                (*this).current_page_,
            );
        } else {
            Self::ReturnCurrentPageToSpace(this);
        }
        // Return remaining available pages back to the backend.
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_9e04b::begin(&raw mut (*this).available_pages_).__i_,
            __Cr_vector_NormalPage_ptr_9e04b::end(&raw mut (*this).available_pages_).__i_,
        ) {
            SetMemoryInaccessible(NormalPage::PayloadStart(page) as *mut rt::c_void, NormalPage::PayloadSize());
            NormalPage::Destroy(page);
        }
    }

    #[inline]
    pub unsafe fn FinishCompactingPage(this: *mut Self, page: *mut NormalPage) {
        ObjectStartBitmap::MarkAsFullyPopulated(NormalPage::object_start_bitmap(page));
    }

    #[inline]
    pub unsafe fn ReturnCurrentPageToSpace(this: *mut Self) {
        BaseSpace::AddPage((*this).space_ as *mut BaseSpace, (*this).current_page_ as *mut BasePage);
        if (*this).used_bytes_in_current_page_ != NormalPage::PayloadSize() {
            // Put the remainder of the page onto the free list.
            let freed_size = NormalPage::PayloadSize().wrapping_sub((*this).used_bytes_in_current_page_);
            let payload = NormalPage::PayloadStart((*this).current_page_);
            let free_start = payload.add((*this).used_bytes_in_current_page_);
            SetMemoryInaccessible(free_start as *mut rt::c_void, freed_size);
            FreeList::Add(
                NormalPageSpace::free_list((*this).space_),
                FreeList_Block { address: free_start as *mut rt::c_void, size: freed_size },
            );
            ObjectStartBitmap::SetBit::<0>(NormalPage::object_start_bitmap((*this).current_page_), free_start);
        }
    }
}

pub unsafe fn CompactPage(page: *mut NormalPage, compaction_state: *mut CompactionState, sticky_bits: StickyBits) {
    CompactionState::AddPage(compaction_state, page);
    ObjectStartBitmap::Clear(NormalPage::object_start_bitmap(page));
    let mut header_address = NormalPage::PayloadStart(page);
    while header_address < NormalPage::PayloadEnd(page) {
        let header = header_address as *mut HeapObjectHeader;
        let size = HeapObjectHeader::AllocatedSize_0(header);
        if HeapObjectHeader::IsFree_0(header) {
            // Unpoison the freelist entry so that we can compact into it as wanted.
            header_address = header_address.add(size);
            continue;
        }
        if !HeapObjectHeader::IsMarked_0(header) {
            // Compaction is currently launched only from AtomicPhaseEpilogue, so it's
            // guaranteed to be on the mutator thread - no need to postpone
            // finalization.
            HeapObjectHeader::Finalize(header);
            header_address = header_address.add(size);
            continue;
        }
        // Object is marked.

        if sticky_bits == sticky_bits::kDisabled {
            HeapObjectHeader::Unmark_0(header);
        }
        // Potentially unpoison the live object as well as it is the source of
        // the copy.
        {
            let unused_tmp_array_for_use_macro: [Use; 2] = [
                Use::new::<*mut u8>(&mut HeapObjectHeader::ObjectStart(header)),
                Use::new::<usize>(&mut HeapObjectHeader::ObjectSize_0(header)),
            ];
        }
        CompactionState::RelocateObject(compaction_state, page, header_address, size);
        header_address = header_address.add(size);
    }
    CompactionState::FinishCompactingPage(compaction_state, page);
}

pub unsafe fn CompactSpace(
    space: *mut NormalPageSpace,
    movable_references: *mut MovableReferences,
    sticky_bits: StickyBits,
) {
    FreeList::Clear(NormalPageSpace::free_list(space));
    // Compaction generally follows Jonker's algorithm for fast garbage
    // compaction. Compaction is performed in-place, sliding objects down over
    // unused holes for a smaller heap page footprint and improved locality. A
    // "compaction pointer" is consequently kept, pointing to the next available
    // address to move objects down to. It will belong to one of the already
    // compacted pages for this space, but as compaction proceeds, it will not
    // belong to the same page as the one being currently compacted.
    //
    // The compaction pointer is represented by the
    // |(current_page_, used_bytes_in_current_page_)| pair, with
    // |used_bytes_in_current_page_| being the offset into |current_page_|, making
    // up the next available location. When the compaction of an arena page causes
    // the compaction pointer to exhaust the current page it is compacting into,
    // page compaction will advance the current page of the compaction
    // pointer, as well as the allocation point.
    //
    // By construction, the page compaction can be performed without having
    // to allocate any new pages. So to arrange for the page compaction's
    // supply of freed, available pages, we chain them together after each
    // has been "compacted from". The page compaction will then reuse those
    // as needed, and once finished, the chained, available pages can be
    // released back to the OS.
    //
    // To ease the passing of the compaction state when iterating over an
    // arena's pages, package it up into a |CompactionState|.

    rt::local!(pages, vector_BasePage_ptr);
    BaseSpace::RemoveAllPages(pages, space as *mut BaseSpace);
    let _pages = rt::guard(pages);
    if vector_BasePage_ptr::empty(pages) {
        return;
    }
    let mut compaction_state = CompactionState::new(space, movable_references);
    let _compaction_state = rt::guard(&raw mut compaction_state);
    for page in rt::values(vector_BasePage_ptr::begin(pages).__i_, vector_BasePage_ptr::end(pages).__i_) {
        BasePage::ResetMarkedBytes(page, 0);
        // Large objects do not belong to this arena.
        CompactPage(NormalPage::internal_From_BasePage_ptr_53d57(page), &raw mut compaction_state, sticky_bits);
    }
    CompactionState::FinishCompactingSpace(&raw mut compaction_state);
    // Sweeping will verify object start bitmap of compacted space.
}

pub unsafe fn UpdateHeapResidency(spaces: *const vector_NormalPageSpace_ptr) -> usize {
    accumulate_e2c8(
        vector_NormalPageSpace_ptr::cbegin(spaces),
        vector_NormalPageSpace_ptr::cend(spaces),
        0,
        UpdateHeapResidency_Lambda { _empty: 0 },
    ) as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateHeapResidency_Lambda {
    pub _empty: u8,
}

impl UpdateHeapResidency_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, acc: usize, space: *const NormalPageSpace) -> usize {
        if BaseSpace::size(space as *const BaseSpace) == 0 {
            return acc;
        }
        acc.wrapping_add(FreeList::Size(NormalPageSpace::free_list_const(space)))
    }
}

impl Compactor {
    pub unsafe fn ctor(this: *mut Self, heap: *mut RawHeap) {
        (*this).heap_ = heap;
        (*this).compactable_spaces_ = vector_NormalPageSpace_ptr::new();
        (*this).compaction_worklists_ = unique_ptr_CompactionWorklists::new_157();
        (*this).is_enabled_ = false;
        (*this).is_cancelled_ = false;
        (*this).enable_for_next_gc_for_testing_ = false;
        for space in rt::each(RawHeap::begin((*this).heap_).__i_, RawHeap::end((*this).heap_).__i_) {
            if !BaseSpace::is_compactable((*space).op_arrow()) {
                continue;
            }
            vector_NormalPageSpace_ptr::__Cr_push_back_T_780bf(
                &raw mut (*this).compactable_spaces_,
                (*space).get() as *mut NormalPageSpace,
            );
        }
    }

    pub unsafe fn ShouldCompact(
        this: *const Self,
        marking_type: Heap_MarkingType,
        stack_state: EmbedderStackState,
    ) -> bool {
        if vector_NormalPageSpace_ptr::empty(&raw const (*this).compactable_spaces_)
            || (marking_type == heap_marking_type::kAtomic
                && stack_state == embedder_stack_state::kMayContainHeapPointers)
        {
            // The following check ensures that tests that want to test compaction are
            // not interrupted by garbage collections that cannot use compaction.
            return false;
        }
        if (*this).enable_for_next_gc_for_testing_ {
            return true;
        }
        let free_list_size = UpdateHeapResidency(&raw const (*this).compactable_spaces_);
        free_list_size > kFreeListSizeThreshold
    }

    pub unsafe fn InitializeIfShouldCompact(
        this: *mut Self,
        marking_type: Heap_MarkingType,
        stack_state: EmbedderStackState,
    ) {
        if !Self::ShouldCompact(this, marking_type, stack_state) {
            return;
        }
        unique_ptr_CompactionWorklists::op_assign_unique_ptr_CompactionWorklists_ref(
            &raw mut (*this).compaction_worklists_,
            &mut rt::scoped(make_unique_CompactionWorklists_0()).0,
        );
        (*this).is_enabled_ = true;
        (*this).is_cancelled_ = false;
    }

    pub unsafe fn CancelIfShouldNotCompact(
        this: *mut Self,
        marking_type: Heap_MarkingType,
        stack_state: EmbedderStackState,
    ) {
        if !(*this).is_enabled_ || Self::ShouldCompact(this, marking_type, stack_state) {
            return;
        }
        (*this).is_cancelled_ = true;
        (*this).is_enabled_ = false;
    }

    /// Returns whether spaces need to be processed by the Sweeper after
    /// compaction.
    pub unsafe fn CompactSpacesIfEnabled(this: *mut Self) -> SweepingConfig_CompactableSpaceHandling {
        if (*this).is_cancelled_ && (*this).compaction_worklists_.to_bool() {
            Worklist::<*mut *const rt::c_void, 256>::Clear(CompactionWorklists::movable_slots_worklist(
                (*this).compaction_worklists_.op_arrow(),
            ));
            unique_ptr_CompactionWorklists::reset_CompactionWorklists_ptr(
                &raw mut (*this).compaction_worklists_,
                std::ptr::null_mut::<CompactionWorklists>(),
            );
        }
        if !(*this).is_enabled_ {
            return sweeping_config_compactable_space_handling::kSweep;
        }
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            HeapBase::stats_collector(RawHeap::heap((*this).heap_)),
            StatsCollector::kAtomicCompact,
        ));
        rt::local!(movable_references, MovableReferences);
        MovableReferences::ctor(movable_references, RawHeap::heap((*this).heap_));
        let _movable_references = rt::guard(movable_references);
        let mut local = Worklist_Local::<*mut *const rt::c_void, 256>::new(
            CompactionWorklists::movable_slots_worklist((*this).compaction_worklists_.op_arrow()),
        );
        let _local = rt::guard(&raw mut local);
        let mut slot = std::ptr::null_mut::<*const rt::c_void>();
        while Worklist_Local::<*mut *const rt::c_void, 256>::Pop(&raw mut local, &raw mut slot) {
            MovableReferences::AddOrFilter(movable_references, slot);
        }
        unique_ptr_CompactionWorklists::reset_CompactionWorklists_ptr(
            &raw mut (*this).compaction_worklists_,
            std::ptr::null_mut::<CompactionWorklists>(),
        );
        let sticky_bits = HeapBase::sticky_bits(RawHeap::heap((*this).heap_));
        for space in rt::values(
            vector_NormalPageSpace_ptr::begin(&raw mut (*this).compactable_spaces_).__i_,
            vector_NormalPageSpace_ptr::end(&raw mut (*this).compactable_spaces_).__i_,
        ) {
            CompactSpace(space, movable_references, sticky_bits);
        }
        (*this).enable_for_next_gc_for_testing_ = false;
        (*this).is_enabled_ = false;
        sweeping_config_compactable_space_handling::kIgnore
    }

    pub unsafe fn EnableForNextGCForTesting(this: *mut Self) { (*this).enable_for_next_gc_for_testing_ = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compactor {
    pub heap_: *mut RawHeap,
    /// Compactor does not own the compactable spaces. The heap owns all spaces.
    pub compactable_spaces_: vector_NormalPageSpace_ptr,
    pub compaction_worklists_: unique_ptr_CompactionWorklists,
    pub is_enabled_: bool,
    pub is_cancelled_: bool,
    pub enable_for_next_gc_for_testing_: bool,
}

impl Compactor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CompactionWorklists::__Cr_dtor_a69c5(&raw mut (*this).compaction_worklists_);
        vector_NormalPageSpace_ptr::__Cr_dtor_6810b(&raw mut (*this).compactable_spaces_);
    }

    #[inline]
    pub unsafe fn compaction_worklists(this: *mut Self) -> *mut CompactionWorklists {
        (*this).compaction_worklists_.get()
    }

    #[inline]
    pub unsafe fn IsEnabledForTesting(this: *const Self) -> bool { (*this).is_enabled_ }
}
