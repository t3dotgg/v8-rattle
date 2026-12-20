// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compactor.cc, src/heap/cppgc-internal/compactor.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::HeapMarkingType;
use crate::lib::map;
use crate::lib::functional::less;
use crate::lib::map::{LazySynthThreeWayComparatorU8PtrPtr, MapIteratorU8Ptr, MapU8Ptr, ne};
use crate::lib::memory::{allocator, default_delete, make_unique_3, unique_ptr};
use crate::lib::numeric::accumulate_normal_page_space;
use crate::lib::tree::TreeNodeU8Ptr;
use crate::lib::unordered_map::{UnorderedMapVoidPtr, eq};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_not_null, v8_fatal};
use crate::src::base::macros::Use;
use crate::src::copies::base::logging::{
    cmp_eq_impl_ptr_ptr___value_type___tree_iterator___map_iterator, cmp_eq_impl_void_2,
};
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::{AccessMode, KB};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, StickyBits};
use crate::src::heap::cppgc_internal::heap_config::CompactableSpaceHandling;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::memory::set_memory_inaccessible;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compactor {
    pub heap: *mut RawHeap,
    /// Compactor does not own the compactable spaces. The heap owns all spaces.
    pub compactable_spaces: vector<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>,
    pub compaction_worklists: unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>>,
    pub is_enabled: bool,
    pub is_cancelled: bool,
    pub enable_for_next_gc_for_testing: bool,
}

impl Compactor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::destroy_2::<()>(
            &raw mut (*this).compaction_worklists,
        );
        vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::destroy(&raw mut (*this).compactable_spaces);
    }

    #[inline]
    pub unsafe fn compaction_worklists(this: *mut Self) -> *mut CompactionWorklists {
        (*this).compaction_worklists.get()
    }

    #[inline]
    pub unsafe fn is_enabled_for_testing(this: *const Self) -> bool { (*this).is_enabled }
}

/// Freelist size threshold that must be exceeded before compaction
/// should be considered.
pub const FREE_LIST_SIZE_THRESHOLD: usize = 512 * KB;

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
    pub heap: *mut HeapBase,
    /// Map from movable reference (value) to its slot. Upon moving an object its
    /// slot pointing to it requires updating. Movable reference should currently
    /// have only a single movable reference to them registered.
    pub movable_references: UnorderedMapVoidPtr,
    /// Map of interior slots to their final location. Needs to be an ordered map
    /// as it is used to walk through slots starting at a given memory address.
    /// Requires log(n) lookup to make the early bailout reasonably fast.
    ///
    /// - The initial value for a given key is nullptr.
    /// - Upon moving an object this value is adjusted accordingly.
    pub interior_movable_references: MapU8Ptr,
    pub heap_has_move_listeners: bool,
}

impl MovableReferences {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapU8Ptr::destroy_2::<allocator<TreeNodeU8Ptr>>(&raw mut (*this).interior_movable_references);
        UnorderedMapVoidPtr::destroy(&raw mut (*this).movable_references);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap = heap;
        (*this).movable_references = UnorderedMapVoidPtr::new();
        MapU8Ptr::construct(&raw mut (*this).interior_movable_references);
        (*this).heap_has_move_listeners = HeapBase::has_move_listeners(heap);
    }
}

impl rt::Destroy for MovableReferences {
    #[inline(always)]
    unsafe fn destroy(this: *mut MovableReferences) { MovableReferences::destroy(this) }
}

