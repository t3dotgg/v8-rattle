// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/remembered-set.cc, src/heap/cppgc-internal/remembered-set.h

use std::ptr;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::copy_if;
use crate::lib::iterator::inserter;
use crate::lib::memory::allocator;
use crate::lib::set::{SetHeapObjectHeader, SetVoid, SetWeakCallbackItem};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::src::base::small_map::Call;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::{HeapVisitor, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::marking_state::MutatorMarkingState;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet {
    pub _empty: u8,
}

/// OldToNewRememberedSet represents a per-heap set of old-to-new references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSet {
    pub heap: *mut HeapBase,
    pub remembered_source_objects: SetHeapObjectHeader,
    pub remembered_weak_callbacks: SetWeakCallbackItem,
    /// Compressed slots are stored in slot-sets (per-page two-level bitmaps),
    /// whereas uncompressed are stored in std::set.
    pub remembered_uncompressed_slots: SetVoid,
    pub remembered_slots_for_verification: SetVoid,
    pub remembered_in_construction_objects: RememberedInConstructionObjects,
}

impl OldToNewRememberedSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RememberedInConstructionObjects::destroy(&raw mut (*this).remembered_in_construction_objects);
        SetVoid::destroy(&raw mut (*this).remembered_slots_for_verification);
        SetVoid::destroy(&raw mut (*this).remembered_uncompressed_slots);
        SetWeakCallbackItem::destroy(&raw mut (*this).remembered_weak_callbacks);
        SetHeapObjectHeader::destroy(&raw mut (*this).remembered_source_objects);
    }
}

/// The class keeps track of inconstruction objects that should be revisited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedInConstructionObjects {
    pub previous: SetHeapObjectHeader,
    pub current: SetHeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSetStruct {
    pub _empty: u8,
}

impl OldToNewRememberedSetStruct {
    #[inline]
    pub unsafe fn call(self, lhs: WeakCallbackItem, rhs: WeakCallbackItem) -> bool { lhs.parameter < rhs.parameter }
}

impl OldToNewRememberedSet {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap = heap;
        SetHeapObjectHeader::construct(&raw mut (*this).remembered_source_objects);
        SetWeakCallbackItem::construct_with_comp(&raw mut (*this).remembered_weak_callbacks, Self::COMPARE_PARAMETER);
        SetVoid::construct(&raw mut (*this).remembered_uncompressed_slots);
        SetVoid::construct(&raw mut (*this).remembered_slots_for_verification);
        RememberedInConstructionObjects::construct(&raw mut (*this).remembered_in_construction_objects);
    }
}

impl RememberedInConstructionObjects {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SetHeapObjectHeader::construct(&raw mut (*this).previous);
        SetHeapObjectHeader::construct(&raw mut (*this).current);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetHeapObjectHeader::destroy(&raw mut (*this).current);
        SetHeapObjectHeader::destroy(&raw mut (*this).previous);
    }
}

impl OldToNewRememberedSet {
    pub const COMPARE_PARAMETER: OldToNewRememberedSetStruct = OldToNewRememberedSetStruct { _empty: 0 };
}

rt::forward!(OldToNewRememberedSetStruct as Call<WeakCallbackItem, WeakCallbackItem>: call(this: Self, lhs: WeakCallbackItem, rhs: WeakCallbackItem) -> bool = Self::call);

pub unsafe fn erase_from_set(set: *mut SetVoid, begin: *mut rt::c_void, end: *mut rt::c_void) {
    // TODO(1029379): The 2 binary walks can be optimized with a custom algorithm.
    let from = SetVoid::lower_bound(set, &raw const begin);
    let to = SetVoid::lower_bound(set, &raw const end);
    SetVoid::erase_void(set, from, to);
}

