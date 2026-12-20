// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/remembered-set.cc, src/heap/cppgc-internal/remembered-set.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__algorithm::copy_if::copy_if_e2eb;
use crate::lib::__iterator::insert_iterator::inserter;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_6c4e,
    __tree_const_iterator_WeakCallbackItem_59bd, __tree_const_iterator_void_ptr_6bc2,
};
use crate::lib::set::{set_HeapObjectHeader_ptr, set_WeakCallbackItem_const_Struct, set_void_ptr};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, FREE_EMPTY_BUCKETS, KEEP_SLOT, SlotCallbackResult};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::marking_state::MutatorMarkingState;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;

pub unsafe fn EraseFromSet(set: *mut set_void_ptr, begin: *mut rt::c_void, end: *mut rt::c_void) {
    // TODO(1029379): The 2 binary walks can be optimized with a custom algorithm.
    let from = set_void_ptr::lower_bound(set, &raw const begin);
    let to = set_void_ptr::lower_bound(set, &raw const end);
    set_void_ptr::erase___tree_const_iterator_void_ptr_6bc2(set, from, to);
}

/// TODO(1029379): Make the implementation functions private functions of
/// OldToNewRememberedSet to avoid parameter passing.
pub unsafe fn InvalidateCompressedRememberedSlots(
    heap: *const HeapBase,
    begin: *mut rt::c_void,
    end: *mut rt::c_void,
    remembered_slots_for_verification: *mut set_void_ptr,
) {
    let page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(heap, begin);
    // The input range must reside within the same page.
    let slot_set = BasePage::slot_set(page);
    if slot_set.is_null() {
        return;
    }
    let buckets_size = BasicSlotSet::<4>::BucketsForSize(BasePage::AllocatedSize(page));
    let page_start = page as usize;
    let ubegin = begin as usize;
    let uend = end as usize;
    BasicSlotSet::<4>::RemoveRange::<
        { BasicSlotSet::<4>::base_kBitsPerBucket_b945e },
        { BasicSlotSet::<4>::base_kBitsPerBucketLog2_ab72a },
    >(
        slot_set as *mut BasicSlotSet<4>,
        ubegin.wrapping_sub(page_start),
        uend.wrapping_sub(page_start),
        buckets_size,
        FREE_EMPTY_BUCKETS,
    );
}

pub unsafe fn InvalidateUncompressedRememberedSlots(
    slots: *mut set_void_ptr,
    begin: *mut rt::c_void,
    end: *mut rt::c_void,
    remembered_slots_for_verification: *mut set_void_ptr,
) {
    EraseFromSet(slots, begin, end);
}

/// Visit remembered set that was recorded in the generational barrier.
pub unsafe fn VisitSlot_0(
    heap: *const HeapBase,
    page: *const BasePage,
    slot: *mut u8,
    marking_state: *mut MutatorMarkingState,
    slots_for_verification: *const set_void_ptr,
) {
    // Slot must always point to a valid, not freed object.
    let slot_header = BasePage::ObjectHeaderFromInnerAddress::<0>(page, slot as *mut rt::c_void);
    // The age checking in the generational barrier is imprecise, since a card
    // may have mixed young/old objects. Check here precisely if the object is
    // old.
    if HeapObjectHeader::IsYoung_0(slot_header) {
        return;
    }
    let value = CompressedPointer::Decompress(*(slot as *mut u32));
    // Slot could be updated to nullptr or kSentinelPointer by the mutator.
    if value == kSentinelPointer.to_void_ptr_void() || value.is_null() {
        return;
    }
    MutatorMarkingState::DynamicallyMarkAddress(marking_state, value as *const u8);
}