impl MovableReferences {
    #[cfg(not(feature = "libv8.so"))]
    /// Adds a slot for compaction. Filters slots in dead objects.
    pub unsafe fn add_or_filter(this: *mut Self, mut slot: *mut *const rt::c_void) {
        let slot_page = BasePage::from_inner_address_mut((*this).heap, slot as *mut rt::c_void) as *const BasePage;
        check_not_null!(slot_page, c"(slot_page) != nullptr");
        let mut value = *slot;
        if value.is_null() {
            return;
        }
        // All slots and values are part of Oilpan's heap.
        // - Slots may be contained within dead objects if e.g. the write barrier
        //   registered the slot while backing itself has not been marked live in
        //   time. Slots in dead objects are filtered below.
        // - Values may only be contained in or point to live objects.

        let slot_header = BasePage::object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(
            slot_page,
            slot as *mut rt::c_void,
        ) as *const HeapObjectHeader;
        // Filter the slot since the object that contains the slot is dead.
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(slot_header) {
            return;
        }
        let value_page = BasePage::from_inner_address((*this).heap, value);
        check_not_null!(value_page, c"(value_page) != nullptr");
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
        let value_header =
            BasePage::object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(value_page, value);
        check!(
            HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(value_header),
            c"value_header.IsMarked()"
        );
        // Slots may have been recorded already but must point to the same value.
        let reference_it = UnorderedMapVoidPtr::find_mut(&raw mut (*this).movable_references, &raw const value);
        if !eq::<*const rt::c_void, *mut *const rt::c_void>(
            reference_it,
            UnorderedMapVoidPtr::end_mut(&raw mut (*this).movable_references),
        ) {
            let _cmp = cmp_eq_impl_void_2(slot, (*reference_it.arrow()).second);
            rt::check!(_cmp, v8_fatal, c"slot == reference_it->second");
            return;
        }
        // Add regular movable reference.
        UnorderedMapVoidPtr::emplace::<
            *mut *const rt::c_void,
            *mut *mut *const rt::c_void,
            *mut *const rt::c_void,
            *mut *mut *const rt::c_void,
            *const rt::c_void,
            *mut *const rt::c_void,
        >(&raw mut (*this).movable_references, &raw mut value, &raw mut slot);
        // Check whether the slot itself resides on a page that is compacted.
        if !BaseSpace::is_compactable(BasePage::space(slot_page)) {
            return;
        }
        let _cmp = cmp_eq_impl_ptr_ptr___value_type___tree_iterator___map_iterator(
            MapU8Ptr::end_mut(&raw mut (*this).interior_movable_references),
            MapU8Ptr::find_mut_2(&raw mut (*this).interior_movable_references, &raw const slot),
        );
        rt::check!(_cmp, v8_fatal, c"interior_movable_references_.end() == interior_movable_references_.find(slot)");
        MapU8Ptr::emplace::<
            *mut *mut *const rt::c_void,
            *mut *mut rt::c_void,
            TreeNodeU8Ptr,
            *mut *mut *const rt::c_void,
            *mut rt::c_void,
            (),
        >(&raw mut (*this).interior_movable_references, &raw mut slot, &mut std::ptr::null_mut::<rt::c_void>());
    }