/// TODO(1029379): Make the implementation functions private functions of
/// OldToNewRememberedSet to avoid parameter passing.
pub unsafe fn invalidate_compressed_remembered_slots(
    heap: *const HeapBase,
    begin: *mut rt::c_void,
    end: *mut rt::c_void,
    remembered_slots_for_verification: *mut SetVoid,
) {
    rt::dcheck!(begin < end);
    let page = BasePage::from_inner_address_mut(heap, begin);
    rt::dcheck!(!page.is_null());
    // The input range must reside within the same page.
    rt::dcheck!(page == BasePage::from_inner_address_mut(heap, (end as usize).wrapping_sub(1) as *mut rt::c_void));
    let slot_set = BasePage::slot_set(page);
    if slot_set.is_null() {
        return;
    }
    let buckets_size = BasicSlotSet::<4>::buckets_for_size(BasePage::allocated_size(page));
    let page_start = page as usize;
    let ubegin = begin as usize;
    let uend = end as usize;
    BasicSlotSet::remove_range::<{ BasicSlotSet::<4>::BITS_PER_BUCKET }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
        slot_set as *mut BasicSlotSet<4>,
        ubegin.wrapping_sub(page_start),
        uend.wrapping_sub(page_start),
        buckets_size,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
}

pub unsafe fn invalidate_uncompressed_remembered_slots(
    slots: *mut SetVoid,
    begin: *mut rt::c_void,
    end: *mut rt::c_void,
    remembered_slots_for_verification: *mut SetVoid,
) {
    erase_from_set(slots, begin, end);
}

/// Visit remembered set that was recorded in the generational barrier.
pub unsafe fn visit_slot_compressed(
    heap: *const HeapBase,
    page: *const BasePage,
    slot: *mut u8,
    marking_state: *mut MutatorMarkingState,
    slots_for_verification: *const SetVoid,
) {
    // Slot must always point to a valid, not freed object.
    let slot_header = BasePage::object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(
        page,
        slot as *mut rt::c_void,
    );
    // The age checking in the generational barrier is imprecise, since a card
    // may have mixed young/old objects. Check here precisely if the object is
    // old.
    if HeapObjectHeader::is_young(slot_header) {
        return;
    }
    let value = CompressedPointer::decompress(*(slot as *mut u32));
    // Slot could be updated to nullptr or SENTINEL_POINTER by the mutator.
    if value == SENTINEL_POINTER.to_ptr::<rt::c_void>() || value.is_null() {
        return;
    }
    MutatorMarkingState::dynamically_mark_address(marking_state, value as *const u8);
}

pub unsafe fn visit_slot_uncompressed(
    heap: *const HeapBase,
    page: *const BasePage,
    slot: *mut u8,
    marking_state: *mut MutatorMarkingState,
    slots_for_verification: *const SetVoid,
) {
    // Slot must always point to a valid, not freed object.
    let slot_header = BasePage::object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(
        page,
        slot as *mut rt::c_void,
    );
    // The age checking in the generational barrier is imprecise, since a card
    // may have mixed young/old objects. Check here precisely if the object is
    // old.
    if HeapObjectHeader::is_young(slot_header) {
        return;
    }
    let value = *(slot as *mut *mut rt::c_void);
    // Slot could be updated to nullptr or SENTINEL_POINTER by the mutator.
    if value == SENTINEL_POINTER.to_ptr::<rt::c_void>() || value.is_null() {
        return;
    }
    MutatorMarkingState::dynamically_mark_address(marking_state, value as *const u8);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedSlotVisitor {
    pub heap: *mut HeapBase,
    pub marking_state: *mut MutatorMarkingState,
    pub current_page: *mut BasePage,
    pub remembered_slots_for_verification: *const SetVoid,
    pub objects_visited: usize,
}

impl CompressedSlotVisitor {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        marking_state: *mut MutatorMarkingState,
        slots_for_verification: *const SetVoid,
    ) -> Self {
        Self {
            heap,
            marking_state,
            current_page: ptr::null_mut(),
            remembered_slots_for_verification: slots_for_verification,
            objects_visited: 0,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) -> usize {
        HeapVisitor::traverse(this as *mut HeapVisitor<Self>, HeapBase::raw_heap_mut((*this).heap));
        (*this).objects_visited
    }

    #[inline]
    pub unsafe fn visit_compressed_slot(this: *mut Self, slot: *mut u8) -> SlotCallbackResult {
        rt::dcheck!(!(*this).current_page.is_null());
        visit_slot_compressed(
            (*this).heap,
            (*this).current_page,
            slot,
            (*this).marking_state,
            (*this).remembered_slots_for_verification,
        );
        (*this).objects_visited = (*this).objects_visited.wrapping_add(1);
        SlotCallbackResult::KEEP_SLOT
    }

    #[inline]
    pub unsafe fn visit_slot_set(this: *mut Self, slot_set: *mut SlotSet) {
        rt::dcheck!(!(*this).current_page.is_null());
        if slot_set.is_null() {
            return;
        }
        let page_start = (*this).current_page as usize;
        let buckets_size = BasicSlotSet::<4>::buckets_for_size(BasePage::allocated_size((*this).current_page));
        BasicSlotSet::iterate::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            slot_set as *mut BasicSlotSet<4>,
            page_start,
            0,
            buckets_size,
            move |slot: usize| Self::visit_compressed_slot(this, slot as *mut u8),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
    }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        (*this).current_page = page as *mut BasePage;
        Self::visit_slot_set(this, BasePage::slot_set(page as *const BasePage));
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        (*this).current_page = page as *mut BasePage;
        Self::visit_slot_set(this, BasePage::slot_set(page as *const BasePage));
        true
    }
}

