// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/remembered-set.cc, src/heap/cppgc-internal/remembered-set.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::copy_if;
use crate::lib::iterator::inserter;
use crate::lib::set::{SetHeapObjectHeader, SetVoid, SetWeakCallbackItem};
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::marking_state::MutatorMarkingState;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet {
    pub _empty: u8,
}

rt::derives!(SlotSet as BasicSlotSet<4>);

/// OldToNewRememberedSet represents a per-heap set of old-to-new references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSet {
    pub heap: Ptr<HeapBase>,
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
    pub unsafe fn destroy(&self) {
        self.remembered_in_construction_objects.destroy();
        self.remembered_slots_for_verification.destroy();
        self.remembered_uncompressed_slots.destroy();
        self.remembered_weak_callbacks.destroy();
        self.remembered_source_objects.destroy();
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
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().heap = heap;
        self.remembered_source_objects.construct();
        self.remembered_weak_callbacks.construct_with_comp(Self::COMPARE_PARAMETER);
        self.remembered_uncompressed_slots.construct();
        self.remembered_slots_for_verification.construct();
        self.remembered_in_construction_objects.construct();
    }
}

impl RememberedInConstructionObjects {
    #[inline]
    pub unsafe fn construct(&self) {
        self.previous.construct();
        self.current.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.current.destroy();
        self.previous.destroy();
    }
}

impl OldToNewRememberedSet {
    pub const COMPARE_PARAMETER: OldToNewRememberedSetStruct = OldToNewRememberedSetStruct { _empty: 0 };
}

pub unsafe fn erase_from_set(set: Ptr<SetVoid>, begin: Ptr<rt::c_void>, end: Ptr<rt::c_void>) {
    // TODO(1029379): The 2 binary walks can be optimized with a custom algorithm.
    let from = set.lower_bound(begin.p());
    let to = set.lower_bound(end.p());
    set.erase_void(from, to);
}

/// TODO(1029379): Make the implementation functions private functions of
/// OldToNewRememberedSet to avoid parameter passing.
pub unsafe fn invalidate_compressed_remembered_slots(
    heap: Ptr<HeapBase>,
    begin: Ptr<rt::c_void>,
    end: Ptr<rt::c_void>,
    remembered_slots_for_verification: Ptr<SetVoid>,
) {
    rt::dcheck!(begin < end);
    let page = BasePage::from_inner_address_mut(heap, begin);
    rt::dcheck!(!page.is_null());
    // The input range must reside within the same page.
    rt::dcheck!(
        page == BasePage::from_inner_address_mut(
            heap,
            Ptr::new((end.raw() as usize).wrapping_sub(1) as *mut rt::c_void)
        )
    );
    let slot_set = page.slot_set();
    if slot_set.is_null() {
        return;
    }
    let buckets_size = BasicSlotSet::<4>::buckets_for_size(page.allocated_size());
    let page_start = page.raw() as usize;
    let ubegin = begin.raw() as usize;
    let uend = end.raw() as usize;
    slot_set.remove_range::<{ BasicSlotSet::<4>::BITS_PER_BUCKET }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
        ubegin.wrapping_sub(page_start),
        uend.wrapping_sub(page_start),
        buckets_size,
        EmptyBucketMode::FREE_EMPTY_BUCKETS,
    );
}

pub unsafe fn invalidate_uncompressed_remembered_slots(
    slots: Ptr<SetVoid>,
    begin: Ptr<rt::c_void>,
    end: Ptr<rt::c_void>,
    remembered_slots_for_verification: Ptr<SetVoid>,
) {
    erase_from_set(slots, begin, end);
}

/// Visit remembered set that was recorded in the generational barrier.
pub unsafe fn visit_slot_compressed(
    heap: Ptr<HeapBase>,
    page: Ptr<BasePage>,
    slot: Ptr<u8>,
    marking_state: Ptr<MutatorMarkingState>,
    slots_for_verification: Ptr<SetVoid>,
) {
    // Slot must always point to a valid, not freed object.
    let slot_header = page.object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(slot.cast());
    // The age checking in the generational barrier is imprecise, since a card
    // may have mixed young/old objects. Check here precisely if the object is
    // old.
    if slot_header.is_young() {
        return;
    }
    let value = CompressedPointer::decompress(*slot.cast::<u32>());
    // Slot could be updated to nullptr or SENTINEL_POINTER by the mutator.
    if value == SENTINEL_POINTER.to_ptr::<rt::c_void>() || value.is_null() {
        return;
    }
    marking_state.dynamically_mark_address(value.cast());
}