    /// Relocates a backing store |from| -> |to|.
    pub unsafe fn relocate(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        if (*this).heap_has_move_listeners {
            HeapBase::call_move_listeners(
                (*this).heap,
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
        if !MapU8Ptr::empty(&raw const (*this).interior_movable_references) {
            let header = HeapObjectHeader::from_object_mut(to as *mut rt::c_void) as *const HeapObjectHeader;
            let size = HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header);
            Self::relocate_interior_references(this, from, to, size);
        }
        let it = UnorderedMapVoidPtr::find_mut(&raw mut (*this).movable_references, &(from as *const rt::c_void));
        // This means that there is no corresponding slot for a live object.
        // This may happen because a mutator may change the slot to point to a
        // different object because e.g. incremental marking marked an object
        // as live that was later on replaced.
        if eq::<*const rt::c_void, *mut *const rt::c_void>(
            it,
            UnorderedMapVoidPtr::end_mut(&raw mut (*this).movable_references),
        ) {
            return;
        }
        // If the object is referenced by a slot that is contained on a compacted
        // area itself, check whether it can be updated already.
        let mut slot = (*it.arrow()).second;
        let interior_it = MapU8Ptr::find_mut_2(&raw mut (*this).interior_movable_references, &raw const slot);
        if ne::<*mut *const rt::c_void, *mut u8, TreeNodeU8Ptr>(
            interior_it,
            MapU8Ptr::end_mut(&raw mut (*this).interior_movable_references),
        ) {
            let slot_location = (*MapIteratorU8Ptr::arrow(&raw const interior_it)).second as *mut *const rt::c_void;
            if slot_location.is_null() {
                (*MapIteratorU8Ptr::arrow(&raw const interior_it)).second = to;
            } else {
                slot = slot_location;
            }
        }
        // Compaction is atomic so slot should not be updated during compaction.
        // Update the slots new value.
        *slot = to as *const rt::c_void;
    }

    /// Relocates interior slots in a backing store that is moved |from| -> |to|.
    pub unsafe fn relocate_interior_references(this: *mut Self, from: *mut u8, to: *mut u8, size: usize) {
        // |from| is a valid address for a slot.
        let mut interior_it = MapU8Ptr::lower_bound::<LazySynthThreeWayComparatorU8PtrPtr, less<*mut *const rt::c_void>>(
            &raw mut (*this).interior_movable_references,
            &(from as *mut *const rt::c_void),
        );
        if map::eq::<*mut *const rt::c_void, *mut u8, TreeNodeU8Ptr>(
            interior_it,
            MapU8Ptr::end_mut(&raw mut (*this).interior_movable_references),
        ) {
            return;
        }
        let mut offset =
            rt::ptr_diff((*MapIteratorU8Ptr::arrow(&raw const interior_it)).first as *const u8, from) as usize;
        while offset < size {
            if (*MapIteratorU8Ptr::arrow(&raw const interior_it)).second.is_null() {
                // Update the interior reference value, so that when the object the slot
                // is pointing to is moved, it can reuse this value.
                let reference = to.add(offset);
                (*MapIteratorU8Ptr::arrow(&raw const interior_it)).second = reference;
                // If the |slot|'s content is pointing into the region [from, from +
                // size) we are dealing with an interior pointer that does not point to
                // a valid HeapObjectHeader. Such references need to be fixed up
                // immediately.
                let reference_contents = reference as *mut *mut u8;
                if *reference_contents > from && *reference_contents < from.add(size) {
                    *reference_contents = to.offset(rt::ptr_diff(*reference_contents, from));
                }
            }
            MapIteratorU8Ptr::post_inc(&raw mut interior_it, 0);
            if map::eq::<*mut *const rt::c_void, *mut u8, TreeNodeU8Ptr>(
                interior_it,
                MapU8Ptr::end_mut(&raw mut (*this).interior_movable_references),
            ) {
                return;
            }
            offset = rt::ptr_diff((*MapIteratorU8Ptr::arrow(&raw const interior_it)).first as *const u8, from) as usize;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionState {
    pub space: *mut NormalPageSpace,
    pub movable_references: *mut MovableReferences,
    /// Page into which compacted object will be written to.
    pub current_page: *mut NormalPage,
    /// Offset into |current_page| to the next free address.
    pub used_bytes_in_current_page: usize,
    /// Additional pages in the current space that can be used as compaction
    /// targets. Pages that remain available at the compaction can be released.
    pub available_pages: vector<*mut NormalPage, allocator<*mut NormalPage>>,
}

impl CompactionState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut NormalPage, allocator<*mut NormalPage>>::destroy(&raw mut (*this).available_pages);
    }

    #[inline]
    pub unsafe fn new(space: *mut NormalPageSpace, movable_references: *mut MovableReferences) -> Self {
        Self {
            space,
            movable_references,
            current_page: std::ptr::null_mut::<NormalPage>(),
            used_bytes_in_current_page: 0,
            available_pages: vector::<*mut NormalPage, allocator<*mut NormalPage>>::new(),
        }
    }

    #[inline]
    pub unsafe fn add_page(this: *mut Self, page: *mut NormalPage) {
        // If not the first page, add |page| onto the available pages chain.
        if (*this).current_page.is_null() {
            (*this).current_page = page;
        } else {
            vector::<*mut NormalPage, allocator<*mut NormalPage>>::push_back_copy(
                &raw mut (*this).available_pages,
                page,
            );
        }
    }

    #[inline]
    pub unsafe fn relocate_object(this: *mut Self, page: *const NormalPage, header: *mut u8, size: usize) {
        // Allocate and copy over the live object.
        let mut compact_frontier =
            NormalPage::payload_start_mut((*this).current_page).add((*this).used_bytes_in_current_page);
        if compact_frontier.add(size) > NormalPage::payload_end_mut((*this).current_page) {
            // Can't fit on current page. Add remaining onto the freelist and advance
            // to next available page.
            Self::return_current_page_to_space(this);
            (*this).current_page =
                *vector::<*mut NormalPage, allocator<*mut NormalPage>>::back_mut(&raw mut (*this).available_pages);
            vector::<*mut NormalPage, allocator<*mut NormalPage>>::pop_back(&raw mut (*this).available_pages);
            (*this).used_bytes_in_current_page = 0;
            compact_frontier = NormalPage::payload_start_mut((*this).current_page);
        }
        if compact_frontier != header {
            // Use a non-overlapping copy, if possible.
            if (*this).current_page as *const NormalPage == page {
                rt::memmove(compact_frontier as *mut rt::c_void, header as *const rt::c_void, size);
            } else {
                rt::memcpy(compact_frontier as *mut rt::c_void, header as *const rt::c_void, size);
            }
            MovableReferences::relocate(
                (*this).movable_references,
                header.add(size_of::<HeapObjectHeader>()),
                compact_frontier.add(size_of::<HeapObjectHeader>()),
                size,
            );
        }
        ObjectStartBitmap::set_bit::<{ AccessMode::NonAtomic as u8 }>(
            NormalPage::object_start_bitmap((*this).current_page),
            compact_frontier,
        );
        (*this).used_bytes_in_current_page = (*this).used_bytes_in_current_page.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn finish_compacting_space(this: *mut Self) {
        // If the current page hasn't been allocated into, add it to the available
        // list, for subsequent release below.
        if (*this).used_bytes_in_current_page == 0 {
            vector::<*mut NormalPage, allocator<*mut NormalPage>>::push_back_copy(
                &raw mut (*this).available_pages,
                (*this).current_page,
            );
        } else {
            Self::return_current_page_to_space(this);
        }
        // Return remaining available pages back to the backend.
        for page in rt::values(
            vector::<*mut NormalPage, allocator<*mut NormalPage>>::begin_mut(&raw mut (*this).available_pages).__i,
            vector::<*mut NormalPage, allocator<*mut NormalPage>>::end_mut(&raw mut (*this).available_pages).__i,
        ) {
            set_memory_inaccessible(NormalPage::payload_start_mut(page) as *mut rt::c_void, NormalPage::payload_size());
            NormalPage::destroy_with_page(page);
        }
    }

    #[inline]
    pub unsafe fn finish_compacting_page(this: *mut Self, page: *mut NormalPage) {
        ObjectStartBitmap::mark_as_fully_populated(NormalPage::object_start_bitmap(page));
    }

    #[inline]
    pub unsafe fn return_current_page_to_space(this: *mut Self) {
        BaseSpace::add_page((*this).space as *mut BaseSpace, (*this).current_page as *mut BasePage);
        if (*this).used_bytes_in_current_page != NormalPage::payload_size() {
            // Put the remainder of the page onto the free list.
            let freed_size = NormalPage::payload_size().wrapping_sub((*this).used_bytes_in_current_page);
            let payload = NormalPage::payload_start_mut((*this).current_page);
            let free_start = payload.add((*this).used_bytes_in_current_page);
            set_memory_inaccessible(free_start as *mut rt::c_void, freed_size);
            FreeList::add(
                NormalPageSpace::free_list_mut((*this).space),
                FreeListBlock { address: free_start as *mut rt::c_void, size: freed_size },
            );
            ObjectStartBitmap::set_bit::<{ AccessMode::NonAtomic as u8 }>(
                NormalPage::object_start_bitmap((*this).current_page),
                free_start,
            );
        }
    }
}

impl rt::Destroy for CompactionState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompactionState) { CompactionState::destroy(this) }
}

pub unsafe fn compact_page(page: *mut NormalPage, compaction_state: *mut CompactionState, sticky_bits: StickyBits) {
    CompactionState::add_page(compaction_state, page);
    ObjectStartBitmap::clear(NormalPage::object_start_bitmap(page));
    let mut header_address = NormalPage::payload_start_mut(page);
    while header_address < NormalPage::payload_end_mut(page) {
        let header = header_address as *mut HeapObjectHeader;
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            // Unpoison the freelist entry so that we can compact into it as wanted.
            header_address = header_address.add(size);
            continue;
        }
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
            // Compaction is currently launched only from AtomicPhaseEpilogue, so it's
            // guaranteed to be on the mutator thread - no need to postpone
            // finalization.
            HeapObjectHeader::finalize(header);
            header_address = header_address.add(size);
            continue;
        }
        // Object is marked.