rt::forward!(CompressedSlotVisitor as VisitNormalPage: visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool = Self::visit_normal_page);
rt::forward!(CompressedSlotVisitor as VisitLargePage: visit_large_page(this: *mut Self, page: *mut LargePage) -> bool = Self::visit_large_page);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotRemover {
    pub heap: *mut HeapBase,
}

impl SlotRemover {
    #[inline]
    pub unsafe fn new(heap: *mut HeapBase) -> Self { Self { heap } }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        HeapVisitor::traverse(this as *mut HeapVisitor<Self>, HeapBase::raw_heap_mut((*this).heap));
    }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        BasePage::reset_slot_set(page as *mut BasePage);
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        BasePage::reset_slot_set(page as *mut BasePage);
        true
    }
}

rt::forward!(SlotRemover as VisitNormalPage: visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool = Self::visit_normal_page);
rt::forward!(SlotRemover as VisitLargePage: visit_large_page(this: *mut Self, page: *mut LargePage) -> bool = Self::visit_large_page);

/// Visit remembered set that was recorded in the generational barrier.
pub unsafe fn visit_remembered_slots(
    heap: *mut HeapBase,
    mutator_marking_state: *mut MutatorMarkingState,
    remembered_uncompressed_slots: *const SetVoid,
    remembered_slots_for_verification: *const SetVoid,
) {
    let mut objects_visited: usize = 0;
    let mut slot_visitor = CompressedSlotVisitor::new(heap, mutator_marking_state, remembered_slots_for_verification);
    let v = CompressedSlotVisitor::run(&raw mut slot_visitor);
    objects_visited = objects_visited.wrapping_add(v);
    let mut begin = SetVoid::begin(remembered_uncompressed_slots);
    let end = SetVoid::end(remembered_uncompressed_slots);
    while ne_tree_const_iterator(begin, end) {
        let uncompressed_slot = *__tree_const_iterator::deref::<*mut rt::c_void>(&raw const begin);
        let page = BasePage::from_inner_address_mut(heap, uncompressed_slot);
        rt::dcheck!(!page.is_null());
        visit_slot_uncompressed(
            heap,
            page,
            uncompressed_slot as *mut u8,
            mutator_marking_state,
            remembered_slots_for_verification,
        );
        objects_visited = objects_visited.wrapping_add(1);
        __tree_const_iterator::inc(&raw mut begin);
    }
    // DCHECK_EQ(remembered_slots_for_verification.size(), objects_visited);
}