pub unsafe fn VisitSlot_1(
    heap: *const HeapBase,
    page: *const BasePage,
    slot: *mut u8,
    marking_state: *mut MutatorMarkingState,
    slots_for_verification: *const set_void_ptr,
) {
    // Slot must always point to a valid, not freed object.
    let slot_header = BasePage::ObjectHeaderFromInnerAddress::<0>(page, slot as *mut rt::c_void);
    // The age checking in the generational barrier is imprecise, since a card
    // may have mixed young/old objects. Check here precisely if the object is
    // old.
    if HeapObjectHeader::IsYoung_0(slot_header) {
        return;
    }
    let value = *(slot as *mut *mut rt::c_void);
    // Slot could be updated to nullptr or kSentinelPointer by the mutator.
    if value == kSentinelPointer.to_void_ptr_void() || value.is_null() {
        return;
    }
    MutatorMarkingState::DynamicallyMarkAddress(marking_state, value as *const u8);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedSlotVisitor {
    pub heap_: *mut HeapBase,
    pub marking_state_: *mut MutatorMarkingState,
    pub current_page_: *mut BasePage,
    pub remembered_slots_for_verification_: *const set_void_ptr,
    pub objects_visited_: usize,
}

impl CompressedSlotVisitor {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        marking_state: *mut MutatorMarkingState,
        slots_for_verification: *const set_void_ptr,
    ) -> Self {
        Self {
            heap_: heap,
            marking_state_: marking_state,
            current_page_: std::ptr::null_mut::<BasePage>(),
            remembered_slots_for_verification_: slots_for_verification,
            objects_visited_: 0,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) -> usize {
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_5f986(
            this as *mut HeapVisitor<Self>,
            HeapBase::raw_heap((*this).heap_),
        );
        (*this).objects_visited_
    }

    #[inline]
    pub unsafe fn VisitCompressedSlot(this: *mut Self, slot: *mut u8) -> SlotCallbackResult {
        VisitSlot_0(
            (*this).heap_,
            (*this).current_page_,
            slot,
            (*this).marking_state_,
            (*this).remembered_slots_for_verification_,
        );
        (*this).objects_visited_ = (*this).objects_visited_.wrapping_add(1);
        KEEP_SLOT
    }

    #[inline]
    pub unsafe fn VisitSlotSet(this: *mut Self, slot_set: *mut SlotSet) {
        if slot_set.is_null() {
            return;
        }
        let page_start = (*this).current_page_ as usize;
        let buckets_size = BasicSlotSet::<4>::BucketsForSize(BasePage::AllocatedSize((*this).current_page_));
        BasicSlotSet::<4>::base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_15735(
            slot_set as *mut BasicSlotSet<4>,
            page_start,
            0,
            buckets_size,
            CompressedSlotVisitor_VisitSlotSet_Lambda { this_: this },
            FREE_EMPTY_BUCKETS,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedSlotVisitor_VisitSlotSet_Lambda {
    pub this_: *mut CompressedSlotVisitor,
}

impl CompressedSlotVisitor_VisitSlotSet_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        CompressedSlotVisitor::VisitCompressedSlot((*this).this_, slot as *mut u8)
    }
}

impl CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        (*this).current_page_ = page as *mut BasePage;
        Self::VisitSlotSet(this, BasePage::slot_set(page as *const BasePage));
        true
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        (*this).current_page_ = page as *mut BasePage;
        Self::VisitSlotSet(this, BasePage::slot_set(page as *const BasePage));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotRemover {
    pub heap_: *mut HeapBase,
}

impl SlotRemover {
    #[inline]
    pub unsafe fn new(heap: *mut HeapBase) -> Self { Self { heap_: heap } }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_27aaa(
            this as *mut HeapVisitor<Self>,
            HeapBase::raw_heap((*this).heap_),
        );
    }

    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        BasePage::ResetSlotSet(page as *mut BasePage);
        true
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        BasePage::ResetSlotSet(page as *mut BasePage);
        true
    }
}

/// Visit remembered set that was recorded in the generational barrier.
pub unsafe fn VisitRememberedSlots(
    heap: *mut HeapBase,
    mutator_marking_state: *mut MutatorMarkingState,
    remembered_uncompressed_slots: *const set_void_ptr,
    remembered_slots_for_verification: *const set_void_ptr,
) {
    let mut objects_visited: usize = 0;
    let mut slot_visitor = CompressedSlotVisitor::new(heap, mutator_marking_state, remembered_slots_for_verification);
    let v_1 = CompressedSlotVisitor::Run(&raw mut slot_visitor);
    objects_visited = objects_visited.wrapping_add(v_1);
    let mut begin_1 = set_void_ptr::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
        remembered_uncompressed_slots,
    );
    let end_1 = set_void_ptr::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
        remembered_uncompressed_slots,
    );
    while __Cr_op_ne_T_T_76893::<*mut rt::c_void, __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
        begin_1, end_1,
    ) {
        let uncompressed_slot = *__tree_const_iterator_void_ptr_6bc2::__Cr_op_deref_const_5e1ef(&raw const begin_1);
        let page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(heap, uncompressed_slot);
        VisitSlot_1(heap, page, uncompressed_slot as *mut u8, mutator_marking_state, remembered_slots_for_verification);
        objects_visited = objects_visited.wrapping_add(1);
        __tree_const_iterator_void_ptr_6bc2::op_inc(&raw mut begin_1);
    }
}