        if matches!(sticky_bits, StickyBits::Disabled) {
            HeapObjectHeader::unmark::<{ AccessMode::NonAtomic as u8 }>(header);
        }
        // Potentially unpoison the live object as well as it is the source of
        // the copy.
        {
            let unused_tmp_array_for_use_macro: [Use; 2] = [
                Use::new::<*mut u8>(&mut HeapObjectHeader::object_start(header)),
                Use::new::<usize>(&mut HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header)),
            ];
        }
        CompactionState::relocate_object(compaction_state, page, header_address, size);
        header_address = header_address.add(size);
    }
    CompactionState::finish_compacting_page(compaction_state, page);
}

pub unsafe fn compact_space(
    space: *mut NormalPageSpace,
    movable_references: *mut MovableReferences,
    sticky_bits: StickyBits,
) {
    FreeList::clear(NormalPageSpace::free_list_mut(space));
    // Compaction generally follows Jonker's algorithm for fast garbage
    // compaction. Compaction is performed in-place, sliding objects down over
    // unused holes for a smaller heap page footprint and improved locality. A
    // "compaction pointer" is consequently kept, pointing to the next available
    // address to move objects down to. It will belong to one of the already
    // compacted pages for this space, but as compaction proceeds, it will not
    // belong to the same page as the one being currently compacted.
    //
    // The compaction pointer is represented by the
    // |(current_page, used_bytes_in_current_page)| pair, with
    // |used_bytes_in_current_page| being the offset into |current_page|, making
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

    rt::object!(
        vector<*mut BasePage, allocator<*mut BasePage>>,
        pages = BaseSpace::remove_all_pages(space as *mut BaseSpace)
    );
    if vector::<*mut BasePage, allocator<*mut BasePage>>::empty(pages) {
        return;
    }
    rt::scoped!(CompactionState, compaction_state = CompactionState::new(space, movable_references));
    for page in rt::values(
        vector::<*mut BasePage, allocator<*mut BasePage>>::begin_mut(pages).__i,
        vector::<*mut BasePage, allocator<*mut BasePage>>::end_mut(pages).__i,
    ) {
        BasePage::reset_marked_bytes(page, 0);
        // Large objects do not belong to this arena.
        compact_page(NormalPage::from_mut(page), &raw mut compaction_state, sticky_bits);
    }
    CompactionState::finish_compacting_space(&raw mut compaction_state);
    // Sweeping will verify object start bitmap of compacted space.
}

