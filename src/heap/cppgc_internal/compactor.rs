// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compactor.cc, src/heap/cppgc-internal/compactor.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::HeapMarkingType;
use crate::lib::map;
use crate::lib::map::{MapU8Ptr, ne};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::numeric::accumulate_normal_page_space;
use crate::lib::tree::TreeNodeU8Ptr;
use crate::lib::unordered_map::{UnorderedMapVoidPtr, eq};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, check_not_null, v8_fatal};
use crate::src::base::macros::Use;
use crate::src::copies::base::logging::cmp_eq_impl;
use crate::src::copies::lib::memory::make_unique_compaction_worklists;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::globals::{AccessMode, KB};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, StickyBits};
use crate::src::heap::cppgc_internal::heap_config::CompactableSpaceHandling;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::memory::set_memory_inaccessible;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::cppgc_internal::globals::PAGE_SIZE, src::heap::cppgc_internal::heap_space::BaseSpace};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compactor {
    pub heap: Ptr<RawHeap>,
    /// Compactor does not own the compactable spaces. The heap owns all spaces.
    pub compactable_spaces: vector<Ptr<NormalPageSpace>, allocator<Ptr<NormalPageSpace>>>,
    pub compaction_worklists: unique_ptr<CompactionWorklists, default_delete<CompactionWorklists>>,
    pub is_enabled: bool,
    pub is_cancelled: bool,
    pub enable_for_next_gc_for_testing: bool,
}

impl Compactor {
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(!self.is_enabled);
        self.compaction_worklists.destroy::<(), (), (), ()>();
        self.compactable_spaces.destroy();
    }

    #[inline]
    pub unsafe fn compaction_worklists(&self) -> Ptr<CompactionWorklists> { self.compaction_worklists.get() }

    #[inline]
    pub unsafe fn is_enabled_for_testing(&self) -> bool { self.is_enabled }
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
    pub heap: Ptr<HeapBase>,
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
    pub unsafe fn destroy(&self) {
        self.interior_movable_references.destroy_3::<allocator<TreeNodeU8Ptr>>();
        self.movable_references.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().heap = heap;
        self.m().movable_references = UnorderedMapVoidPtr::new();
        self.interior_movable_references.construct();
        self.m().heap_has_move_listeners = heap.has_move_listeners();
    }
}

impl rt::Destroy for MovableReferences {
    #[inline(always)]
    unsafe fn destroy(this: *mut MovableReferences) { MovableReferences::destroy(&*this) }
}

