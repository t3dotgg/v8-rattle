// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/traced-handles-inl.h, src/handles/traced-handles.cc, src/handles/traced-handles.h

use crate::include::v8_embedder_heap::{EmbedderRootsHandler, EmbedderRootsHandler_vtable};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_platform::{JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{
    TracedReference, TracedReferenceHandling, TracedReferenceStoreMode, traced_reference_handling,
    traced_reference_store_mode,
};
use crate::include::v8_value::Value;
use crate::lib::__algorithm::sort::sort_3034;
use crate::lib::__algorithm::upper_bound::upper_bound_0f81;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_ptr_0, atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order, memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__iterator::next::__Cr_next_T_isize_28_0b063;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_1f82b;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Job_65847, __Cr_unique_ptr_Job_f7b25, make_unique_T_712,
    unique_ptr_JobHandle,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, __Cr_make_pair_T_T_525_a8df9, pair,
};
use crate::lib::__vector::vector::{vector_035c, vector_TracedNodeBlock_ptr};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_2d9ed, __Cr_source_location___impl_value_873b4, source_location,
};
use crate::src::base::bit_field::{
    BitField_bool_0_1_u8, BitField_bool_1_1_u8, BitField_bool_2_1_u8, BitField_bool_3_1_u8, BitField_bool_4_1_u8,
    base_kShift_148a0, base_kShift_185f4, base_kShift_26d4c, base_kShift_41d33, base_kShift_e82a8,
};
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, DoublyThreadedList_iterator};
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::common::globals::{
    kGlobalHandleZapValue, kSystemPointerSize, kTracedHandleEagerResetZapValue, kTracedHandleFullGCResetZapValue,
    kTracedHandleMinorGCResetZapValue, kTracedHandleMinorGCWeakResetZapValue, thread_kind,
};
use crate::src::copies::base::logging::CmpLTImpl_usize_u16;
use crate::src::copies::base::platform::memory::AllocateAtLeast_i8;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::v8_flags;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope, GCTracer_Scope_ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::v8::V8;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};

impl TracedNodeBlock {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn AllocateNode(this: *mut Self) -> *mut TracedNode {
        let node = Self::at(this, (*this).first_free_node_);
        (*this).first_free_node_ = TracedNode::next_free(node);
        (*this).used_ = (*this).used_.wrapping_add(1);
        node
    }
}

impl TracedHandles {
    #[inline(always)]
    pub unsafe fn AllocateNode(this: *mut Self) -> pair<*mut TracedNodeBlock, *mut TracedNode> {
        if DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_empty_const_2c587(
            &raw const (*this).usable_blocks_,
        ) {
            return Self::RefillAndAllocateNode(this);
        }
        Self::AllocateNodeUnchecked(this)
    }

    #[inline(always)]
    pub unsafe fn AllocateNodeUnchecked(this: *mut Self) -> pair<*mut TracedNodeBlock, *mut TracedNode> {
        let block = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::Front(
            &raw const (*this).usable_blocks_,
        );
        let node = TracedNodeBlock::AllocateNode(block);
        if TracedNodeBlock::IsFull(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_Remove_TracedNodeBlock_ptr_a9994(block);
        }
        (*this).used_nodes_ = (*this).used_nodes_.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<*mut TracedNodeBlock, *mut TracedNode>(block, node)
    }

    #[inline(always)]
    pub unsafe fn NeedsTrackingInYoungNodes(this: *const Self, object: Tagged_Object, node: *mut TracedNode) -> bool {
        HeapLayout::InYoungGeneration(object)
    }

    #[inline(always)]
    pub unsafe fn GetCppHeapIfUnifiedYoungGC(this: *const Self, isolate: *mut Isolate) -> *mut CppHeap {
        // TODO(v8:13475) Consider removing this check when unified-young-gen becomes
        // default.
        if !(*v8_flags.p()).cppgc_young_generation.to_bool() {
            return std::ptr::null_mut::<CppHeap>();
        }
        let cpp_heap = CppHeap::From(Heap::cpp_heap(Isolate::heap(isolate)));
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            return cpp_heap;
        }
        std::ptr::null_mut::<CppHeap>()
    }

    #[inline(always)]
    pub unsafe fn IsCppGCHostOld(this: *const Self, cpp_heap: *mut CppHeap, host: usize) -> bool {
        let host_ptr = host as *mut rt::c_void;
        let page =
            BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(cpp_heap as *const HeapBase, host_ptr);
        // TracedReference may be created on stack, in which case assume it's young
        // and doesn't need to be remembered, since it'll anyway be scanned.
        if page.is_null() {
            return false;
        }
        !HeapObjectHeader::IsYoung_0(BasePage::ObjectHeaderFromInnerAddress::<1>(page, host_ptr))
    }

    #[inline(always)]
    pub unsafe fn NeedsToBeRemembered(
        this: *const Self,
        object: Tagged_Object,
        node: *mut TracedNode,
        slot: *mut usize,
        store_mode: TracedReferenceStoreMode,
    ) -> bool {
        let cpp_heap = Self::GetCppHeapIfUnifiedYoungGC(this, (*this).isolate_);
        if cpp_heap.is_null() {
            return false;
        }
        if store_mode == traced_reference_store_mode::kInitializingStore {
            // Don't record initializing stores.
            return false;
        }
        if (*this).is_marking_ {
            // If marking is in progress, the marking barrier will be issued later.
            return false;
        }
        if !HeapLayout::InYoungGeneration(object) {
            return false;
        }
        Self::IsCppGCHostOld(this, cpp_heap, slot as usize)
    }
}

impl TracedNode {
    /// Publishes all internal state to be consumed by other threads.
    #[inline(always)]
    pub unsafe fn Publish(
        this: *mut Self,
        object: Tagged_Object,
        needs_young_bit_update: bool,
        needs_black_allocation: bool,
        has_old_host: bool,
        is_droppable_value: bool,
    ) -> FullObjectSlot {
        (*this).flags_ = ((needs_young_bit_update as i32).wrapping_shl(base_kShift_41d33 as u32)
            | (has_old_host as i32).wrapping_shl(base_kShift_148a0 as u32)
            | (is_droppable_value as i32).wrapping_shl(base_kShift_26d4c as u32)
            | (1 << base_kShift_185f4)) as u8;
        if needs_black_allocation {
            Self::set_markbit(this);
        }
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*(&raw mut (*this).object_ as *mut atomic_usize)).base.base,
            object.base.ptr(),
            memory_order_release,
        );
        FullObjectSlot::new_usize_ptr(&raw const (*this).object_)
    }
}

impl TracedHandles {
    #[inline(always)]
    pub unsafe fn Create(
        this: *mut Self,
        value: usize,
        slot: *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> FullObjectSlot {
        let object = Tagged_Object::new_usize(value);
        let mut parts = Self::AllocateNode(this);
        let block = __Cr_get_T_610_8d36b::<*mut TracedNodeBlock, *mut TracedNode>(&raw mut parts);
        let node = __Cr_get_T_610_04e97::<*mut TracedNodeBlock, *mut TracedNode>(&raw mut parts);
        let needs_young_bit_update = Self::NeedsTrackingInYoungNodes(this, object, *node);
        let has_old_host = Self::NeedsToBeRemembered(this, object, *node, slot, store_mode);
        let needs_black_allocation =
            (*this).is_marking_ && store_mode != traced_reference_store_mode::kInitializingStore;
        let is_droppable = reference_handling == traced_reference_handling::kDroppable;
        let result_slot = TracedNode::Publish(
            *node,
            object,
            needs_young_bit_update,
            needs_black_allocation,
            has_old_host,
            is_droppable,
        );
        // Write barrier and young node tracking may be reordered, so move them below
        // `Publish()`.
        if needs_young_bit_update && !TracedNodeBlock::InYoungList(*block) {
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_PushFront_TracedNodeBlock_ptr_ab3de(&raw mut (*this).young_blocks_, *block);
            (*this).num_young_blocks_ = (*this).num_young_blocks_.wrapping_add(1);
        }
        if needs_black_allocation {
            WriteBarrier::MarkingFromTracedHandle(object);
        }
        result_slot
    }
}

impl TracedNode {
    pub unsafe fn ctor(this: *mut Self, index: u16, next_free_index: u16) {
        (*this).object_ = kNullAddress;
        (*this).next_free_index_ = next_free_index;
        (*this).index_ = index;
        (*this).flags_ = 0;
        (*this).is_marked_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        // TracedNode size should stay within 2 words.
        const { assert!(size_of::<Self>() <= (2 * kSystemPointerSize) as usize) };
    }