pub unsafe fn update_heap_residency(
    spaces: *const vector<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>,
) -> usize {
    accumulate_normal_page_space(
        vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::cbegin(spaces),
        vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::cend(spaces),
        0,
        |acc: usize, space: *const NormalPageSpace| -> usize {
            if BaseSpace::size(space as *const BaseSpace) == 0 {
                return acc;
            }
            acc.wrapping_add(FreeList::size(NormalPageSpace::free_list(space)))
        },
    ) as usize
}

impl Compactor {
    pub unsafe fn construct(this: *mut Self, heap: *mut RawHeap) {
        (*this).heap = heap;
        (*this).compactable_spaces = vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::new();
        (*this).compaction_worklists = unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::new();
        (*this).is_enabled = false;
        (*this).is_cancelled = false;
        (*this).enable_for_next_gc_for_testing = false;
        for space in rt::each(RawHeap::begin((*this).heap).__i, RawHeap::end((*this).heap).__i) {
            if !BaseSpace::is_compactable((*space).arrow()) {
                continue;
            }
            vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::push_back_move(
                &raw mut (*this).compactable_spaces,
                (*space).get() as *mut NormalPageSpace,
            );
        }
    }

    pub unsafe fn should_compact(
        this: *const Self,
        marking_type: HeapMarkingType,
        stack_state: EmbedderStackState,
    ) -> bool {
        if vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::empty(&raw const (*this).compactable_spaces)
            || (matches!(marking_type, HeapMarkingType::Atomic)
                && matches!(stack_state, EmbedderStackState::MayContainHeapPointers))
        {
            // The following check ensures that tests that want to test compaction are
            // not interrupted by garbage collections that cannot use compaction.
            return false;
        }
        if (*this).enable_for_next_gc_for_testing {
            return true;
        }
        let free_list_size = update_heap_residency(&raw const (*this).compactable_spaces);
        free_list_size > FREE_LIST_SIZE_THRESHOLD
    }