/// Visits source objects that were recorded in the generational barrier for
/// slots.
pub unsafe fn VisitRememberedSourceObjects(
    remembered_source_objects: *const set_HeapObjectHeader_ptr,
    visitor: *mut Visitor,
) {
    let mut begin_1 = set_HeapObjectHeader_ptr::__Cr_begin_const_c3da7::<
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(remembered_source_objects);
    let end_1 = set_HeapObjectHeader_ptr::__Cr_end_const_3a711::<
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(remembered_source_objects);
    while __Cr_op_ne_T_T_76893::<
        *mut HeapObjectHeader,
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(begin_1, end_1)
    {
        'next: {
            let source_hoh = *__tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            // The age checking in the generational barrier is imprecise, since a card
            // may have mixed young/old objects. Check here precisely if the object is
            // old.
            if HeapObjectHeader::IsYoung_0(source_hoh) {
                break 'next;
            }
            let trace_callback =
                (*GlobalGCInfoTable::GCInfoFromIndex(HeapObjectHeader::GetGCInfoIndex_0(source_hoh))).trace;
            // Process eagerly to avoid reaccounting.
            rt::known(trace_callback)(visitor, HeapObjectHeader::ObjectStart(source_hoh) as *const rt::c_void);
        }
        __tree_const_iterator_6c4e::op_inc(&raw mut begin_1);
    }
}

/// Revisit in-construction objects from previous GCs. We must do it to make
/// sure that we don't miss any initializing pointer writes if a previous GC
/// happened while an object was in-construction.
pub unsafe fn RevisitInConstructionObjects(
    remembered_in_construction_objects: *mut set_HeapObjectHeader_ptr,
    visitor: *mut Visitor,
    conservative_visitor: *mut ConservativeTracingVisitor,
) {
    let mut begin_1 = set_HeapObjectHeader_ptr::__Cr_begin_23251::<
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(remembered_in_construction_objects);
    let end_1 = set_HeapObjectHeader_ptr::__Cr_end_f4c17::<
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(remembered_in_construction_objects);
    while __Cr_op_ne_T_T_76893::<
        *mut HeapObjectHeader,
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(begin_1, end_1)
    {
        let hoh = *__tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const begin_1);
        // The object must be marked on previous GC.
        if HeapObjectHeader::IsInConstruction_0(hoh) {
            ConservativeTracingVisitor::TraceConservatively(conservative_visitor, hoh);
        } else {
            // If the object is fully constructed, trace precisely.
            let trace_callback = (*GlobalGCInfoTable::GCInfoFromIndex(HeapObjectHeader::GetGCInfoIndex_0(hoh))).trace;
            rt::known(trace_callback)(visitor, HeapObjectHeader::ObjectStart(hoh) as *const rt::c_void);
        }
        __tree_const_iterator_6c4e::op_inc(&raw mut begin_1);
    }
}

impl OldToNewRememberedSet {
    pub unsafe fn AddSlot(this: *mut Self, slot: *mut rt::c_void) {
        let source_page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea((*this).heap_, slot);
        let slot_set = BasePage::GetOrAllocateSlotSet(source_page);
        let slot_offset = (slot as usize).wrapping_sub(source_page as usize);
        BasicSlotSet::<4>::Insert_1(slot_set as *mut BasicSlotSet<4>, slot_offset);
    }

    pub unsafe fn AddUncompressedSlot(this: *mut Self, uncompressed_slot: *mut rt::c_void) {
        set_void_ptr::__Cr_insert_T_986d1(
            &raw mut (*this).remembered_uncompressed_slots_,
            &raw const uncompressed_slot,
        );
    }

    pub unsafe fn AddSourceObject(this: *mut Self, hoh: *mut HeapObjectHeader) {
        set_HeapObjectHeader_ptr::__Cr_insert_T_c100b(&raw mut (*this).remembered_source_objects_, &mut { hoh });
    }