/// Visits source objects that were recorded in the generational barrier for
/// slots.
pub unsafe fn visit_remembered_source_objects(
    remembered_source_objects: *const SetHeapObjectHeader,
    visitor: *mut Visitor,
) {
    let mut begin = SetHeapObjectHeader::begin(remembered_source_objects);
    let end = SetHeapObjectHeader::end(remembered_source_objects);
    while ne_tree_const_iterator(begin, end) {
        'next: {
            let source_hoh = *__tree_const_iterator::deref::<*mut HeapObjectHeader>(&raw const begin);
            rt::dcheck!(!source_hoh.is_null());
            // The age checking in the generational barrier is imprecise, since a card
            // may have mixed young/old objects. Check here precisely if the object is
            // old.
            if HeapObjectHeader::is_young(source_hoh) {
                break 'next;
            }
            let trace_callback = (*GlobalGCInfoTable::gc_info_from_index(HeapObjectHeader::get_gc_info_index::<
                { AccessMode::NonAtomic as u8 },
            >(source_hoh)))
            .trace;
            // Process eagerly to avoid reaccounting.
            rt::known(trace_callback)(visitor, HeapObjectHeader::object_start(source_hoh) as *const rt::c_void);
        }
        __tree_const_iterator::inc(&raw mut begin);
    }
}

/// Revisit in-construction objects from previous GCs. We must do it to make
/// sure that we don't miss any initializing pointer writes if a previous GC
/// happened while an object was in-construction.
pub unsafe fn revisit_in_construction_objects(
    remembered_in_construction_objects: *mut SetHeapObjectHeader,
    visitor: *mut Visitor,
    conservative_visitor: *mut ConservativeTracingVisitor,
) {
    let mut begin = SetHeapObjectHeader::begin_mut(remembered_in_construction_objects);
    let end = SetHeapObjectHeader::end_mut(remembered_in_construction_objects);
    while ne_tree_const_iterator(begin, end) {
        let hoh = *__tree_const_iterator::deref::<*mut HeapObjectHeader>(&raw const begin);
        rt::dcheck!(!hoh.is_null());
        // The object must be marked on previous GC.
        // DCHECK(hoh->IsMarked());
        if HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(hoh) {
            ConservativeTracingVisitor::trace_conservatively(conservative_visitor, hoh);
        } else {
            // If the object is fully constructed, trace precisely.
            let trace_callback = (*GlobalGCInfoTable::gc_info_from_index(HeapObjectHeader::get_gc_info_index::<
                { AccessMode::NonAtomic as u8 },
            >(hoh)))
            .trace;
            rt::known(trace_callback)(visitor, HeapObjectHeader::object_start(hoh) as *const rt::c_void);
        }
        __tree_const_iterator::inc(&raw mut begin);
    }
}

impl OldToNewRememberedSet {
    pub unsafe fn add_slot(this: *mut Self, slot: *mut rt::c_void) {
        // DCHECK(heap.generational_gc_supported());
        let source_page = BasePage::from_inner_address_mut((*this).heap, slot);
        rt::dcheck!(!source_page.is_null());
        let slot_set = BasePage::get_or_allocate_slot_set(source_page);
        let slot_offset = (slot as usize).wrapping_sub(source_page as usize);
        BasicSlotSet::<4>::insert_non_atomic(slot_set as *mut BasicSlotSet<4>, slot_offset);
    }

    pub unsafe fn add_uncompressed_slot(this: *mut Self, uncompressed_slot: *mut rt::c_void) {
        // DCHECK(heap.generational_gc_supported());
        SetVoid::insert_copy_3(&raw mut (*this).remembered_uncompressed_slots, &raw const uncompressed_slot);
    }

    pub unsafe fn add_source_object(this: *mut Self, hoh: *mut HeapObjectHeader) {
        // DCHECK(heap.generational_gc_supported());
        SetHeapObjectHeader::insert_move(&raw mut (*this).remembered_source_objects, &mut { hoh });
    }

    pub unsafe fn add_weak_callback(this: *mut Self, item: WeakCallbackItem) {
        // DCHECK(heap.generational_gc_supported());
        // TODO(1029379): weak_callbacks are also executed for weak collections.
        // Consider splitting weak-callbacks in custom weak callbacks and ones for
        // collections.
        SetWeakCallbackItem::insert_copy_3(&raw mut (*this).remembered_weak_callbacks, &raw const item);
    }

    /// Remembers an in-construction object to be retraced on the next minor GC.
    pub unsafe fn add_in_construction_object_to_be_retraced(this: *mut Self, hoh: *mut HeapObjectHeader) {
        // DCHECK(heap.generational_gc_supported());
        SetHeapObjectHeader::insert_move(&raw mut (*this).remembered_in_construction_objects.current, &mut { hoh });
    }