pub unsafe fn visit_slot_uncompressed(
    heap: Ptr<HeapBase>,
    page: Ptr<BasePage>,
    slot: Ptr<u8>,
    marking_state: Ptr<MutatorMarkingState>,
    slots_for_verification: Ptr<SetVoid>,
) {
    // Slot must always point to a valid, not freed object.
    let slot_header = page.object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(slot.cast());
    // The age checking in the generational barrier is imprecise, since a card
    // may have mixed young/old objects. Check here precisely if the object is
    // old.
    if slot_header.is_young() {
        return;
    }
    let value = *slot.cast::<Ptr<rt::c_void>>();
    // Slot could be updated to nullptr or SENTINEL_POINTER by the mutator.
    if value == SENTINEL_POINTER.to_ptr::<rt::c_void>() || value.is_null() {
        return;
    }
    marking_state.dynamically_mark_address(value.cast());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedSlotVisitor {
    pub heap: Ptr<HeapBase>,
    pub marking_state: Ptr<MutatorMarkingState>,
    pub current_page: Ptr<BasePage>,
    pub remembered_slots_for_verification: Ptr<SetVoid>,
    pub objects_visited: usize,
}

impl CompressedSlotVisitor {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<HeapBase>,
        marking_state: Ptr<MutatorMarkingState>,
        slots_for_verification: Ptr<SetVoid>,
    ) -> Self {
        Self {
            heap,
            marking_state,
            current_page: Ptr::null(),
            remembered_slots_for_verification: slots_for_verification,
            objects_visited: 0,
        }
    }

    #[inline]
    pub unsafe fn run(&self) -> usize {
        self.traverse(self.heap.raw_heap_mut());
        self.objects_visited
    }

    #[inline]
    pub unsafe fn visit_compressed_slot(&self, slot: Ptr<u8>) -> SlotCallbackResult {
        rt::dcheck!(!self.current_page.is_null());
        visit_slot_compressed(
            self.heap,
            self.current_page,
            slot,
            self.marking_state,
            self.remembered_slots_for_verification,
        );
        self.m().objects_visited = self.objects_visited.wrapping_add(1);
        SlotCallbackResult::KEEP_SLOT
    }

    #[inline]
    pub unsafe fn visit_slot_set(&self, slot_set: Ptr<SlotSet>) {
        rt::dcheck!(!self.current_page.is_null());
        if slot_set.is_null() {
            return;
        }
        let page_start = self.current_page.raw() as usize;
        let buckets_size = BasicSlotSet::<4>::buckets_for_size(self.current_page.allocated_size());
        slot_set.iterate::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            page_start,
            0,
            buckets_size,
            move |slot: usize| self.visit_compressed_slot(Ptr::new(slot as *mut u8)),
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
    }

    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        self.m().current_page = page.cast();
        self.visit_slot_set(page.slot_set());
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        self.m().current_page = page.cast();
        self.visit_slot_set(page.slot_set());
        true
    }
}

rt::derives!(CompressedSlotVisitor as HeapVisitor<CompressedSlotVisitor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotRemover {
    pub heap: Ptr<HeapBase>,
}

impl SlotRemover {
    #[inline]
    pub unsafe fn new(heap: Ptr<HeapBase>) -> Self { Self { heap } }

    #[inline]
    pub unsafe fn run(&self) { self.traverse(self.heap.raw_heap_mut()); }

    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        page.reset_slot_set();
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        page.reset_slot_set();
        true
    }
}

rt::derives!(SlotRemover as HeapVisitor<SlotRemover>);