    pub unsafe fn Release(this: *mut Self, zap_value: usize) {
        // Clear all flags.
        (*this).flags_ = 0;
        Self::clear_markbit(this);
        Self::set_raw_object_1(this, zap_value);
    }
}

impl TracedNodeBlock {
    pub unsafe fn Create(traced_handles: *mut TracedHandles) -> *mut Self {
        const { assert!(align_of::<Self>() >= align_of::<TracedNode>()) };
        const {
            assert!(
                size_of::<Self>() % align_of::<TracedNode>() == 0,
                "TracedNodeBlock size is used to auto-align node FAM storage."
            )
        };
        let min_wanted_size: usize = size_of::<Self>() + size_of::<TracedNode>() * Self::kMinCapacity;
        let raw_result = AllocateAtLeast_i8(min_wanted_size);
        let capacity =
            (raw_result.count.wrapping_sub(size_of::<Self>()) / size_of::<TracedNode>()).min(Self::kMaxCapacity);
        let _cmp = CmpLTImpl_usize_u16(capacity, u16::MAX);
        rt::check!(_cmp, V8_Fatal, c"capacity < std::numeric_limits<TracedNode::IndexType>::max()");
        let result = __Cr_make_pair_T_T_525_a8df9::<*mut i8, usize>(raw_result.ptr, capacity);
        let p_1 = result.first as *mut Self;
        Self::ctor(p_1, traced_handles, result.second as u16);
        p_1
    }

    pub unsafe fn Delete(block: *mut Self) { rt::free(block as *mut rt::c_void); }

    pub unsafe fn ctor(this: *mut Self, traced_handles: *mut TracedHandles, capacity: u16) {
        (*this).overall_list_node_ = TracedNodeBlock_ListNode::new();
        (*this).usable_list_node_ = TracedNodeBlock_ListNode::new();
        (*this).young_list_node_ = TracedNodeBlock_ListNode::new();
        (*this).traced_handles_ = traced_handles;
        (*this).used_ = 0;
        (*this).capacity_ = capacity;
        (*this).first_free_node_ = 0;
        (*this).locally_freed_ = 0;
        (*this).reprocess_ = false;
        let mut i: u16 = 0;
        while (i as i32) < ((*this).capacity_ as i32).wrapping_sub(1) {
            TracedNode::ctor(Self::at(this, i), i, i.wrapping_add(1));
            i = i.wrapping_add(1);
        }
        TracedNode::ctor(
            Self::at(this, (*this).capacity_.wrapping_sub(1)),
            (*this).capacity_.wrapping_sub(1),
            Self::kInvalidFreeListNodeIndex,
        );
    }

    pub unsafe fn internal_From_TracedNode_ref_ef787(node: *mut TracedNode) -> *mut Self {
        let first_node = node.offset((TracedNode::index(node) as isize).wrapping_neg());
        (first_node as usize).wrapping_sub(size_of::<Self>()) as *mut Self
    }

    pub unsafe fn internal_From_TracedNode_ref_19491(node: *const TracedNode) -> *const Self {
        Self::internal_From_TracedNode_ref_ef787(node as *mut TracedNode)
    }

    pub unsafe fn FreeNode(this: *mut Self, node: *mut TracedNode, zap_value: usize) {
        TracedNode::Release(node, zap_value);
        TracedNode::set_next_free(node, (*this).first_free_node_);
        (*this).first_free_node_ = TracedNode::index(node);
        (*this).used_ = (*this).used_.wrapping_sub(1);
    }
}

pub unsafe fn SetSlotThreadSafe(slot: *mut *mut usize, val: *mut usize, order: memory_order) {
    __atomic_base_usize_ptr_0::store(slot as *mut __atomic_base_usize_ptr_0, val, order);
}

impl TracedHandles {
    #[inline(never)]
    pub unsafe fn RefillUsableNodeBlocks(this: *mut Self) {
        let block: *mut TracedNodeBlock;
        if vector_TracedNodeBlock_ptr::empty(&raw const (*this).empty_blocks_) {
            block = TracedNodeBlock::Create(this);
            (*this).block_size_bytes_ = (*this).block_size_bytes_.wrapping_add(TracedNodeBlock::size_bytes(block));
        } else {
            block = *vector_TracedNodeBlock_ptr::back(&raw mut (*this).empty_blocks_);
            vector_TracedNodeBlock_ptr::__Cr_pop_back_a6347(&raw mut (*this).empty_blocks_);
        }
        DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_PushFront_TracedNodeBlock_ptr_049dd(&raw mut (*this).usable_blocks_, block);
        DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_PushFront_TracedNodeBlock_ptr_50293(&raw mut (*this).blocks_, block);
        (*this).num_blocks_ = (*this).num_blocks_.wrapping_add(1);
    }

    #[inline(never)]
    pub unsafe fn RefillAndAllocateNode(this: *mut Self) -> pair<*mut TracedNodeBlock, *mut TracedNode> {
        Self::RefillUsableNodeBlocks(this);
        Self::AllocateNodeUnchecked(this)
    }

    pub unsafe fn FreeNode(this: *mut Self, node: *mut TracedNode, zap_value: usize) {
        let block = TracedNodeBlock::internal_From_TracedNode_ref_ef787(node);
        if (*this).disable_block_handling_on_free_ {
            // The list of blocks and used nodes will be updated separately.
            TracedNodeBlock::FreeNode(block, node, zap_value);
            return;
        }
        if TracedNodeBlock::IsFull(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_PushFront_TracedNodeBlock_ptr_049dd(&raw mut (*this).usable_blocks_, block);
        }
        TracedNodeBlock::FreeNode(block, node, zap_value);
        if TracedNodeBlock::IsEmpty(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_Remove_TracedNodeBlock_ptr_a9994(block);
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_Remove_TracedNodeBlock_ptr_59556(block);
            if TracedNodeBlock::InYoungList(block) {
                DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_Remove_TracedNodeBlock_ptr_49101(block);
                (*this).num_young_blocks_ = (*this).num_young_blocks_.wrapping_sub(1);
            }
            (*this).num_blocks_ = (*this).num_blocks_.wrapping_sub(1);
            vector_TracedNodeBlock_ptr::__Cr_push_back_T_780bf(&raw mut (*this).empty_blocks_, block);
        }
        (*this).used_nodes_ = (*this).used_nodes_.wrapping_sub(1);
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).blocks_ =
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_new_d25e7();
        (*this).num_blocks_ = 0;
        (*this).usable_blocks_ =
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_new_d25e7();
        (*this).young_blocks_ =
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_new_d25e7();
        (*this).num_young_blocks_ = 0;
        (*this).empty_blocks_ = vector_TracedNodeBlock_ptr::new();
        (*this).isolate_ = isolate;
        (*this).is_marking_ = false;
        (*this).is_sweeping_on_mutator_thread_ = false;
        (*this).is_processing_weakness_ = false;
        (*this).used_nodes_ = 0;
        (*this).block_size_bytes_ = 0;
        (*this).disable_block_handling_on_free_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let mut block_size_bytes: usize = 0;
        while !DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_empty_const_2c587(
            &raw const (*this).blocks_,
        ) {
            let block = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::Front(
                &raw const (*this).blocks_,
            );
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::PopFront(
                &raw mut (*this).blocks_,
            );
            block_size_bytes = block_size_bytes.wrapping_add(TracedNodeBlock::size_bytes(block));
            TracedNodeBlock::Delete(block);
        }
        for block in rt::values(
            vector_TracedNodeBlock_ptr::begin(&raw mut (*this).empty_blocks_).__i_,
            vector_TracedNodeBlock_ptr::end(&raw mut (*this).empty_blocks_).__i_,
        ) {
            block_size_bytes = block_size_bytes.wrapping_add(TracedNodeBlock::size_bytes(block));
            TracedNodeBlock::Delete(block);
        }
        vector_TracedNodeBlock_ptr::__Cr_dtor_6810b(&raw mut (*this).empty_blocks_);
    }

    pub unsafe fn Destroy_TracedNodeBlock_ref(
        this: *mut Self,
        node_block: *mut TracedNodeBlock,
        node: *mut TracedNode,
    ) {
        // If sweeping on the mutator thread is running then the handle destruction
        // may be a result of a Reset() call from a destructor. The node will be
        // reclaimed on the next cycle.
        //
        // This allows v8::TracedReference::Reset() calls from destructors on
        // objects that may be used from stack and heap.
        if (*this).is_sweeping_on_mutator_thread_ {
            return;
        }
        if (*this).is_marking_ {
            // Incremental/concurrent marking is running.
            //
            // On-heap traced nodes are released in the atomic pause in
            // `ResetDeadNodes()` when they are discovered as not marked. Eagerly clear
            // out the object here to avoid needlessly marking it from this point on.
            // The node will be reclaimed on the next cycle.
            TracedNode::set_raw_object_0(node, kNullAddress);
            return;
        }
        // In case marking and sweeping are off, the handle may be freed immediately.
        // Note that this includes also the case when invoking the first pass
        // callbacks during the atomic pause which requires releasing a node fully.
        Self::FreeNode(this, node, kTracedHandleEagerResetZapValue);
    }
}