    pub unsafe fn AddWeakCallback(this: *mut Self, item: MarkingWorklists_WeakCallbackItem) {
        // TODO(1029379): WeakCallbacks are also executed for weak collections.
        // Consider splitting weak-callbacks in custom weak callbacks and ones for
        // collections.
        set_WeakCallbackItem_const_Struct::insert_WeakCallbackItem_ref(
            &raw mut (*this).remembered_weak_callbacks_,
            &raw const item,
        );
    }

    /// Remembers an in-construction object to be retraced on the next minor GC.
    pub unsafe fn AddInConstructionObjectToBeRetraced(this: *mut Self, hoh: *mut HeapObjectHeader) {
        set_HeapObjectHeader_ptr::__Cr_insert_T_c100b(
            &raw mut (*this).remembered_in_construction_objects_.current,
            &mut { hoh },
        );
    }

    pub unsafe fn InvalidateRememberedSlotsInRange(this: *mut Self, begin: *mut rt::c_void, end: *mut rt::c_void) {
        InvalidateCompressedRememberedSlots(
            (*this).heap_,
            begin,
            end,
            &raw mut (*this).remembered_slots_for_verification_,
        );
        InvalidateUncompressedRememberedSlots(
            &raw mut (*this).remembered_uncompressed_slots_,
            begin,
            end,
            &raw mut (*this).remembered_slots_for_verification_,
        );
    }

    pub unsafe fn InvalidateRememberedSourceObject(this: *mut Self, header: *mut HeapObjectHeader) {
        set_HeapObjectHeader_ptr::__Cr_erase_T_10817(&raw mut (*this).remembered_source_objects_, &{ header });
    }

    pub unsafe fn Visit(
        this: *mut Self,
        visitor: *mut Visitor,
        conservative_visitor: *mut ConservativeTracingVisitor,
        marking_state: *mut MutatorMarkingState,
    ) {
        VisitRememberedSlots(
            (*this).heap_,
            marking_state,
            &raw const (*this).remembered_uncompressed_slots_,
            &raw const (*this).remembered_slots_for_verification_,
        );
        VisitRememberedSourceObjects(&raw const (*this).remembered_source_objects_, visitor);
        RevisitInConstructionObjects(
            &raw mut (*this).remembered_in_construction_objects_.previous,
            visitor,
            conservative_visitor,
        );
    }