    pub unsafe fn initialize_if_should_compact(
        this: *mut Self,
        marking_type: HeapMarkingType,
        stack_state: EmbedderStackState,
    ) {
        if !Self::should_compact(this, marking_type, stack_state) {
            return;
        }
        unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::assign_move_unique_ptr(
            &raw mut (*this).compaction_worklists,
            &mut rt::scoped(make_unique_3::<CompactionWorklists>()).0,
        );
        (*this).is_enabled = true;
        (*this).is_cancelled = false;
    }

    pub unsafe fn cancel_if_should_not_compact(
        this: *mut Self,
        marking_type: HeapMarkingType,
        stack_state: EmbedderStackState,
    ) {
        if !(*this).is_enabled || Self::should_compact(this, marking_type, stack_state) {
            return;
        }
        (*this).is_cancelled = true;
        (*this).is_enabled = false;
    }

    /// Returns whether spaces need to be processed by the Sweeper after
    /// compaction.
    pub unsafe fn compact_spaces_if_enabled(this: *mut Self) -> CompactableSpaceHandling {
        if (*this).is_cancelled && (*this).compaction_worklists.to_bool() {
            Worklist::<*mut *const rt::c_void, 256>::clear(CompactionWorklists::movable_slots_worklist(
                (*this).compaction_worklists.arrow(),
            ));
            unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::reset::<()>(
                &raw mut (*this).compaction_worklists,
                std::ptr::null_mut::<CompactionWorklists>(),
            );
        }
        if !(*this).is_enabled {
            return CompactableSpaceHandling::Sweep;
        }
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(RawHeap::heap((*this).heap)),
            StatsCollectorScopeId::AtomicCompact,
        ));
        rt::object!(movable_references = MovableReferences::construct(RawHeap::heap((*this).heap)));
        rt::scoped!(
            WorklistLocal<*mut *const rt::c_void, 256>,
            local = WorklistLocal::<*mut *const rt::c_void, 256>::new(CompactionWorklists::movable_slots_worklist(
                (*this).compaction_worklists.arrow()
            ))
        );
        let mut slot = std::ptr::null_mut::<*const rt::c_void>();
        while WorklistLocal::<*mut *const rt::c_void, 256>::pop(&raw mut local, &raw mut slot) {
            MovableReferences::add_or_filter(movable_references, slot);
        }
        unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::reset::<()>(
            &raw mut (*this).compaction_worklists,
            std::ptr::null_mut::<CompactionWorklists>(),
        );
        let sticky_bits = HeapBase::sticky_bits(RawHeap::heap((*this).heap));
        for space in rt::values(
            vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::begin_mut(
                &raw mut (*this).compactable_spaces,
            )
            .__i,
            vector::<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>::end_mut(
                &raw mut (*this).compactable_spaces,
            )
            .__i,
        ) {
            compact_space(space, movable_references, sticky_bits);
        }
        (*this).enable_for_next_gc_for_testing = false;
        (*this).is_enabled = false;
        CompactableSpaceHandling::Ignore
    }

    pub unsafe fn enable_for_next_gc_for_testing(this: *mut Self) { (*this).enable_for_next_gc_for_testing = true; }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/compactor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