pub unsafe fn IsTracedHandleZapValue(value: usize) -> bool {
    let _cmp = CmpNEImpl_usize_usize(kGlobalHandleZapValue, value);
    rt::check!(_cmp, V8_Fatal, c"kGlobalHandleZapValue != value");
    value == kTracedHandleEagerResetZapValue
        || value == kTracedHandleMinorGCResetZapValue
        || value == kTracedHandleMinorGCWeakResetZapValue
        || value == kTracedHandleFullGCResetZapValue
}

impl TracedHandles {
    pub unsafe fn Copy__TracedNode_ref(this: *mut Self, from_node: *const TracedNode, to: *mut *mut usize) {
        let o = Self::Create(
            this,
            TracedNode::raw_object(from_node),
            to as *mut usize,
            traced_reference_store_mode::kAssigningStore,
            traced_reference_handling::kDefault,
        );
        SetSlotThreadSafe(to, o.base.location(), memory_order_release);
    }

    pub unsafe fn Move_TracedNode_ref(
        this: *mut Self,
        from_node: *mut TracedNode,
        from: *mut *mut usize,
        to: *mut *mut usize,
    ) {
        // Deal with old "to".
        let mut to_node = TracedNode::internal_FromLocation_usize_ptr_4905b(*to);
        if !(*to).is_null() {
            let to_node_block = TracedNodeBlock::internal_From_TracedNode_ref_ef787(to_node);
            Self::Destroy_TracedNodeBlock_ref(this, to_node_block, to_node);
        }
        // Set "to" to "from".
        SetSlotThreadSafe(to, *from, memory_order_relaxed);
        to_node = from_node;
        // Deal with new "to"
        if (*this).is_marking_ {
            // Write barrier needs to cover node as well as object.
            TracedNode::set_markbit(to_node);
            WriteBarrier::MarkingFromTracedHandle(TracedNode::object(to_node));
        } else {
            let cpp_heap = Self::GetCppHeapIfUnifiedYoungGC(this, (*this).isolate_);
            if !cpp_heap.is_null() {
                let object_is_young_and_not_yet_recorded = !TracedNode::has_old_host(from_node)
                    && HeapLayout::InYoungGeneration(TracedNode::object(from_node));
                if object_is_young_and_not_yet_recorded && Self::IsCppGCHostOld(this, cpp_heap, to as usize) {
                    TracedNode::set_has_old_host(from_node, true);
                }
            }
        }
        SetSlotThreadSafe(from, std::ptr::null_mut::<usize>(), memory_order_relaxed);
    }

    pub unsafe fn SetIsMarking(this: *mut Self, value: bool) { (*this).is_marking_ = value; }

    pub unsafe fn SetIsSweepingOnMutatorThread(this: *mut Self, value: bool) {
        (*this).is_sweeping_on_mutator_thread_ = value;
    }

    pub unsafe fn SetIsProcessingWeakness(this: *mut Self, value: bool) { (*this).is_processing_weakness_ = value; }

    pub unsafe fn GetNodeBounds(ret: *mut vector_035c, this: *const Self) {
        *ret = vector_035c::new();
        let _block_bounds = rt::guard(ret);
        vector_035c::__Cr_reserve_usize_4df19(ret, (*this).num_blocks_);
        let mut begin_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::begin(
            &raw const (*this).blocks_,
        );
        let end_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::end(
            &raw const (*this).blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_op_eq_end_iterator_f533f(&raw mut begin_1, end_1) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::op_deref(&raw mut begin_1) as *const TracedNodeBlock;
            vector_035c::__Cr_push_back_T_780bf(ret, pair::<*const rt::c_void, *const rt::c_void>::__Cr_new_T_T_155_a811d(TracedNodeBlock::nodes_begin_address(block), TracedNodeBlock::nodes_end_address(block)));
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_op_inc_c8f20(&raw mut begin_1);
        }
        sort_3034(vector_035c::begin(ret), vector_035c::end(ret), TracedHandles_GetNodeBounds_Lambda { _empty: 0 });
        core::mem::forget(_block_bounds);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedHandles_GetNodeBounds_Lambda {
    pub _empty: u8,
}

impl TracedHandles_GetNodeBounds_Lambda {
    #[inline]
    pub unsafe fn call_b8ca(
        this: *const Self,
        pair1: pair<*const rt::c_void, *const rt::c_void>,
        pair2: pair<*const rt::c_void, *const rt::c_void>,
    ) -> bool {
        pair1.first < pair2.first
    }
}

impl TracedHandles {
    /// Updates the list of young nodes that is maintained separately.
    pub unsafe fn UpdateListOfYoungNodes(this: *mut Self) {
        let needs_to_mark_as_old = !Self::GetCppHeapIfUnifiedYoungGC(this, (*this).isolate_).is_null();
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut it, DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(&raw const (*this).young_blocks_)) {
            let mut contains_young_node = false;
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&raw mut it);
            {
                let mut begin_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_1, block);
                let mut end_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_1, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_1, &raw const end_1) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_1);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if HeapLayout::InYoungGeneration(TracedNode::object(node)) {
                            contains_young_node = true;
                            // The node was discovered through a cppgc object, which will be
                            // immediately promoted. Remember the object.
                            if needs_to_mark_as_old {
                                TracedNode::set_has_old_host(node, true);
                            }
                        } else {
                            TracedNode::set_is_in_young_list(node, false);
                            TracedNode::set_has_old_host(node, false);
                        }
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_1);
                }
            }
            if contains_young_node {
                DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_inc_e5f1f(&raw mut it);
            } else {
                it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_RemoveAt_iterator_ref_2b7fb(&raw mut (*this).young_blocks_, &raw mut it);
                (*this).num_young_blocks_ = (*this).num_young_blocks_.wrapping_sub(1);
            }
        }
    }

    /// Deletes empty blocks. Sweeping must not be running.
    pub unsafe fn DeleteEmptyBlocks(this: *mut Self) {
        // Keep one node block around for fast allocation/deallocation patterns.
        if vector_TracedNodeBlock_ptr::size(&raw const (*this).empty_blocks_) <= 1 {
            return;
        }
        let mut i: usize = 1;
        while i < vector_TracedNodeBlock_ptr::size(&raw const (*this).empty_blocks_) {
            let block = *vector_TracedNodeBlock_ptr::op_index(&raw mut (*this).empty_blocks_, i);
            (*this).block_size_bytes_ = (*this).block_size_bytes_.wrapping_sub(TracedNodeBlock::size_bytes(block));
            TracedNodeBlock::Delete(block);
            i = i.wrapping_add(1);
        }
        vector_TracedNodeBlock_ptr::__Cr_resize_usize_7584b(&raw mut (*this).empty_blocks_, 1);
        vector_TracedNodeBlock_ptr::shrink_to_fit(&raw mut (*this).empty_blocks_);
    }

    pub unsafe fn ResetDeadNodes(this: *mut Self, should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>) {
        // Manual iteration as the block may be deleted in `FreeNode()`.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::begin(
            &raw const (*this).blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_op_eq_end_iterator_f533f(&raw mut it, DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::end(&raw const (*this).blocks_)) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::op_deref(&mut DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_op_post_inc_i32_f8039(&raw mut it, 0));
            {
                let mut begin_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_1, block);
                let mut end_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_1, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_1, &raw const end_1) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_1);
                        if !TracedNode::is_in_use(node) {
                            break 'next;
                        }
                        // Detect unreachable nodes first.
                        if !TracedNode::markbit(node) {
                            Self::FreeNode(this, node, kTracedHandleFullGCResetZapValue);
                            break 'next;
                        }
                        // Node was reachable. Clear the markbit for the next GC.
                        TracedNode::clear_markbit(node);
                        // TODO(v8:13141): Turn into a DCHECK after some time.
                        rt::check!(!rt::known(should_reset_handle)(Isolate::heap((*this).isolate_), rt::same_bytes(TracedNode::location(node))), V8_Fatal, c"!should_reset_handle(isolate_->heap(), node->location())");
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_1);
                }
            }
            if TracedNodeBlock::InYoungList(block) {
                DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_Remove_TracedNodeBlock_ptr_49101(block);
                (*this).num_young_blocks_ = (*this).num_young_blocks_.wrapping_sub(1);
            }
        }
        rt::check!(
            DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_empty_const_2c587(
                &raw const (*this).young_blocks_
            ),
            V8_Fatal,
            c"young_blocks_.empty()"
        );
    }

    pub unsafe fn ResetYoungDeadNodes(
        this: *mut Self,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        // Manual iteration as the block may be deleted in `FreeNode()`.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut it, DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(&raw const (*this).young_blocks_)) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&mut DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_post_inc_i32_760dc(&raw mut it, 0));
            {
                let mut begin_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_1, block);
                let mut end_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_1, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_1, &raw const end_1) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_1);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if !TracedNode::markbit(node) {
                            Self::FreeNode(this, node, kTracedHandleMinorGCResetZapValue);
                            break 'next;
                        }
                        // Node was reachable. Clear the markbit for the next GC.
                        TracedNode::clear_markbit(node);
                        // TODO(v8:13141): Turn into a DCHECK after some time.
                        rt::check!(!rt::known(should_reset_handle)(Isolate::heap((*this).isolate_), rt::same_bytes(TracedNode::location(node))), V8_Fatal, c"!should_reset_handle(isolate_->heap(), node->location())");
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_1);
                }
            }
        }
    }

    pub unsafe fn SupportsClearingWeakNonLiveWrappers(this: *mut Self) -> bool {
        if !(*v8_flags.p()).reclaim_unmodified_wrappers.to_bool() {
            return false;
        }
        if Heap::GetEmbedderRootsHandler(Isolate::heap((*this).isolate_)).is_null() {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessor<Derived> {
    pub heap_: *mut Heap,
    pub young_blocks_: *mut DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>,
    pub num_young_blocks_: usize,
    pub trace_id_: usize,
    pub processed_young_blocks_: atomic_usize,
    pub _of: std::marker::PhantomData<Derived>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessor_Job<Derived> {
    pub base: JobTask,
    pub derived_: *mut Derived,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessor_Job_vtable<Derived> {
    pub destroy: unsafe fn(*mut ParallelWeakHandlesProcessor_Job<Derived>),
    pub delete: unsafe fn(*mut ParallelWeakHandlesProcessor_Job<Derived>),
    pub Run: unsafe fn(*mut ParallelWeakHandlesProcessor_Job<Derived>, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ParallelWeakHandlesProcessor_Job<Derived>, usize) -> usize,
}

pub static ParallelWeakHandlesProcessor_ClearWeaknessProcessor_Job_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessor_Job_vtable<ClearWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParallelWeakHandlesProcessor_Job_vtable::<ClearWeaknessProcessor> {
        destroy: ParallelWeakHandlesProcessor_Job::<ClearWeaknessProcessor>::local_dtor_220ab,
        delete: |p0| unsafe {
            ParallelWeakHandlesProcessor_Job::<ClearWeaknessProcessor>::local_dtor_220ab(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ParallelWeakHandlesProcessor_Job::<ClearWeaknessProcessor>::local_Run_JobDelegate_ptr_b5d6e,
        GetMaxConcurrency:
            ParallelWeakHandlesProcessor_Job::<ClearWeaknessProcessor>::local_GetMaxConcurrency_usize_const_e373e,
    },
},));

impl ParallelWeakHandlesProcessor_Job<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn local_dtor_220ab(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(derived: *mut ClearWeaknessProcessor) -> Self {
        let mut this = Self { base: JobTask::new(), derived_: derived };
        this.base.vptr =
            &raw const ParallelWeakHandlesProcessor_ClearWeaknessProcessor_Job_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_Run_JobDelegate_ptr_b5d6e(this: *mut Self, delegate: *mut JobDelegate) {
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(ParallelWeakHandlesProcessor::<ClearWeaknessProcessor>::heap(
                    (*this).derived_ as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
                )),
                ClearWeaknessProcessor::kMainThreadScope,
                thread_kind::kMain,
            ));
            // IsMainThread=
            Self::RunImpl_1(this, delegate);
        } else {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(ParallelWeakHandlesProcessor::<ClearWeaknessProcessor>::heap(
                    (*this).derived_ as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
                )),
                ClearWeaknessProcessor::kBackgroundThreadScope,
                thread_kind::kBackground,
            ));
            // IsMainThread=
            Self::RunImpl_0(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn local_GetMaxConcurrency_usize_const_e373e(this: *const Self, worker_count: usize) -> usize {
        let processed_young_blocks = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).derived_).base.processed_young_blocks_.base.base,
            memory_order_relaxed,
        );
        if (*(*this).derived_).base.num_young_blocks_ < processed_young_blocks {
            return 0;
        }
        if !(*v8_flags.p()).parallel_reclaim_unmodified_wrappers.to_bool() {
            return 1;
        }
        let blocks_left = (*(*this).derived_).base.num_young_blocks_.wrapping_sub(processed_young_blocks);
        let kMaxParallelTasks: usize = 3;
        let kBlocksPerTask: usize = 8;
        let wanted_tasks = blocks_left.wrapping_add(8 - 1) / kBlocksPerTask;
        kMaxParallelTasks.min(wanted_tasks)
    }

    #[inline]
    pub unsafe fn RunImpl_0(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::<
                ClearWeaknessProcessor,
            >::heap(
                (*this).derived_ as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            (*(*this).derived_).base.young_blocks_,
        );
        let mut current: usize = 0;
        let mut index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*(*this).derived_).base.processed_young_blocks_.base,
            1,
            memory_order_relaxed,
        );
        while index < (*(*this).derived_).base.num_young_blocks_ {
            while current < index {
                DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_post_inc_i32_760dc(&raw mut it, 0);
                current = current.wrapping_add(1);
            }
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(
                &raw mut it,
            );
            ClearWeaknessProcessor::ProcessBlock_0((*this).derived_, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return;
            }
            index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*(*this).derived_).base.processed_young_blocks_.base,
                1,
                memory_order_relaxed,
            );
        }
    }

    #[inline]
    pub unsafe fn RunImpl_1(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::<
                ClearWeaknessProcessor,
            >::heap(
                (*this).derived_ as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            (*(*this).derived_).base.young_blocks_,
        );
        let mut current: usize = 0;
        let mut index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*(*this).derived_).base.processed_young_blocks_.base,
            1,
            memory_order_relaxed,
        );
        while index < (*(*this).derived_).base.num_young_blocks_ {
            while current < index {
                DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_post_inc_i32_760dc(&raw mut it, 0);
                current = current.wrapping_add(1);
            }
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(
                &raw mut it,
            );
            ClearWeaknessProcessor::ProcessBlock_1((*this).derived_, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return;
            }
            index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*(*this).derived_).base.processed_young_blocks_.base,
                1,
                memory_order_relaxed,
            );
        }
    }
}