    pub unsafe fn ExecuteCustomCallbacks(this: *mut Self, broker: LivenessBroker) {
        let mut begin_1 = set_WeakCallbackItem_const_Struct::__Cr_begin_23251::<
            __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>,
        >(&raw mut (*this).remembered_weak_callbacks_);
        let end_1 = set_WeakCallbackItem_const_Struct::__Cr_end_f4c17::<
            __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>,
        >(&raw mut (*this).remembered_weak_callbacks_);
        while __Cr_op_ne_T_T_76893::<
            MarkingWorklists_WeakCallbackItem,
            __Cr___tree_node_c55ed<MarkingWorklists_WeakCallbackItem, MarkingWorklists_WeakCallbackItem>,
        >(begin_1, end_1)
        {
            let callback = __tree_const_iterator_WeakCallbackItem_59bd::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            rt::known((*callback).callback)(&raw const broker, (*callback).parameter);
            __tree_const_iterator_WeakCallbackItem_59bd::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ReleaseCustomCallbacks(this: *mut Self) {
        set_WeakCallbackItem_const_Struct::__Cr_clear_097b9(&raw mut (*this).remembered_weak_callbacks_);
    }

    pub unsafe fn Reset(this: *mut Self) {
        let mut slot_remover = SlotRemover::new((*this).heap_);
        SlotRemover::Run(&raw mut slot_remover);
        set_void_ptr::__Cr_clear_097b9(&raw mut (*this).remembered_uncompressed_slots_);
        set_HeapObjectHeader_ptr::__Cr_clear_097b9(&raw mut (*this).remembered_source_objects_);
        OldToNewRememberedSet_RememberedInConstructionObjects::Reset(
            &raw mut (*this).remembered_in_construction_objects_,
        );
        // Custom weak callbacks is alive across GCs.
    }

    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        // TODO(1029379): Add visitor to check if empty.
        set_void_ptr::__Cr_empty_const_bcfa1(&raw const (*this).remembered_uncompressed_slots_)
            && set_HeapObjectHeader_ptr::__Cr_empty_const_bcfa1(&raw const (*this).remembered_source_objects_)
            && set_WeakCallbackItem_const_Struct::__Cr_empty_const_bcfa1(&raw const (*this).remembered_weak_callbacks_)
    }
}

impl OldToNewRememberedSet_RememberedInConstructionObjects {
    pub unsafe fn Reset(this: *mut Self) {
        // Make sure to keep the still-in-construction objects in the remembered set,
        // as otherwise, being marked, the marker won't be able to observe them.
        copy_if_e2eb(
            set_HeapObjectHeader_ptr::__Cr_begin_23251::<
                __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(&raw mut (*this).previous),
            set_HeapObjectHeader_ptr::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(&raw mut (*this).previous),
            inserter::<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e>(
                &raw mut (*this).current,
                set_HeapObjectHeader_ptr::__Cr_begin_23251::<
                    __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                >(&raw mut (*this).current),
            ),
            OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda { _empty: 0 },
        );
        set_HeapObjectHeader_ptr::__Cr_op_assign_T_15021(&raw mut (*this).previous, &raw mut (*this).current);
        set_HeapObjectHeader_ptr::__Cr_clear_097b9(&raw mut (*this).current);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda {
    pub _empty: u8,
}

impl OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, h: *const HeapObjectHeader) -> bool {
        HeapObjectHeader::IsInConstruction_0(h)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet {
    pub _empty: u8,
}

/// OldToNewRememberedSet represents a per-heap set of old-to-new references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSet {
    pub heap_: *mut HeapBase,
    pub remembered_source_objects_: set_HeapObjectHeader_ptr,
    pub remembered_weak_callbacks_: set_WeakCallbackItem_const_Struct,
    /// Compressed slots are stored in slot-sets (per-page two-level bitmaps),
    /// whereas uncompressed are stored in std::set.
    pub remembered_uncompressed_slots_: set_void_ptr,
    pub remembered_slots_for_verification_: set_void_ptr,
    pub remembered_in_construction_objects_: OldToNewRememberedSet_RememberedInConstructionObjects,
}

impl OldToNewRememberedSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        OldToNewRememberedSet_RememberedInConstructionObjects::dtor(
            &raw mut (*this).remembered_in_construction_objects_,
        );
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).remembered_slots_for_verification_);
        set_void_ptr::__Cr_dtor_573f9(&raw mut (*this).remembered_uncompressed_slots_);
        set_WeakCallbackItem_const_Struct::__Cr_dtor_573f9(&raw mut (*this).remembered_weak_callbacks_);
        set_HeapObjectHeader_ptr::__Cr_dtor_573f9(&raw mut (*this).remembered_source_objects_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap_ = heap;
        set_HeapObjectHeader_ptr::ctor(&raw mut (*this).remembered_source_objects_);
        set_WeakCallbackItem_const_Struct::ctor_Struct_ref(
            &raw mut (*this).remembered_weak_callbacks_,
            Self::compare_parameter,
        );
        set_void_ptr::ctor(&raw mut (*this).remembered_uncompressed_slots_);
        set_void_ptr::ctor(&raw mut (*this).remembered_slots_for_verification_);
        OldToNewRememberedSet_RememberedInConstructionObjects::ctor(
            &raw mut (*this).remembered_in_construction_objects_,
        );
    }
}

/// The class keeps track of inconstruction objects that should be revisited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSet_RememberedInConstructionObjects {
    pub previous: set_HeapObjectHeader_ptr,
    pub current: set_HeapObjectHeader_ptr,
}

impl OldToNewRememberedSet_RememberedInConstructionObjects {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_HeapObjectHeader_ptr::ctor(&raw mut (*this).previous);
        set_HeapObjectHeader_ptr::ctor(&raw mut (*this).current);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_HeapObjectHeader_ptr::__Cr_dtor_573f9(&raw mut (*this).current);
        set_HeapObjectHeader_ptr::__Cr_dtor_573f9(&raw mut (*this).previous);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldToNewRememberedSet_Struct {
    pub _empty: u8,
}

impl OldToNewRememberedSet_Struct {
    #[inline]
    pub unsafe fn call(self, lhs: MarkingWorklists_WeakCallbackItem, rhs: MarkingWorklists_WeakCallbackItem) -> bool {
        lhs.parameter < rhs.parameter
    }
}

impl OldToNewRememberedSet {
    pub const compare_parameter: OldToNewRememberedSet_Struct = OldToNewRememberedSet_Struct { _empty: 0 };
}