impl MovableReferences {
    /// Adds a slot for compaction. Filters slots in dead objects.
    pub unsafe fn add_or_filter(&self, mut slot: Ptr<Ptr<rt::c_void>>) {
        let slot_page = BasePage::from_inner_address_mut(self.heap, slot.cast());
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

        let slot_header =
            slot_page.object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(slot.cast());
        // Filter the slot since the object that contains the slot is dead.
        if !slot_header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            return;
        }
        let value_page = BasePage::from_inner_address(self.heap, value);
        check_not_null!(value_page, c"(value_page) != nullptr");
        // The following cases are not compacted and do not require recording:
        // - Compactable object on large pages.
        // - Compactable object on non-compactable spaces.
        if value_page.is_large() || !value_page.space().is_compactable() {
            return;
        }
        // Slots must reside in and values must point to live objects at this
        // point. |value| usually points to a separate object but can also point
        // to the an interior pointer in the same object storage which is why the
        // dynamic header lookup is required.
        let value_header = value_page.object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(value);
        check!(value_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(), c"value_header.IsMarked()");
        // Slots may have been recorded already but must point to the same value.
        let reference_it = self.movable_references.find_mut_2(value.p());
        if !eq(reference_it, self.movable_references.end_mut()) {
            check_eq!(slot, reference_it.second, c"slot == reference_it->second");
            return;
        }
        // Add regular movable reference.
        self.movable_references
            .emplace::<Ptr<Ptr<rt::c_void>>, Ptr<Ptr<Ptr<rt::c_void>>>, Ptr<Ptr<rt::c_void>>>(value.p(), slot.p());
        // Check whether the slot itself resides on a page that is compacted.
        if !slot_page.space().is_compactable() {
            return;
        }
        let _cmp = cmp_eq_impl(
            self.interior_movable_references.end_mut(),
            self.interior_movable_references.find_mut(slot.p()),
        );
        rt::check!(_cmp, v8_fatal, c"interior_movable_references_.end() == interior_movable_references_.find(slot)");
        self.interior_movable_references.emplace_ref::<Ptr<rt::c_void>>(slot.p(), Ptr::to(&mut Ptr::null()));
    }

    /// Relocates a backing store |from| -> |to|.
    pub unsafe fn relocate(&self, from: Ptr<u8>, to: Ptr<u8>, size_including_header: usize) {
        if self.heap_has_move_listeners {
            self.heap.call_move_listeners(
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
        if !self.interior_movable_references.empty() {
            let header = HeapObjectHeader::from_object_mut(to.cast());
            let size = header.object_size::<{ AccessMode::NonAtomic as u8 }>();
            self.relocate_interior_references(from, to, size);
        }
        let it = self.movable_references.find_mut_2(Ptr::to(&mut from.cast()));
        // This means that there is no corresponding slot for a live object.
        // This may happen because a mutator may change the slot to point to a
        // different object because e.g. incremental marking marked an object
        // as live that was later on replaced.
        if eq(it, self.movable_references.end_mut()) {
            return;
        }
        // If the object is referenced by a slot that is contained on a compacted
        // area itself, check whether it can be updated already.
        let mut slot = it.second;
        let interior_it = self.interior_movable_references.find_mut(slot.p());
        if ne(interior_it, self.interior_movable_references.end_mut()) {
            let slot_location = interior_it.arrow().second.cast::<Ptr<rt::c_void>>();
            if slot_location.is_null() {
                interior_it.arrow().m().second = to;
            } else {
                slot = slot_location;
            }
        }
        // Compaction is atomic so slot should not be updated during compaction.
        rt::dcheck!(from.cast() == *slot);
        // Update the slots new value.
        *slot.m() = to.cast();
    }

    /// Relocates interior slots in a backing store that is moved |from| -> |to|.
    pub unsafe fn relocate_interior_references(&self, from: Ptr<u8>, to: Ptr<u8>, size: usize) {
        // |from| is a valid address for a slot.
        let interior_it = self.interior_movable_references.lower_bound(Ptr::to(&mut from.cast()));
        if map::eq(interior_it, self.interior_movable_references.end_mut()) {
            return;
        }
        // DCHECK_GE(reinterpret_cast<Address>(interior_it->first), from);
        let mut offset = rt::ptr_diff(interior_it.arrow().first.cast::<u8>(), from) as usize;
        while offset < size {
            if interior_it.arrow().second.is_null() {
                // Update the interior reference value, so that when the object the slot
                // is pointing to is moved, it can reuse this value.
                let reference = to.add(offset);
                interior_it.arrow().m().second = reference;
                // If the |slot|'s content is pointing into the region [from, from +
                // size) we are dealing with an interior pointer that does not point to
                // a valid HeapObjectHeader. Such references need to be fixed up
                // immediately.
                let reference_contents = reference.cast::<Ptr<u8>>();
                if *reference_contents > from && *reference_contents < from.add(size) {
                    *reference_contents.m() = to.offset(rt::ptr_diff(*reference_contents, from));
                }
            }
            interior_it.post_inc(0);
            if map::eq(interior_it, self.interior_movable_references.end_mut()) {
                return;
            }
            offset = rt::ptr_diff(interior_it.arrow().first.cast::<u8>(), from) as usize;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionState {
    pub space: Ptr<NormalPageSpace>,
    pub movable_references: Ptr<MovableReferences>,
    /// Page into which compacted object will be written to.
    pub current_page: Ptr<NormalPage>,
    /// Offset into |current_page| to the next free address.
    pub used_bytes_in_current_page: usize,
    /// Additional pages in the current space that can be used as compaction
    /// targets. Pages that remain available at the compaction can be released.
    pub available_pages: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
}

impl CompactionState {
    #[inline]
    pub unsafe fn destroy(&self) { self.available_pages.destroy(); }

    #[inline]
    pub unsafe fn new(space: Ptr<NormalPageSpace>, movable_references: Ptr<MovableReferences>) -> Self {
        Self {
            space,
            movable_references,
            current_page: Ptr::null(),
            used_bytes_in_current_page: 0,
            available_pages: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn add_page(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(self.space.cast() == BasePage::space(&*page));
        // If not the first page, add |page| onto the available pages chain.
        if self.current_page.is_null() {
            self.m().current_page = page;
        } else {
            self.available_pages.push_back_copy(page);
        }
    }

    #[inline]
    pub unsafe fn relocate_object(&self, page: Ptr<NormalPage>, header: Ptr<u8>, size: usize) {
        // Allocate and copy over the live object.
        let mut compact_frontier = self.current_page.payload_start_mut().add(self.used_bytes_in_current_page);
        if compact_frontier.add(size) > self.current_page.payload_end_mut() {
            // Can't fit on current page. Add remaining onto the freelist and advance
            // to next available page.
            self.return_current_page_to_space();
            self.m().current_page = *self.available_pages.back_mut();
            self.available_pages.pop_back();
            self.m().used_bytes_in_current_page = 0;
            compact_frontier = self.current_page.payload_start_mut();
        }
        if compact_frontier != header {
            // Use a non-overlapping copy, if possible.
            if self.current_page == page {
                rt::memmove(compact_frontier.cast::<rt::c_void>(), header.cast::<rt::c_void>(), size);
            } else {
                rt::memcpy(compact_frontier.cast::<rt::c_void>(), header.cast::<rt::c_void>(), size);
            }
            self.movable_references.relocate(
                header.add(size_of::<HeapObjectHeader>()),
                compact_frontier.add(size_of::<HeapObjectHeader>()),
                size,
            );
        }
        self.current_page.object_start_bitmap().set_bit::<{ AccessMode::NonAtomic as u8 }>(compact_frontier);
        self.m().used_bytes_in_current_page = self.used_bytes_in_current_page.wrapping_add(size);
        rt::dcheck!(self.used_bytes_in_current_page <= NormalPage::payload_size());
    }

    #[inline]
    pub unsafe fn finish_compacting_space(&self) {
        // If the current page hasn't been allocated into, add it to the available
        // list, for subsequent release below.
        if self.used_bytes_in_current_page == 0 {
            self.available_pages.push_back_copy(self.current_page);
        } else {
            self.return_current_page_to_space();
        }
        // Return remaining available pages back to the backend.
        for page in rt::values(self.available_pages.begin_mut().__i, self.available_pages.end_mut().__i) {
            set_memory_inaccessible(page.payload_start_mut().cast(), NormalPage::payload_size());
            NormalPage::destroy_with_page(page);
        }
    }

    #[inline]
    pub unsafe fn finish_compacting_page(&self, page: Ptr<NormalPage>) {
        page.object_start_bitmap().mark_as_fully_populated();
    }

    #[inline]
    pub unsafe fn return_current_page_to_space(&self) {
        rt::dcheck!(self.space.cast() == BasePage::space(&*self.current_page));
        self.space.add_page(self.current_page.cast());
        if self.used_bytes_in_current_page != NormalPage::payload_size() {
            // Put the remainder of the page onto the free list.
            let freed_size = NormalPage::payload_size().wrapping_sub(self.used_bytes_in_current_page);
            let payload = self.current_page.payload_start_mut();
            let free_start = payload.add(self.used_bytes_in_current_page);
            set_memory_inaccessible(free_start.cast(), freed_size);
            (*self.space.free_list_mut()).add(FreeListBlock { address: free_start.cast(), size: freed_size });
            self.current_page.object_start_bitmap().set_bit::<{ AccessMode::NonAtomic as u8 }>(free_start);
        }
    }
}

impl rt::Destroy for CompactionState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompactionState) { CompactionState::destroy(&*this) }
}

pub unsafe fn compact_page(page: Ptr<NormalPage>, compaction_state: Ptr<CompactionState>, sticky_bits: StickyBits) {
    compaction_state.add_page(page);
    page.object_start_bitmap().clear();
    let mut header_address = page.payload_start_mut();
    while header_address < page.payload_end_mut() {
        let header = header_address.cast::<HeapObjectHeader>();
        let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        rt::dcheck!(size > 0);
        rt::dcheck!(size < PAGE_SIZE);
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            // Unpoison the freelist entry so that we can compact into it as wanted.
            header_address = header_address.add(size);
            continue;
        }
        if !header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            // Compaction is currently launched only from AtomicPhaseEpilogue, so it's
            // guaranteed to be on the mutator thread - no need to postpone
            // finalization.
            header.finalize();
            header_address = header_address.add(size);
            continue;
        }
        // Object is marked.

        if matches!(sticky_bits, StickyBits::Disabled) {
            header.unmark::<{ AccessMode::NonAtomic as u8 }>();
        }
        // Potentially unpoison the live object as well as it is the source of
        // the copy.
        {
            let unused_tmp_array_for_use_macro: [Use; 2] = [
                Use::new(Ptr::to(&mut header.object_start())),
                Use::new(Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>())),
            ];
        }
        compaction_state.relocate_object(page, header_address, size);
        header_address = header_address.add(size);
    }
    compaction_state.finish_compacting_page(page);
}

pub unsafe fn compact_space(
    space: Ptr<NormalPageSpace>,
    movable_references: Ptr<MovableReferences>,
    sticky_bits: StickyBits,
) {
    rt::dcheck!(BaseSpace::is_compactable(&*space));
    space.free_list_mut().clear();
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

    rt::object!(vector<Ptr<BasePage>, allocator<Ptr<BasePage>>>, pages = space.remove_all_pages());
    if pages.empty() {
        return;
    }
    rt::scoped!(CompactionState, compaction_state = CompactionState::new(space, movable_references));
    for page in rt::values(pages.begin_mut().__i, pages.end_mut().__i) {
        page.reset_marked_bytes(0);
        // Large objects do not belong to this arena.
        compact_page(NormalPage::from_mut(page), compaction_state.p(), sticky_bits);
    }
    compaction_state.finish_compacting_space();
    // Sweeping will verify object start bitmap of compacted space.
}

pub unsafe fn update_heap_residency(
    spaces: Ptr<vector<Ptr<NormalPageSpace>, allocator<Ptr<NormalPageSpace>>>>,
) -> usize {
    accumulate_normal_page_space(
        spaces.cbegin(),
        spaces.cend(),
        0,
        |acc: usize, space: Ptr<NormalPageSpace>| -> usize {
            rt::dcheck!(BaseSpace::is_compactable(&*space));
            if space.size() == 0 {
                return acc;
            }
            acc.wrapping_add(space.free_list().size())
        },
    ) as usize
}

impl Compactor {
    pub unsafe fn construct(&self, heap: Ptr<RawHeap>) {
        self.m().heap = heap;
        self.m().compactable_spaces = vector::<Ptr<NormalPageSpace>, allocator<Ptr<NormalPageSpace>>>::new();
        self.m().compaction_worklists = unique_ptr::<CompactionWorklists, default_delete<CompactionWorklists>>::new();
        self.m().is_enabled = false;
        self.m().is_cancelled = false;
        self.m().enable_for_next_gc_for_testing = false;
        for space in rt::each(self.heap.begin().__i, self.heap.end().__i) {
            if !space.is_compactable() {
                continue;
            }
            // DCHECK_EQ(&heap, space->raw_heap());
            self.compactable_spaces.push_back_move(space.get().cast());
        }
    }

    pub unsafe fn should_compact(&self, marking_type: HeapMarkingType, stack_state: EmbedderStackState) -> bool {
        if self.compactable_spaces.empty()
            || (matches!(marking_type, HeapMarkingType::Atomic)
                && matches!(stack_state, EmbedderStackState::MayContainHeapPointers))
        {
            // The following check ensures that tests that want to test compaction are
            // not interrupted by garbage collections that cannot use compaction.
            rt::dcheck!(!self.enable_for_next_gc_for_testing);
            return false;
        }
        if self.enable_for_next_gc_for_testing {
            return true;
        }
        let free_list_size = update_heap_residency(self.compactable_spaces.p());
        free_list_size > FREE_LIST_SIZE_THRESHOLD
    }

    pub unsafe fn initialize_if_should_compact(&self, marking_type: HeapMarkingType, stack_state: EmbedderStackState) {
        rt::dcheck!(!self.is_enabled);
        if !self.should_compact(marking_type, stack_state) {
            return;
        }
        self.compaction_worklists
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_compaction_worklists()).0));
        self.m().is_enabled = true;
        self.m().is_cancelled = false;
    }

    pub unsafe fn cancel_if_should_not_compact(&self, marking_type: HeapMarkingType, stack_state: EmbedderStackState) {
        if !self.is_enabled || self.should_compact(marking_type, stack_state) {
            return;
        }
        self.m().is_cancelled = true;
        self.m().is_enabled = false;
    }

    /// Returns whether spaces need to be processed by the Sweeper after
    /// compaction.
    pub unsafe fn compact_spaces_if_enabled(&self) -> CompactableSpaceHandling {
        if self.is_cancelled && self.compaction_worklists.to_bool() {
            self.compaction_worklists.movable_slots_worklist().clear();
            self.compaction_worklists.reset::<(), (), (), ()>(Ptr::null());
        }
        if !self.is_enabled {
            return CompactableSpaceHandling::Sweep;
        }
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap.heap().stats_collector(), StatsCollectorScopeId::AtomicCompact
        ));
        rt::object!(movable_references = MovableReferences::construct(self.heap.heap()));
        rt::scoped!(
            WorklistLocal<Ptr<Ptr<rt::c_void>>, 256>,
            local = WorklistLocal::new(self.compaction_worklists.movable_slots_worklist())
        );
        let mut slot = Ptr::<Ptr<rt::c_void>>::null();
        while local.pop(slot.p()) {
            movable_references.add_or_filter(slot);
        }
        self.compaction_worklists.reset::<(), (), (), ()>(Ptr::null());
        let sticky_bits = self.heap.heap().sticky_bits();
        for space in rt::values(self.compactable_spaces.begin_mut().__i, self.compactable_spaces.end_mut().__i) {
            compact_space(space, movable_references, sticky_bits);
        }
        self.m().enable_for_next_gc_for_testing = false;
        self.m().is_enabled = false;
        CompactableSpaceHandling::Ignore
    }

    pub unsafe fn enable_for_next_gc_for_testing(&self) {
        rt::dcheck!(self.heap.heap().marker().is_null());
        self.m().enable_for_next_gc_for_testing = true;
    }
}