pub static ParallelWeakHandlesProcessor_ComputeWeaknessProcessor_Job_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessor_Job_vtable<ComputeWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParallelWeakHandlesProcessor_Job_vtable::<ComputeWeaknessProcessor> {
        destroy: ParallelWeakHandlesProcessor_Job::<ComputeWeaknessProcessor>::local_dtor_7fcb2,
        delete: |p0| unsafe {
            ParallelWeakHandlesProcessor_Job::<ComputeWeaknessProcessor>::local_dtor_7fcb2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ParallelWeakHandlesProcessor_Job::<ComputeWeaknessProcessor>::local_Run_JobDelegate_ptr_0b5d9,
        GetMaxConcurrency:
            ParallelWeakHandlesProcessor_Job::<ComputeWeaknessProcessor>::local_GetMaxConcurrency_usize_const_2e498,
    },
},));

impl ParallelWeakHandlesProcessor_Job<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn local_dtor_7fcb2(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new_ComputeWeaknessProcessor_ref(derived: *mut ComputeWeaknessProcessor) -> Self {
        let mut this = Self { base: JobTask::new(), derived_: derived };
        this.base.vptr =
            &raw const ParallelWeakHandlesProcessor_ComputeWeaknessProcessor_Job_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_Run_JobDelegate_ptr_0b5d9(this: *mut Self, delegate: *mut JobDelegate) {
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(ParallelWeakHandlesProcessor::<ComputeWeaknessProcessor>::heap(
                    (*this).derived_ as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
                )),
                ComputeWeaknessProcessor::kMainThreadScope,
                thread_kind::kMain,
            ));
            // IsMainThread=
            Self::RunImpl(this, delegate);
        } else {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(ParallelWeakHandlesProcessor::<ComputeWeaknessProcessor>::heap(
                    (*this).derived_ as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
                )),
                ComputeWeaknessProcessor::kBackgroundThreadScope,
                thread_kind::kBackground,
            ));
            // IsMainThread=
            Self::RunImpl(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn local_GetMaxConcurrency_usize_const_2e498(this: *const Self, worker_count: usize) -> usize {
        let processed_young_blocks = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).derived_).base.processed_young_blocks_.base.base,
            memory_order_relaxed,
        );
        if (*(*this).derived_).base.num_young_blocks_ < processed_young_blocks {
            return 0;
        }
        if !(*v8_flags.p()).parallel_reclaim_unmodified_wrappers.to_bool() {
            return 1;
        }
        let blocks_left = (*(*this).derived_).base.num_young_blocks_.wrapping_sub(processed_young_blocks);
        let kMaxParallelTasks: usize = 3;
        let kBlocksPerTask: usize = 8;
        let wanted_tasks = blocks_left.wrapping_add(8 - 1) / kBlocksPerTask;
        kMaxParallelTasks.min(wanted_tasks)
    }

    #[inline]
    pub unsafe fn RunImpl(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::<
                ComputeWeaknessProcessor,
            >::heap(
                (*this).derived_ as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            (*(*this).derived_).base.young_blocks_,
        );
        let mut current: usize = 0;
        let mut index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*(*this).derived_).base.processed_young_blocks_.base,
            1,
            memory_order_relaxed,
        );
        while index < (*(*this).derived_).base.num_young_blocks_ {
            while current < index {
                DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_post_inc_i32_760dc(&raw mut it, 0);
                current = current.wrapping_add(1);
            }
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(
                &raw mut it,
            );
            ComputeWeaknessProcessor::ProcessBlock((*this).derived_, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return;
            }
            index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*(*this).derived_).base.processed_young_blocks_.base,
                1,
                memory_order_relaxed,
            );
        }
    }
}