    pub unsafe fn invalidate_remembered_slots_in_range(this: *mut Self, begin: *mut rt::c_void, end: *mut rt::c_void) {
        // DCHECK(heap.generational_gc_supported());
        invalidate_compressed_remembered_slots(
            (*this).heap,
            begin,
            end,
            &raw mut (*this).remembered_slots_for_verification,
        );
        invalidate_uncompressed_remembered_slots(
            &raw mut (*this).remembered_uncompressed_slots,
            begin,
            end,
            &raw mut (*this).remembered_slots_for_verification,
        );
    }

    pub unsafe fn invalidate_remembered_source_object(this: *mut Self, header: *mut HeapObjectHeader) {
        // DCHECK(heap.generational_gc_supported());
        SetHeapObjectHeader::erase_value::<
            __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            allocator<__tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
        >(&raw mut (*this).remembered_source_objects, &{ header });
    }

    pub unsafe fn visit(
        this: *mut Self,
        visitor: *mut Visitor,
        conservative_visitor: *mut ConservativeTracingVisitor,
        marking_state: *mut MutatorMarkingState,
    ) {
        // DCHECK(heap.generational_gc_supported());
        visit_remembered_slots(
            (*this).heap,
            marking_state,
            &raw const (*this).remembered_uncompressed_slots,
            &raw const (*this).remembered_slots_for_verification,
        );
        visit_remembered_source_objects(&raw const (*this).remembered_source_objects, visitor);
        revisit_in_construction_objects(
            &raw mut (*this).remembered_in_construction_objects.previous,
            visitor,
            conservative_visitor,
        );
    }

    pub unsafe fn execute_custom_callbacks(this: *mut Self, broker: LivenessBroker) {
        // DCHECK(heap.generational_gc_supported());
        let mut begin = SetWeakCallbackItem::begin_mut(&raw mut (*this).remembered_weak_callbacks);
        let end = SetWeakCallbackItem::end_mut(&raw mut (*this).remembered_weak_callbacks);
        while ne_tree_const_iterator(begin, end) {
            let callback = __tree_const_iterator::deref::<WeakCallbackItem>(&raw const begin);
            rt::known((*callback).callback)(&raw const broker, (*callback).parameter);
            __tree_const_iterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn release_custom_callbacks(this: *mut Self) {
        // DCHECK(heap.generational_gc_supported());
        SetWeakCallbackItem::clear_2(&raw mut (*this).remembered_weak_callbacks);
    }

    pub unsafe fn reset(this: *mut Self) {
        // DCHECK(heap.generational_gc_supported());
        let mut slot_remover = SlotRemover::new((*this).heap);
        SlotRemover::run(&raw mut slot_remover);
        SetVoid::clear_2(&raw mut (*this).remembered_uncompressed_slots);
        SetHeapObjectHeader::clear_2(&raw mut (*this).remembered_source_objects);
        RememberedInConstructionObjects::reset(&raw mut (*this).remembered_in_construction_objects);
        // Custom weak callbacks is alive across GCs.
    }

    pub unsafe fn is_empty(this: *const Self) -> bool {
        // TODO(1029379): Add visitor to check if empty.
        SetVoid::empty(&raw const (*this).remembered_uncompressed_slots)
            && SetHeapObjectHeader::empty(&raw const (*this).remembered_source_objects)
            && SetWeakCallbackItem::empty(&raw const (*this).remembered_weak_callbacks)
    }
}

impl RememberedInConstructionObjects {
    pub unsafe fn reset(this: *mut Self) {
        // Make sure to keep the still-in-construction objects in the remembered set,
        // as otherwise, being marked, the marker won't be able to observe them.
        copy_if(
            SetHeapObjectHeader::begin_mut(&raw mut (*this).previous),
            SetHeapObjectHeader::end_mut(&raw mut (*this).previous),
            inserter(&raw mut (*this).current, SetHeapObjectHeader::begin_mut(&raw mut (*this).current)),
            |h: *const HeapObjectHeader| HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(h),
        );
        SetHeapObjectHeader::assign_move(&raw mut (*this).previous, &raw mut (*this).current);
        SetHeapObjectHeader::clear_2(&raw mut (*this).current);
    }
}