/// Visit remembered set that was recorded in the generational barrier.
pub unsafe fn visit_remembered_slots(
    heap: Ptr<HeapBase>,
    mutator_marking_state: Ptr<MutatorMarkingState>,
    remembered_uncompressed_slots: Ptr<SetVoid>,
    remembered_slots_for_verification: Ptr<SetVoid>,
) {
    let mut objects_visited: usize = 0;
    let slot_visitor = CompressedSlotVisitor::new(heap, mutator_marking_state, remembered_slots_for_verification);
    let v = slot_visitor.run();
    objects_visited = objects_visited.wrapping_add(v);
    let begin = remembered_uncompressed_slots.begin();
    let end = remembered_uncompressed_slots.end();
    while ne_tree_const_iterator(begin, end) {
        let uncompressed_slot = *begin.deref();
        let page = BasePage::from_inner_address_mut(heap, uncompressed_slot);
        rt::dcheck!(!page.is_null());
        visit_slot_uncompressed(
            heap,
            page,
            uncompressed_slot.cast(),
            mutator_marking_state,
            remembered_slots_for_verification,
        );
        objects_visited = objects_visited.wrapping_add(1);
        begin.inc();
    }
    // DCHECK_EQ(remembered_slots_for_verification.size(), objects_visited);
}

/// Visits source objects that were recorded in the generational barrier for
/// slots.
pub unsafe fn visit_remembered_source_objects(
    remembered_source_objects: Ptr<SetHeapObjectHeader>,
    visitor: Ptr<Visitor>,
) {
    let begin = remembered_source_objects.begin();
    let end = remembered_source_objects.end();
    while ne_tree_const_iterator(begin, end) {
        'next: {
            let source_hoh = *begin.deref();
            rt::dcheck!(!source_hoh.is_null());
            // The age checking in the generational barrier is imprecise, since a card
            // may have mixed young/old objects. Check here precisely if the object is
            // old.
            if source_hoh.is_young() {
                break 'next;
            }
            let trace_callback = GlobalGCInfoTable::gc_info_from_index(
                source_hoh.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(),
            )
            .trace;
            // Process eagerly to avoid reaccounting.
            rt::known(trace_callback)(visitor.raw(), source_hoh.object_start().raw() as *const rt::c_void);
        }
        begin.inc();
    }
}

/// Revisit in-construction objects from previous GCs. We must do it to make
/// sure that we don't miss any initializing pointer writes if a previous GC
/// happened while an object was in-construction.
pub unsafe fn revisit_in_construction_objects(
    remembered_in_construction_objects: Ptr<SetHeapObjectHeader>,
    visitor: Ptr<Visitor>,
    conservative_visitor: Ptr<ConservativeTracingVisitor>,
) {
    let begin = remembered_in_construction_objects.begin_mut();
    let end = remembered_in_construction_objects.end_mut();
    while ne_tree_const_iterator(begin, end) {
        let hoh = *begin.deref();
        rt::dcheck!(!hoh.is_null());
        // The object must be marked on previous GC.
        // DCHECK(hoh->is_marked());
        if hoh.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            conservative_visitor.trace_conservatively(hoh);
        } else {
            // If the object is fully constructed, trace precisely.
            let trace_callback =
                GlobalGCInfoTable::gc_info_from_index(hoh.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()).trace;
            rt::known(trace_callback)(visitor.raw(), hoh.object_start().raw() as *const rt::c_void);
        }
        begin.inc();
    }
}

impl OldToNewRememberedSet {
    pub unsafe fn add_slot(&self, slot: Ptr<rt::c_void>) {
        // DCHECK(heap.generational_gc_supported());
        let source_page = BasePage::from_inner_address_mut(self.heap, slot);
        rt::dcheck!(!source_page.is_null());
        let slot_set = source_page.get_or_allocate_slot_set();
        let slot_offset = (slot.raw() as usize).wrapping_sub(source_page.raw() as usize);
        slot_set.insert::<{ BasicSlotSetAccessMode::NON_ATOMIC as u8 }, 0>(slot_offset);
    }

    pub unsafe fn add_uncompressed_slot(&self, uncompressed_slot: Ptr<rt::c_void>) {
        // DCHECK(heap.generational_gc_supported());
        self.remembered_uncompressed_slots.insert_copy_2(uncompressed_slot.p());
    }