impl<Derived: Copy> ParallelWeakHandlesProcessor<Derived> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>,
        num_young_blocks: usize,
    ) {
        (*this).heap_ = heap;
        (*this).young_blocks_ = young_blocks;
        (*this).num_young_blocks_ = num_young_blocks;
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize;
        (*this).processed_young_blocks_ = atomic_usize::__Cr_new_T_c444d(0);
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }
}

impl ParallelWeakHandlesProcessor<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn local_Run_a5164(this: *mut Self) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_Job_f7b25);
            rt::temp!(t_3, unique_ptr_JobHandle);
            *t_3.p() = Platform::CreateJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserBlocking,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<
                    ParallelWeakHandlesProcessor_Job<ClearWeaknessProcessor>,
                >({
                    *t_2.p() = make_unique_T_712::<ParallelWeakHandlesProcessor_Job<ClearWeaknessProcessor>>(
                        ParallelWeakHandlesProcessor_Job::<ClearWeaknessProcessor>::new(
                            this as *mut ClearWeaknessProcessor,
                        ),
                    );
                    t_2.live()
                }),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_873b4.p() }),
            );
            let this_1 = (*t_3.live()).op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        }
    }
}

impl ParallelWeakHandlesProcessor<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn local_Run_57924(this: *mut Self) {
        {
            rt::temp!(t_2, __Cr_unique_ptr_Job_65847);
            rt::temp!(t_3, unique_ptr_JobHandle);
            *t_3.p() = Platform::CreateJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserBlocking,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<
                    ParallelWeakHandlesProcessor_Job<ComputeWeaknessProcessor>,
                >({
                    *t_2.p() = make_unique_T_712::<ParallelWeakHandlesProcessor_Job<ComputeWeaknessProcessor>>(
                        ParallelWeakHandlesProcessor_Job::<ComputeWeaknessProcessor>::new_ComputeWeaknessProcessor_ref(
                            this as *mut ComputeWeaknessProcessor,
                        ),
                    );
                    t_2.live()
                }),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2d9ed.p() }),
            );
            let this_1 = (*t_3.live()).op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeWeaknessProcessor {
    pub base: ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
}

impl ComputeWeaknessProcessor {
    pub const kMainThreadScope: GCTracer_Scope_ScopeId =
        GCTracer_Scope::SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;

    pub const kBackgroundThreadScope: GCTracer_Scope_ScopeId =
        GCTracer_Scope::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>,
        num_young_blocks: usize,
    ) {
        ParallelWeakHandlesProcessor::<Self>::ctor(
            this as *mut ParallelWeakHandlesProcessor<Self>,
            heap,
            young_blocks,
            num_young_blocks,
        );
    }

    #[inline]
    pub unsafe fn ProcessBlock(this: *mut Self, block: *mut TracedNodeBlock) {
        {
            let mut begin_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin_1, block);
            let mut end_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end_1, block);
            while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_1, &raw const end_1) {
                'next: {
                    let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_1);
                    if !TracedNode::is_in_young_list(node) {
                        break 'next;
                    }
                    if TracedNode::is_droppable(node) && JSObject::IsUnmodifiedApiObject(TracedNode::location(node)) {
                        TracedNode::set_weak(node, true);
                    }
                }
                TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl TracedHandles {
    /// Computes whether young weak objects should be considered roots for young
    /// generation garbage collections  or just be treated weakly. Per default
    /// objects are considered as roots. Objects are treated not as root when both
    /// - `JSObject::IsUnmodifiedApiObject` returns true;
    /// - the `EmbedderRootsHandler` also does not consider them as roots;
    pub unsafe fn ComputeWeaknessForYoungObjects(this: *mut Self) {
        if !Self::SupportsClearingWeakNonLiveWrappers(this) {
            return;
        }
        rt::local!(job, ComputeWeaknessProcessor);
        ComputeWeaknessProcessor::ctor(
            job,
            Isolate::heap((*this).isolate_),
            &raw mut (*this).young_blocks_,
            (*this).num_young_blocks_,
        );
        ParallelWeakHandlesProcessor::<ComputeWeaknessProcessor>::local_Run_57924(
            job as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeaknessProcessor {
    pub base: ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
    pub visitor_: *mut RootVisitor,
    pub handler_: *mut EmbedderRootsHandler,
    pub should_reset_handle_: Option<unsafe fn(*mut Heap, usize) -> bool>,
}

impl ClearWeaknessProcessor {
    pub const kMainThreadScope: GCTracer_Scope_ScopeId = GCTracer_Scope::SCAVENGER_TRACED_HANDLES_RESET_PARALLEL;

    pub const kBackgroundThreadScope: GCTracer_Scope_ScopeId =
        GCTracer_Scope::SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>,
        num_young_blocks: usize,
        heap: *mut Heap,
        visitor: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        ParallelWeakHandlesProcessor::<Self>::ctor(
            this as *mut ParallelWeakHandlesProcessor<Self>,
            heap,
            young_blocks,
            num_young_blocks,
        );
        (*this).visitor_ = visitor;
        (*this).handler_ = Heap::GetEmbedderRootsHandler(heap);
        (*this).should_reset_handle_ = should_reset_handle;
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *mut TracedNodeBlock) {
        let saved_used_nodes_in_block = TracedNodeBlock::used(block);
        {
            let mut begin_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin_1, block);
            let mut end_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end_1, block);
            while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_1, &raw const end_1) {
                'next: {
                    let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_1);
                    if !TracedNode::is_weak(node) {
                        break 'next;
                    }
                    let should_reset: bool = rt::known((*this).should_reset_handle_)(
                        ParallelWeakHandlesProcessor::<Self>::heap(this as *const ParallelWeakHandlesProcessor<Self>),
                        rt::same_bytes(TracedNode::location(node)),
                    );
                    if should_reset {
                        let mut slot = TracedNode::location(node);
                        let node_cleared: bool = ((**((*this).handler_ as *const *const EmbedderRootsHandler_vtable))
                            .TryResetRoot)(
                            (*this).handler_, &raw mut slot as *const TracedReference<Value>
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            TracedNode::set_raw_object_1(node, kTracedHandleMinorGCWeakResetZapValue);
                        } else {
                            TracedNodeBlock::SetReprocessing(block, true);
                        }
                    } else {
                        TracedNode::set_weak(node, false);
                        if !(*this).visitor_.is_null() {
                            ((**((*this).visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
                                (*this).visitor_,
                                root::kTracedHandles,
                                std::ptr::null::<i8>(),
                                rt::same_bytes(TracedNode::location(node)),
                            );
                        }
                    }
                }
                TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_1);
            }
        }
        TracedNodeBlock::SetLocallyFreed(
            block,
            saved_used_nodes_in_block.wrapping_sub(TracedNodeBlock::used(block)) as u16,
        );
    }

    #[inline]
    pub unsafe fn ProcessBlock_1(this: *mut Self, block: *mut TracedNodeBlock) {
        let saved_used_nodes_in_block = TracedNodeBlock::used(block);
        {
            let mut begin_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin_1, block);
            let mut end_1 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end_1, block);
            while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_1, &raw const end_1) {
                'next: {
                    let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_1);
                    if !TracedNode::is_weak(node) {
                        break 'next;
                    }
                    let should_reset: bool = rt::known((*this).should_reset_handle_)(
                        ParallelWeakHandlesProcessor::<Self>::heap(this as *const ParallelWeakHandlesProcessor<Self>),
                        rt::same_bytes(TracedNode::location(node)),
                    );
                    if should_reset {
                        let mut slot = TracedNode::location(node);
                        let node_cleared = true;
                        ((**((*this).handler_ as *const *const EmbedderRootsHandler_vtable)).ResetRoot)(
                            (*this).handler_,
                            &raw mut slot as *const TracedReference<Value>,
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            TracedNode::set_raw_object_1(node, kTracedHandleMinorGCWeakResetZapValue);
                        } else {
                            TracedNodeBlock::SetReprocessing(block, true);
                        }
                    } else {
                        TracedNode::set_weak(node, false);
                        if !(*this).visitor_.is_null() {
                            ((**((*this).visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
                                (*this).visitor_,
                                root::kTracedHandles,
                                std::ptr::null::<i8>(),
                                rt::same_bytes(TracedNode::location(node)),
                            );
                        }
                    }
                }
                TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_1);
            }
        }
        TracedNodeBlock::SetLocallyFreed(
            block,
            saved_used_nodes_in_block.wrapping_sub(TracedNodeBlock::used(block)) as u16,
        );
    }
}

impl TracedHandles {
    /// Processes the weak objects that have been computed in
    /// `ComputeWeaknessForYoungObjects()`.
    pub unsafe fn ProcessWeakYoungObjects(
        this: *mut Self,
        visitor: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        if !Self::SupportsClearingWeakNonLiveWrappers(this) {
            return;
        }
        let heap = Isolate::heap((*this).isolate_);
        // ResetRoot() below should not trigger allocations in CppGC.
        let cpp_heap = CppHeap::From(Heap::cpp_heap(heap));
        HeapBase::EnterDisallowGCScope(cpp_heap as *mut HeapBase);
        HeapBase::EnterNoGCScope(cpp_heap as *mut HeapBase);
        (*this).disable_block_handling_on_free_ = true;
        rt::local!(job, ClearWeaknessProcessor);
        ClearWeaknessProcessor::ctor(
            job,
            &raw mut (*this).young_blocks_,
            (*this).num_young_blocks_,
            heap,
            visitor,
            should_reset_handle,
        );
        ParallelWeakHandlesProcessor::<ClearWeaknessProcessor>::local_Run_a5164(
            job as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
        );
        (*this).disable_block_handling_on_free_ = false;
        // Post processing on block level.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut it, DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(&raw const (*this).young_blocks_)) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&raw mut it);
            // Avoid iterator invalidation by incrementing iterator here before a block
            // is possible removed below.
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_post_inc_i32_760dc(&raw mut it, 0);
            // Freeing a node will not make the block fuller, so IsFull() should mean
            // that the block was already not usable before freeing.
            rt::check!(!TracedNodeBlock::IsFull(block) || !DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::Contains(&raw const (*this).usable_blocks_, block), V8_Fatal, c"block->IsFull() implies !usable_blocks_.Contains(block)");
            if !TracedNodeBlock::IsFull(block) && !TracedNodeBlock::IsEmpty(block) {
                // A block is usable but may have been full before. Check if we need to
                // add it to the usable blocks.
                if !DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::Contains(&raw const (*this).usable_blocks_, block) {
                    DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_PushFront_TracedNodeBlock_ptr_049dd(&raw mut (*this).usable_blocks_, block);
                }
            } else if TracedNodeBlock::IsEmpty(block) {
                // A non-empty block got empty during freeing. The block must not require
                // reprocessing which would mean that at least one node was not yet freed.
                if DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::Contains(&raw const (*this).usable_blocks_, block) {
                    DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>::base_Remove_TracedNodeBlock_ptr_a9994(block);
                }
                DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_Remove_TracedNodeBlock_ptr_59556(block);
                DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_Remove_TracedNodeBlock_ptr_49101(block);
                (*this).num_young_blocks_ = (*this).num_young_blocks_.wrapping_sub(1);
                vector_TracedNodeBlock_ptr::__Cr_push_back_T_7444b(&raw mut (*this).empty_blocks_, block);
                (*this).num_blocks_ = (*this).num_blocks_.wrapping_sub(1);
            }
            let v_1 = TracedNodeBlock::ConsumeLocallyFreed(block) as usize;
            (*this).used_nodes_ = (*this).used_nodes_.wrapping_sub(v_1);
            // Handle reprocessing of blocks because `TryReset()` was not able to reset
            // a node concurrently.
            if !TracedNodeBlock::NeedsReprocessing(block) {
                continue;
            }
            TracedNodeBlock::SetReprocessing(block, false);
            // IsMainThread=
            ClearWeaknessProcessor::ProcessBlock_1(job, block);
            // The nodes are fully freed and accounted but still reported as locally
            // freed as we reuse the processor.
            TracedNodeBlock::ConsumeLocallyFreed(block);
        }
        HeapBase::LeaveNoGCScope(cpp_heap as *mut HeapBase);
        HeapBase::LeaveDisallowGCScope(cpp_heap as *mut HeapBase);
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::begin(
            &raw const (*this).blocks_,
        );
        let end_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::end(
            &raw const (*this).blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_op_eq_end_iterator_f533f(&raw mut begin_1, end_1) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::op_deref(&raw mut begin_1);
            {
                let mut begin_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_2);
                        if !TracedNode::is_in_use(node) {
                            break 'next;
                        }
                        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(visitor, root::kTracedHandles, std::ptr::null::<i8>(), rt::same_bytes(TracedNode::location(node)));
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_2);
                }
            }
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>::base_op_inc_c8f20(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateYoung(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        let end_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut begin_1, end_1) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&raw mut begin_1);
            {
                let mut begin_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(visitor, root::kTracedHandles, std::ptr::null::<i8>(), rt::same_bytes(TracedNode::location(node)));
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_2);
                }
            }
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_inc_e5f1f(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateYoungRoots(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        let end_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut begin_1, end_1) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&raw mut begin_1);
            {
                let mut begin_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if TracedNode::is_weak(node) {
                            break 'next;
                        }
                        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(visitor, root::kTracedHandles, std::ptr::null::<i8>(), rt::same_bytes(TracedNode::location(node)));
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_2);
                }
            }
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_inc_e5f1f(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateAndMarkYoungRootsWithOldHosts(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        let end_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut begin_1, end_1) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&raw mut begin_1);
            {
                let mut begin_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if !TracedNode::has_old_host(node) {
                            break 'next;
                        }
                        if TracedNode::is_weak(node) {
                            break 'next;
                        }
                        TracedNode::set_markbit(node);
                        rt::check!(HeapLayout::InYoungGeneration(TracedNode::object(node)), V8_Fatal, c"HeapLayout::InYoungGeneration(node->object())");
                        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(visitor, root::kTracedHandles, std::ptr::null::<i8>(), rt::same_bytes(TracedNode::location(node)));
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_2);
                }
            }
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_inc_e5f1f(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateYoungRootsWithOldHostsForTesting(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::begin(
            &raw const (*this).young_blocks_,
        );
        let end_1 = DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::end(
            &raw const (*this).young_blocks_,
        );
        while !DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_eq_end_iterator_f533f(&raw mut begin_1, end_1) {
            let block = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(&raw mut begin_1);
            {
                let mut begin_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(TracedNodeBlock_NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while TracedNodeBlock_NodeIteratorImpl::op_ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = TracedNodeBlock_NodeIteratorImpl::op_deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if !TracedNode::has_old_host(node) {
                            break 'next;
                        }
                        if TracedNode::is_weak(node) {
                            break 'next;
                        }
                        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(visitor, root::kTracedHandles, std::ptr::null::<i8>(), rt::same_bytes(TracedNode::location(node)));
                    }
                    TracedNodeBlock_NodeIteratorImpl::op_inc(&raw mut begin_2);
                }
            }
            DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_op_inc_e5f1f(&raw mut begin_1);
        }
    }

    pub unsafe fn Destroy(location: *mut usize) {
        if location.is_null() {
            return;
        }
        let node = TracedNode::internal_FromLocation_usize_ptr_4905b(location);
        let node_block = TracedNodeBlock::internal_From_TracedNode_ref_ef787(node);
        let traced_handles = TracedNodeBlock::traced_handles(node_block);
        Self::Destroy_TracedNodeBlock_ref(traced_handles, node_block, node);
    }

    pub unsafe fn Copy_(from: *const *const usize, to: *mut *mut usize) {
        let from_node = TracedNode::internal_FromLocation_usize_ptr_0d211(*from);
        let node_block = TracedNodeBlock::internal_From_TracedNode_ref_19491(from_node);
        let traced_handles = TracedNodeBlock::traced_handles(node_block);
        Self::Copy__TracedNode_ref(traced_handles, from_node, to);
    }

    pub unsafe fn Move(from: *mut *mut usize, to: *mut *mut usize) {
        // Fast path for moving from an empty reference.
        if (*from).is_null() {
            Self::Destroy(*to);
            SetSlotThreadSafe(to, std::ptr::null_mut::<usize>(), memory_order_relaxed);
            return;
        }
        let from_node = TracedNode::internal_FromLocation_usize_ptr_4905b(*from);
        let node_block = TracedNodeBlock::internal_From_TracedNode_ref_ef787(from_node);
        let traced_handles = TracedNodeBlock::traced_handles(node_block);
        Self::Move_TracedNode_ref(traced_handles, from_node, from, to);
    }
}