    pub unsafe fn add_source_object(&self, hoh: Ptr<HeapObjectHeader>) {
        // DCHECK(heap.generational_gc_supported());
        self.remembered_source_objects.insert_move(Ptr::to(&mut { hoh }));
    }

    pub unsafe fn add_weak_callback(&self, item: WeakCallbackItem) {
        // DCHECK(heap.generational_gc_supported());
        // TODO(1029379): weak_callbacks are also executed for weak collections.
        // Consider splitting weak-callbacks in custom weak callbacks and ones for
        // collections.
        self.remembered_weak_callbacks.insert_copy_2(item.p());
    }

    /// Remembers an in-construction object to be retraced on the next minor GC.
    pub unsafe fn add_in_construction_object_to_be_retraced(&self, hoh: Ptr<HeapObjectHeader>) {
        // DCHECK(heap.generational_gc_supported());
        self.remembered_in_construction_objects.current.insert_move(Ptr::to(&mut { hoh }));
    }

    pub unsafe fn invalidate_remembered_slots_in_range(&self, begin: Ptr<rt::c_void>, end: Ptr<rt::c_void>) {
        // DCHECK(heap.generational_gc_supported());
        invalidate_compressed_remembered_slots(self.heap, begin, end, self.remembered_slots_for_verification.p());
        invalidate_uncompressed_remembered_slots(
            self.remembered_uncompressed_slots.p(),
            begin,
            end,
            self.remembered_slots_for_verification.p(),
        );
    }

    pub unsafe fn invalidate_remembered_source_object(&self, header: Ptr<HeapObjectHeader>) {
        // DCHECK(heap.generational_gc_supported());
        self.remembered_source_objects
            .erase_value::<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>(Ptr::to(&mut { header }));
    }

    pub unsafe fn visit(
        &self,
        visitor: Ptr<Visitor>,
        conservative_visitor: Ptr<ConservativeTracingVisitor>,
        marking_state: Ptr<MutatorMarkingState>,
    ) {
        // DCHECK(heap.generational_gc_supported());
        visit_remembered_slots(
            self.heap,
            marking_state,
            self.remembered_uncompressed_slots.p(),
            self.remembered_slots_for_verification.p(),
        );
        visit_remembered_source_objects(self.remembered_source_objects.p(), visitor);
        revisit_in_construction_objects(
            self.remembered_in_construction_objects.previous.p(),
            visitor,
            conservative_visitor,
        );
    }

    pub unsafe fn execute_custom_callbacks(&self, broker: LivenessBroker) {
        // DCHECK(heap.generational_gc_supported());
        let begin = self.remembered_weak_callbacks.begin_mut();
        let end = self.remembered_weak_callbacks.end_mut();
        while ne_tree_const_iterator(begin, end) {
            let callback = begin.deref();
            rt::known(callback.callback)(broker.p().raw(), callback.parameter.raw());
            begin.inc();
        }
    }

    pub unsafe fn release_custom_callbacks(&self) {
        // DCHECK(heap.generational_gc_supported());
        self.remembered_weak_callbacks.clear_2();
    }

    pub unsafe fn reset(&self) {
        // DCHECK(heap.generational_gc_supported());
        let slot_remover = SlotRemover::new(self.heap);
        slot_remover.run();
        self.remembered_uncompressed_slots.clear_2();
        self.remembered_source_objects.clear_2();
        self.remembered_in_construction_objects.reset();
        // Custom weak callbacks is alive across GCs.
    }

    pub unsafe fn is_empty(&self) -> bool {
        // TODO(1029379): Add visitor to check if empty.
        self.remembered_uncompressed_slots.empty()
            && self.remembered_source_objects.empty()
            && self.remembered_weak_callbacks.empty()
    }
}

impl RememberedInConstructionObjects {
    pub unsafe fn reset(&self) {
        // Make sure to keep the still-in-construction objects in the remembered set,
        // as otherwise, being marked, the marker won't be able to observe them.
        copy_if(
            self.previous.begin_mut(),
            self.previous.end_mut(),
            inserter(self.current.p(), self.current.begin_mut()),
            |h: Ptr<HeapObjectHeader>| h.is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
        );
        self.previous.assign_move(self.current.p());
        self.current.clear_2();
    }
}