pub unsafe fn MarkObject(
    obj: Tagged_Object,
    node: *mut TracedNode,
    mark_mode: TracedHandles_MarkMode,
) -> Tagged_Object {
    if mark_mode == traced_handles_mark_mode::kOnlyYoung && !TracedNode::is_in_young_list(node) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    TracedNode::set_markbit(node);
    // Being in the young list, the node may still point to an old object, in
    // which case we want to keep the node marked, but not follow the reference.
    if mark_mode == traced_handles_mark_mode::kOnlyYoung && !HeapLayout::InYoungGeneration(obj) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    obj
}

impl TracedHandles {
    pub unsafe fn Mark(location: *mut usize, mark_mode: TracedHandles_MarkMode) -> Tagged_Object {
        // The load synchronizes internal bitfields that are also read atomically
        // from the concurrent marker. The counterpart is `TracedNode::Publish()`.
        let object = Tagged_Object::new_usize(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(location as *mut atomic_usize)).base.base,
            memory_order_acquire,
        ));
        let node = TracedNode::internal_FromLocation_usize_ptr_4905b(location);
        MarkObject(object, node, mark_mode)
    }

    pub unsafe fn MarkConservatively(node: *mut TracedNode, mark_mode: TracedHandles_MarkMode) -> Tagged_Object {
        MarkObject(TracedNode::object(node), node, mark_mode)
    }

    pub unsafe fn IsValidInUseNode(location: *const usize) -> bool {
        let node = TracedNode::internal_FromLocation_usize_ptr_0d211(location);
        // This method is called after mark bits have been cleared.
        // Released nodes are zapped with one of the `kTracedHandle*ZapValue`s, see
        // `TracedNodeBlock::FreeNode()`, and never with `kGlobalHandleZapValue`.
        rt::check!(
            !TracedNode::is_in_use(node) || !IsTracedHandleZapValue(TracedNode::raw_object(node)),
            V8_Fatal,
            c"node->is_in_use() implies !IsTracedHandleZapValue(node->raw_object())"
        );
        rt::check!(
            TracedNode::is_in_use(node) || IsTracedHandleZapValue(TracedNode::raw_object(node)),
            V8_Fatal,
            c"!node->is_in_use() implies IsTracedHandleZapValue(node->raw_object())"
        );
        TracedNode::is_in_use(node)
    }

    pub unsafe fn HasYoung(this: *const Self) -> bool {
        !DoublyThreadedList::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::base_empty_const_2c587(
            &raw const (*this).young_blocks_,
        )
    }
}

impl ConservativeTracedHandlesNodeScanner {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        TracedHandles::GetNodeBounds(&raw mut (*this).traced_node_bounds_, Isolate::traced_handles(isolate));
    }

    pub unsafe fn TryGetNodeFromInnerPointer(
        inner_location: *mut usize,
        traced_node_block_base: *mut usize,
    ) -> *mut TracedNode {
        // Compute the `TracedNode` address based on its inner pointer.
        let delta = (inner_location as usize).wrapping_sub(traced_node_block_base as usize) as isize;
        let index = delta as usize / size_of::<TracedNode>();
        let node = (traced_node_block_base as *mut TracedNode).add(index);
        if !TracedNode::is_in_use(node) {
            return std::ptr::null_mut::<TracedNode>();
        }
        node
    }

    pub unsafe fn TryFindNode(this: *const Self, hint: *const rt::c_void) -> *mut TracedNode {
        let upper_it = upper_bound_0f81(
            vector_035c::begin_const(&raw const (*this).traced_node_bounds_),
            vector_035c::end_const(&raw const (*this).traced_node_bounds_),
            &raw const hint,
            ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda { _empty: 0 },
        );
        // Also checks emptiness as begin() == end() on empty bounds.
        if __Cr_op_eq_T_T_1f82b::<pair<*const rt::c_void, *const rt::c_void>>(
            upper_it,
            vector_035c::begin_const(&raw const (*this).traced_node_bounds_),
        ) {
            return std::ptr::null_mut::<TracedNode>();
        }
        let bounds = __Cr_next_T_isize_28_0b063::<pair<*const rt::c_void, *const rt::c_void>>(upper_it, -1);
        if hint < (*bounds.op_arrow()).second {
            return Self::TryGetNodeFromInnerPointer(hint as *mut usize, (*bounds.op_arrow()).first as *mut usize);
        }
        std::ptr::null_mut::<TracedNode>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda {
    pub _empty: u8,
}

impl ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda {
    #[inline]
    pub unsafe fn call_be5c(
        this: *const Self,
        needle: *const rt::c_void,
        pair: pair<*const rt::c_void, *const rt::c_void>,
    ) -> bool {
        needle < pair.first
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNode {
    pub object_: usize,
    /// When a node is not in use, this index is used to build the free list.
    pub next_free_index_: u16,
    pub index_: u16,
    pub flags_: u8,
    /// Marking bit could be stored in flags_ as well but is kept separately for
    /// clarity.
    pub is_marked_: __Cr_atomic_d82f7<bool>,
}

impl TracedNode {
    #[inline]
    pub unsafe fn internal_FromLocation_usize_ptr_4905b(location: *mut usize) -> *mut Self { location as *mut Self }

    #[inline]
    pub unsafe fn internal_FromLocation_usize_ptr_0d211(location: *const usize) -> *const Self {
        location as *const Self
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> u16 { (*this).index_ }

    #[inline]
    pub unsafe fn is_weak(this: *const Self) -> bool {
        BitField_bool_2_1_u8::base_decode_u8_9a98b::<{ BitField_bool_2_1_u8::base_kMask_4746c }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_weak(this: *mut Self, v: bool) {
        (*this).flags_ = BitField_bool_2_1_u8::update_bool::<
            { BitField_bool_2_1_u8::base_kMask_4746c },
            { base_kShift_e82a8 },
        >((*this).flags_, v);
    }

    #[inline]
    pub unsafe fn is_droppable(this: *const Self) -> bool {
        BitField_bool_3_1_u8::base_decode_u8_9a98b::<{ BitField_bool_3_1_u8::base_kMask_3f4ff }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_in_use(this: *const Self) -> bool {
        BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_b9260 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_in_young_list(this: *const Self) -> bool {
        BitField_bool_1_1_u8::base_decode_u8_9a98b::<{ BitField_bool_1_1_u8::base_kMask_66d35 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_in_young_list(this: *mut Self, v: bool) {
        (*this).flags_ = BitField_bool_1_1_u8::update_bool::<
            { BitField_bool_1_1_u8::base_kMask_66d35 },
            { base_kShift_41d33 },
        >((*this).flags_, v);
    }

    #[inline]
    pub unsafe fn next_free(this: *const Self) -> u16 { (*this).next_free_index_ }

    #[inline]
    pub unsafe fn set_next_free(this: *mut Self, next_free_index: u16) { (*this).next_free_index_ = next_free_index; }

    #[inline]
    pub unsafe fn set_markbit(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).is_marked_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn markbit(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_marked_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn clear_markbit(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).is_marked_.base, false, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn has_old_host(this: *const Self) -> bool {
        BitField_bool_4_1_u8::base_decode_u8_9a98b::<{ BitField_bool_4_1_u8::base_kMask_59d4d }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_has_old_host(this: *mut Self, v: bool) {
        (*this).flags_ = BitField_bool_4_1_u8::update_bool::<
            { BitField_bool_4_1_u8::base_kMask_59d4d },
            { base_kShift_148a0 },
        >((*this).flags_, v);
    }

    #[inline]
    pub unsafe fn set_raw_object_0(this: *mut Self, value: usize) {
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*(&raw mut (*this).object_ as *mut atomic_usize)).base.base,
            value,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn set_raw_object_1(this: *mut Self, value: usize) { (*this).object_ = value; }

    #[inline]
    pub unsafe fn raw_object(this: *const Self) -> usize { (*this).object_ }

    #[inline]
    pub unsafe fn object(this: *const Self) -> Tagged_Object { Tagged_Object::new_usize((*this).object_) }

    #[inline]
    pub unsafe fn location(this: *mut Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).object_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock {
    pub overall_list_node_: TracedNodeBlock_ListNode,
    pub usable_list_node_: TracedNodeBlock_ListNode,
    pub young_list_node_: TracedNodeBlock_ListNode,
    pub traced_handles_: *mut TracedHandles,
    pub used_: u16,
    pub capacity_: u16,
    pub first_free_node_: u16,
    pub locally_freed_: u16,
    pub reprocess_: bool,
}
const _: () = assert!(TracedNodeBlock::kMinCapacity <= TracedNodeBlock::kMaxCapacity);
const _: () = assert!(TracedNodeBlock::kInvalidFreeListNodeIndex as usize > TracedNodeBlock::kMaxCapacity);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock_NodeIteratorImpl {
    pub block_: *mut TracedNodeBlock,
    pub current_index_: u16,
}

impl TracedNodeBlock_NodeIteratorImpl {
    #[inline]
    pub unsafe fn new(block: *mut TracedNodeBlock) -> Self { Self { block_: block, current_index_: 0 } }

    #[inline]
    pub unsafe fn new_u16(block: *mut TracedNodeBlock, current_index: u16) -> Self {
        Self { block_: block, current_index_: current_index }
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TracedNode {
        TracedNodeBlock::at((*this).block_, (*this).current_index_)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, rhs: *const Self) -> bool {
        (*rhs).block_ == (*this).block_ && (*rhs).current_index_ == (*this).current_index_
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, rhs: *const Self) -> bool { !Self::op_eq(this, rhs) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_index_ = (*this).current_index_.wrapping_add(1);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock_ListNode {
    pub prev_: *mut *mut TracedNodeBlock,
    pub next_: *mut TracedNodeBlock,
}

impl TracedNodeBlock_ListNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { prev_: std::ptr::null_mut::<*mut TracedNodeBlock>(), next_: std::ptr::null_mut::<TracedNodeBlock>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock_BaseListTraits<ConcreteTraits> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ConcreteTraits>,
}

impl TracedNodeBlock_BaseListTraits<TracedNodeBlock_OverallListTraits> {
    #[inline]
    pub unsafe fn internal_prev_TracedNodeBlock_ptr_68708(tnb: *mut TracedNodeBlock) -> *mut *mut *mut TracedNodeBlock {
        &raw mut (*TracedNodeBlock_OverallListTraits::GetListNode(tnb)).prev_
    }

    #[inline]
    pub unsafe fn internal_next_TracedNodeBlock_ptr_621e5(tnb: *mut TracedNodeBlock) -> *mut *mut TracedNodeBlock {
        &raw mut (*TracedNodeBlock_OverallListTraits::GetListNode(tnb)).next_
    }
}

impl TracedNodeBlock_BaseListTraits<TracedNodeBlock_UsableListTraits> {
    #[inline]
    pub unsafe fn internal_prev_TracedNodeBlock_ptr_d135b(tnb: *mut TracedNodeBlock) -> *mut *mut *mut TracedNodeBlock {
        &raw mut (*TracedNodeBlock_UsableListTraits::GetListNode(tnb)).prev_
    }

    #[inline]
    pub unsafe fn internal_next_TracedNodeBlock_ptr_fa50b(tnb: *mut TracedNodeBlock) -> *mut *mut TracedNodeBlock {
        &raw mut (*TracedNodeBlock_UsableListTraits::GetListNode(tnb)).next_
    }

    #[inline]
    pub unsafe fn internal_in_use_TracedNodeBlock_ptr_7cd8b(tnb: *const TracedNodeBlock) -> bool {
        !(*Self::internal_prev_TracedNodeBlock_ptr_d135b(tnb as *mut TracedNodeBlock)).is_null()
    }
}

impl TracedNodeBlock_BaseListTraits<TracedNodeBlock_YoungListTraits> {
    #[inline]
    pub unsafe fn internal_prev_TracedNodeBlock_ptr_e0828(tnb: *mut TracedNodeBlock) -> *mut *mut *mut TracedNodeBlock {
        &raw mut (*TracedNodeBlock_YoungListTraits::GetListNode(tnb)).prev_
    }

    #[inline]
    pub unsafe fn internal_next_TracedNodeBlock_ptr_bcba6(tnb: *mut TracedNodeBlock) -> *mut *mut TracedNodeBlock {
        &raw mut (*TracedNodeBlock_YoungListTraits::GetListNode(tnb)).next_
    }

    #[inline]
    pub unsafe fn internal_in_use_TracedNodeBlock_ptr_37c57(tnb: *const TracedNodeBlock) -> bool {
        !(*Self::internal_prev_TracedNodeBlock_ptr_e0828(tnb as *mut TracedNodeBlock)).is_null()
    }
}

impl<ConcreteTraits: Copy> TracedNodeBlock_BaseListTraits<ConcreteTraits> {
    #[inline]
    pub unsafe fn non_empty(tnb: *mut TracedNodeBlock) -> bool { !tnb.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock_OverallListTraits {
    pub _empty: u8,
}

impl TracedNodeBlock_OverallListTraits {
    #[inline]
    pub unsafe fn GetListNode(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlock_ListNode {
        &raw mut (*tnb).overall_list_node_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock_UsableListTraits {
    pub _empty: u8,
}

impl TracedNodeBlock_UsableListTraits {
    #[inline]
    pub unsafe fn GetListNode(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlock_ListNode {
        &raw mut (*tnb).usable_list_node_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock_YoungListTraits {
    pub _empty: u8,
}

impl TracedNodeBlock_YoungListTraits {
    #[inline]
    pub unsafe fn GetListNode(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlock_ListNode {
        &raw mut (*tnb).young_list_node_
    }
}

impl TracedNodeBlock {
    pub const kMinCapacity: usize = 256;

    pub const kMaxCapacity: usize = (u16::MAX as i32 - 1) as usize;

    pub const kInvalidFreeListNodeIndex: u16 = 65535;

    #[inline]
    pub unsafe fn at(this: *mut Self, index: u16) -> *mut TracedNode {
        (this.add(1) as *mut TracedNode).offset(index as isize)
    }

    #[inline]
    pub unsafe fn at_const(this: *const Self, index: u16) -> *const TracedNode { Self::at(this as *mut Self, index) }

    #[inline]
    pub unsafe fn nodes_begin_address(this: *const Self) -> *const rt::c_void {
        Self::at_const(this, 0) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn nodes_end_address(this: *const Self) -> *const rt::c_void {
        Self::at_const(this, (*this).capacity_) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn traced_handles(this: *const Self) -> *mut TracedHandles { (*this).traced_handles_ }

    #[inline]
    pub unsafe fn begin(ret: *mut TracedNodeBlock_NodeIteratorImpl, this: *mut Self) {
        *ret = TracedNodeBlock_NodeIteratorImpl::new(this);
    }

    #[inline]
    pub unsafe fn end(ret: *mut TracedNodeBlock_NodeIteratorImpl, this: *mut Self) {
        *ret = TracedNodeBlock_NodeIteratorImpl::new_u16(this, (*this).capacity_);
    }

    #[inline]
    pub unsafe fn IsFull(this: *const Self) -> bool { (*this).used_ == (*this).capacity_ }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).used_ == 0 }

    #[inline]
    pub unsafe fn used(this: *const Self) -> usize { (*this).used_ as usize }

    #[inline]
    pub unsafe fn size_bytes(this: *const Self) -> usize {
        size_of::<Self>().wrapping_add(((*this).capacity_ as usize).wrapping_mul(size_of::<TracedNode>()))
    }

    #[inline]
    pub unsafe fn InYoungList(this: *const Self) -> bool {
        TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_in_use_TracedNodeBlock_ptr_37c57(
            this,
        )
    }

    #[inline]
    pub unsafe fn NeedsReprocessing(this: *const Self) -> bool { (*this).reprocess_ }

    #[inline]
    pub unsafe fn SetReprocessing(this: *mut Self, value: bool) { (*this).reprocess_ = value; }

    #[inline]
    pub unsafe fn SetLocallyFreed(this: *mut Self, count: u16) { (*this).locally_freed_ = count; }

    #[inline]
    pub unsafe fn ConsumeLocallyFreed(this: *mut Self) -> u16 {
        let locally_freed = (*this).locally_freed_;
        (*this).locally_freed_ = 0;
        locally_freed
    }
}

/// TracedHandles hold handles that must go through cppgc's tracing methods. The
/// handles do otherwise not keep their pointees alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedHandles {
    pub blocks_: DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits>,
    pub num_blocks_: usize,
    pub usable_blocks_: DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits>,
    pub young_blocks_: DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>,
    pub num_young_blocks_: usize,
    /// Fully empty blocks that are neither referenced from any stale references in
    /// destructors nor from young nodes.
    pub empty_blocks_: vector_TracedNodeBlock_ptr,
    pub isolate_: *mut Isolate,
    pub is_marking_: bool,
    pub is_sweeping_on_mutator_thread_: bool,
    pub is_processing_weakness_: bool,
    pub used_nodes_: usize,
    pub block_size_bytes_: usize,
    pub disable_block_handling_on_free_: bool,
}

pub type TracedHandles_MarkMode = u8;
pub mod traced_handles_mark_mode {
    pub const kOnlyYoung: u8 = 0;
    pub const kAll: u8 = 1;
}

impl TracedHandles {
    #[inline]
    pub unsafe fn used_node_count(this: *const Self) -> usize { (*this).used_nodes_ }

    #[inline]
    pub unsafe fn total_size_bytes(this: *const Self) -> usize { (*this).block_size_bytes_ }

    #[inline]
    pub unsafe fn used_size_bytes(this: *const Self) -> usize {
        size_of::<TracedNode>().wrapping_mul((*this).used_nodes_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesNodeScanner {
    pub traced_node_bounds_: vector_035c,
}

impl ConservativeTracedHandlesNodeScanner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_035c::__Cr_dtor_6810b(&raw mut (*this).traced_node_bounds_); }
}
