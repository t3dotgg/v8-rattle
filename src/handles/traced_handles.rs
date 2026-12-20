// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/traced-handles-inl.h, src/handles/traced-handles.cc, src/handles/traced-handles.h

use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceHandling, TracedReferenceStoreMode};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{CallWithOps, __unwrap_iter_impl, sort_with_comp, upper_bound_with_comp};
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic, memory_order,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, next};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::source_location::source_location;
use crate::lib::type_traits::CallWithNeedle;
use crate::lib::utility::{make_pair, make_pair_2, pair};
use crate::lib::vector::{VectorVoid, vector};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField,
};
use crate::src::base::doubly_threaded_list::{
    DoublyThreadedList, DoublyThreadedListIterator, NextWithTnb, NonEmpty, PrevWithTnb,
};
use crate::src::base::logging::{check, check_implies, cmp_ne_impl_usize, v8_fatal};
use crate::src::common::globals::{
    GLOBAL_HANDLE_ZAP_VALUE, SYSTEM_POINTER_SIZE, TRACED_HANDLE_EAGER_RESET_ZAP_VALUE,
    TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE, TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE,
    TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE, ThreadKind,
};
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u16;
use crate::src::copies::base::platform::memory::allocate_at_least;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::v8::V8;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::visitors::{Root, RootVisitor};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location_impl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNode {
    pub object: usize,
    /// When a node is not in use, this index is used to build the free list.
    pub next_free_index: u16,
    pub index: u16,
    pub flags: u8,
    /// Marking bit could be stored in flags as well but is kept separately for
    /// clarity.
    pub is_marked: AtomicBool,
}

impl TracedNode {
    #[inline]
    pub unsafe fn from_location_mut(location: *mut usize) -> *mut Self { location as *mut Self }

    #[inline]
    pub unsafe fn from_location(location: *const usize) -> *const Self { location as *const Self }

    #[inline]
    pub unsafe fn index(this: *const Self) -> u16 { (*this).index }

    #[inline]
    pub unsafe fn is_weak(this: *const Self) -> bool {
        BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_weak(this: *mut Self, v: bool) {
        (*this).flags = BitField::<bool, 2, 1, u8>::update::<
            { BitField::<bool, 2, 1, u8>::MASK_BOOL },
            { BIT_FIELD_SHIFT_2 },
            0,
        >((*this).flags, v);
    }

    #[inline]
    pub unsafe fn is_droppable(this: *const Self) -> bool {
        BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_in_use(this: *const Self) -> bool {
        BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_in_young_list(this: *const Self) -> bool {
        BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_in_young_list(this: *mut Self, v: bool) {
        (*this).flags = BitField::<bool, 1, 1, u8>::update::<
            { BitField::<bool, 1, 1, u8>::MASK_BOOL },
            { BIT_FIELD_SHIFT_1 },
            0,
        >((*this).flags, v);
    }

    #[inline]
    pub unsafe fn next_free(this: *const Self) -> u16 { (*this).next_free_index }

    #[inline]
    pub unsafe fn set_next_free(this: *mut Self, next_free_index: u16) { (*this).next_free_index = next_free_index; }

    #[inline]
    pub unsafe fn set_markbit(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).is_marked.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn markbit(this: *const Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).is_marked.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn clear_markbit(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).is_marked.base,
            false,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn has_old_host(this: *const Self) -> bool {
        BitField::<bool, 4, 1, u8>::decode::<{ BitField::<bool, 4, 1, u8>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_has_old_host(this: *mut Self, v: bool) {
        (*this).flags = BitField::<bool, 4, 1, u8>::update::<
            { BitField::<bool, 4, 1, u8>::MASK_BOOL },
            { BIT_FIELD_SHIFT_4 },
            0,
        >((*this).flags, v);
    }

    #[inline]
    pub unsafe fn set_raw_object_atomic(this: *mut Self, value: usize) {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*(&raw mut (*this).object as *mut atomic<usize, AtomicBaseTrue<usize>>)).base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_raw_object_non_atomic(this: *mut Self, value: usize) { (*this).object = value; }

    #[inline]
    pub unsafe fn raw_object(this: *const Self) -> usize { (*this).object }

    #[inline]
    pub unsafe fn object(this: *const Self) -> TaggedObject { TaggedObject::with_o((*this).object) }

    #[inline]
    pub unsafe fn location(this: *mut Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).object)
    }
}

// TracedNode should not take more than 2 words.
const _: () = assert!(size_of::<TracedNode>() <= (2 * SYSTEM_POINTER_SIZE) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock {
    pub overall_list_node: TracedNodeBlockListNode,
    pub usable_list_node: TracedNodeBlockListNode,
    pub young_list_node: TracedNodeBlockListNode,
    pub traced_handles: *mut TracedHandles,
    pub used: u16,
    pub capacity: u16,
    pub first_free_node: u16,
    pub locally_freed: u16,
    pub reprocess: bool,
}
const _: () = assert!(TracedNodeBlock::MIN_CAPACITY <= TracedNodeBlock::MAX_CAPACITY);
const _: () = assert!(TracedNodeBlock::INVALID_FREE_LIST_NODE_INDEX as usize > TracedNodeBlock::MAX_CAPACITY);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeIteratorImpl {
    pub block: *mut TracedNodeBlock,
    pub current_index: u16,
}

impl NodeIteratorImpl {
    #[inline]
    pub unsafe fn new(block: *mut TracedNodeBlock) -> Self { Self { block, current_index: 0 } }

    #[inline]
    pub unsafe fn with_current_index(block: *mut TracedNodeBlock, current_index: u16) -> Self {
        Self { block, current_index }
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut TracedNode {
        TracedNodeBlock::at_mut((*this).block, (*this).current_index)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, rhs: *const Self) -> bool {
        (*rhs).block == (*this).block && (*rhs).current_index == (*this).current_index
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, rhs: *const Self) -> bool { !Self::eq(this, rhs) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current_index = (*this).current_index.wrapping_add(1);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlockListNode {
    pub prev: *mut *mut TracedNodeBlock,
    pub next: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlockBaseListTraits<ConcreteTraits> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ConcreteTraits>,
}

impl<ConcreteTraits: Copy> TracedNodeBlockBaseListTraits<ConcreteTraits> {
    #[inline]
    pub unsafe fn prev(tnb: *mut TracedNodeBlock) -> *mut *mut *mut TracedNodeBlock
    where
        ConcreteTraits: GetListNode,
    {
        &raw mut (*<ConcreteTraits as GetListNode>::get_list_node(tnb)).prev
    }

    #[inline]
    pub unsafe fn next(tnb: *mut TracedNodeBlock) -> *mut *mut TracedNodeBlock
    where
        ConcreteTraits: GetListNode,
    {
        &raw mut (*<ConcreteTraits as GetListNode>::get_list_node(tnb)).next
    }

    #[inline]
    pub unsafe fn non_empty(tnb: *mut TracedNodeBlock) -> bool { !tnb.is_null() }

    #[inline]
    pub unsafe fn in_use(tnb: *const TracedNodeBlock) -> bool
    where
        ConcreteTraits: GetListNode,
    {
        !(*Self::prev(tnb as *mut TracedNodeBlock)).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverallListTraits {
    pub _empty: u8,
}

impl OverallListTraits {
    #[inline]
    pub unsafe fn get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode {
        &raw mut (*tnb).overall_list_node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsableListTraits {
    pub _empty: u8,
}

impl UsableListTraits {
    #[inline]
    pub unsafe fn get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode {
        &raw mut (*tnb).usable_list_node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungListTraits {
    pub _empty: u8,
}

impl YoungListTraits {
    #[inline]
    pub unsafe fn get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode {
        &raw mut (*tnb).young_list_node
    }
}

impl TracedNodeBlockListNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { prev: std::ptr::null_mut::<*mut TracedNodeBlock>(), next: std::ptr::null_mut::<TracedNodeBlock>() }
    }
}

impl TracedNodeBlock {
    pub const MIN_CAPACITY: usize = 256;

    pub const MAX_CAPACITY: usize = (u16::MAX as i32 - 1) as usize;

    pub const INVALID_FREE_LIST_NODE_INDEX: u16 = 65535;

    #[inline]
    pub unsafe fn at_mut(this: *mut Self, index: u16) -> *mut TracedNode {
        (this.add(1) as *mut TracedNode).offset(index as isize)
    }

    #[inline]
    pub unsafe fn at(this: *const Self, index: u16) -> *const TracedNode { Self::at_mut(this as *mut Self, index) }

    #[inline]
    pub unsafe fn nodes_begin_address(this: *const Self) -> *const rt::c_void { Self::at(this, 0) as *const rt::c_void }

    #[inline]
    pub unsafe fn nodes_end_address(this: *const Self) -> *const rt::c_void {
        Self::at(this, (*this).capacity) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn traced_handles(this: *const Self) -> *mut TracedHandles { (*this).traced_handles }

    #[inline]
    pub unsafe fn begin(ret: *mut NodeIteratorImpl, this: *mut Self) { *ret = NodeIteratorImpl::new(this); }

    #[inline]
    pub unsafe fn end(ret: *mut NodeIteratorImpl, this: *mut Self) {
        *ret = NodeIteratorImpl::with_current_index(this, (*this).capacity);
    }

    #[inline]
    pub unsafe fn is_full(this: *const Self) -> bool { (*this).used == (*this).capacity }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).used == 0 }

    #[inline]
    pub unsafe fn used(this: *const Self) -> usize { (*this).used as usize }

    #[inline]
    pub unsafe fn size_bytes(this: *const Self) -> usize {
        size_of::<Self>() + (*this).capacity as usize * size_of::<TracedNode>()
    }

    #[inline]
    pub unsafe fn in_young_list(this: *const Self) -> bool {
        TracedNodeBlockBaseListTraits::<YoungListTraits>::in_use(this)
    }

    #[inline]
    pub unsafe fn needs_reprocessing(this: *const Self) -> bool { (*this).reprocess }

    #[inline]
    pub unsafe fn set_reprocessing(this: *mut Self, value: bool) { (*this).reprocess = value; }

    #[inline]
    pub unsafe fn set_locally_freed(this: *mut Self, count: u16) { (*this).locally_freed = count; }

    #[inline]
    pub unsafe fn consume_locally_freed(this: *mut Self) -> u16 {
        let locally_freed = (*this).locally_freed;
        (*this).locally_freed = 0;
        locally_freed
    }
}

pub trait GetListNode: Sized {
    unsafe fn get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode;
}

impl<ConcreteTraits: Copy> PrevWithTnb<*mut TracedNodeBlock> for TracedNodeBlockBaseListTraits<ConcreteTraits>
where
    ConcreteTraits: GetListNode,
{
    #[inline(always)]
    unsafe fn prev(tnb: *mut TracedNodeBlock) -> *mut *mut *mut TracedNodeBlock {
        TracedNodeBlockBaseListTraits::<ConcreteTraits>::prev(tnb)
    }
}

impl<ConcreteTraits: Copy> NextWithTnb<*mut TracedNodeBlock> for TracedNodeBlockBaseListTraits<ConcreteTraits>
where
    ConcreteTraits: GetListNode,
{
    #[inline(always)]
    unsafe fn next(tnb: *mut TracedNodeBlock) -> *mut *mut TracedNodeBlock {
        TracedNodeBlockBaseListTraits::<ConcreteTraits>::next(tnb)
    }
}

impl<ConcreteTraits: Copy> NonEmpty<*mut TracedNodeBlock> for TracedNodeBlockBaseListTraits<ConcreteTraits> {
    #[inline(always)]
    unsafe fn non_empty(tnb: *mut TracedNodeBlock) -> bool {
        TracedNodeBlockBaseListTraits::<ConcreteTraits>::non_empty(tnb)
    }
}

rt::forward!(OverallListTraits as GetListNode: get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode = Self::get_list_node);
rt::forward!(UsableListTraits as GetListNode: get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode = Self::get_list_node);
rt::forward!(YoungListTraits as GetListNode: get_list_node(tnb: *mut TracedNodeBlock) -> *mut TracedNodeBlockListNode = Self::get_list_node);

/// TracedHandles hold handles that must go through cppgc's tracing methods. The
/// handles do otherwise not keep their pointees alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedHandles {
    pub blocks: DoublyThreadedList<*mut TracedNodeBlock, OverallListTraits>,
    pub num_blocks: usize,
    pub usable_blocks: DoublyThreadedList<*mut TracedNodeBlock, UsableListTraits>,
    pub young_blocks: DoublyThreadedList<*mut TracedNodeBlock, YoungListTraits>,
    pub num_young_blocks: usize,
    /// Fully empty blocks that are neither referenced from any stale references in
    /// destructors nor from young nodes.
    pub empty_blocks: vector<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>,
    pub isolate: *mut Isolate,
    pub is_marking: bool,
    pub is_sweeping_on_mutator_thread: bool,
    pub is_processing_weakness: bool,
    pub used_nodes: usize,
    pub block_size_bytes: usize,
    pub disable_block_handling_on_free: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkMode {
    OnlyYoung,
    All,
}

impl TracedHandles {
    #[inline]
    pub unsafe fn used_node_count(this: *const Self) -> usize { (*this).used_nodes }

    #[inline]
    pub unsafe fn total_size_bytes(this: *const Self) -> usize { (*this).block_size_bytes }

    #[inline]
    pub unsafe fn used_size_bytes(this: *const Self) -> usize {
        size_of::<TracedNode>().wrapping_mul((*this).used_nodes)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesNodeScanner {
    pub traced_node_bounds: VectorVoid,
}

impl ConservativeTracedHandlesNodeScanner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorVoid::destroy(&raw mut (*this).traced_node_bounds); }
}

impl TracedNodeBlock {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn allocate_node(this: *mut Self) -> *mut TracedNode {
        let node = Self::at_mut(this, (*this).first_free_node);
        (*this).first_free_node = TracedNode::next_free(node);
        (*this).used = (*this).used.wrapping_add(1);
        node
    }
}

impl TracedHandles {
    #[inline(always)]
    pub unsafe fn allocate_node(this: *mut Self) -> pair<*mut TracedNodeBlock, *mut TracedNode> {
        if DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::empty::<
            TracedNodeBlockBaseListTraits<UsableListTraits>,
        >(&raw const (*this).usable_blocks)
        {
            return Self::refill_and_allocate_node(this);
        }
        Self::allocate_node_unchecked(this)
    }

    #[inline(always)]
    pub unsafe fn allocate_node_unchecked(this: *mut Self) -> pair<*mut TracedNodeBlock, *mut TracedNode> {
        let block =
            DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::front(&raw const (*this).usable_blocks);
        let node = TracedNodeBlock::allocate_node(block);
        if TracedNodeBlock::is_full(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::remove::<
                TracedNodeBlockBaseListTraits<UsableListTraits>,
            >(block);
        }
        (*this).used_nodes = (*this).used_nodes.wrapping_add(1);
        make_pair::<*mut TracedNodeBlock, *mut TracedNode>(block, node)
    }

    #[inline(always)]
    pub unsafe fn needs_tracking_in_young_nodes(
        this: *const Self,
        object: TaggedObject,
        node: *mut TracedNode,
    ) -> bool {
        HeapLayout::in_young_generation(object)
    }

    #[inline(always)]
    pub unsafe fn get_cpp_heap_if_unified_young_gc(this: *const Self, isolate: *mut Isolate) -> *mut CppHeap {
        // TODO(v8:13475) Consider removing this check when unified-young-gen becomes
        // default.
        if !V8_FLAGS.cppgc_young_generation.to_bool() {
            return std::ptr::null_mut::<CppHeap>();
        }
        let cpp_heap = CppHeap::from(Heap::cpp_heap(Isolate::heap_mut(isolate)));
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            return cpp_heap;
        }
        std::ptr::null_mut::<CppHeap>()
    }

    #[inline(always)]
    pub unsafe fn is_cpp_gc_host_old(this: *const Self, cpp_heap: *mut CppHeap, host: usize) -> bool {
        let host_ptr = host as *mut rt::c_void;
        let page = BasePage::from_inner_address_mut(cpp_heap as *const HeapBase, host_ptr);
        // TracedReference may be created on stack, in which case assume it's young
        // and doesn't need to be remembered, since it'll anyway be scanned.
        if page.is_null() {
            return false;
        }
        !HeapObjectHeader::is_young(BasePage::object_header_from_inner_address_mut::<{ AccessMode::Atomic as u8 }>(
            page, host_ptr,
        ))
    }

    #[inline(always)]
    pub unsafe fn needs_to_be_remembered(
        this: *const Self,
        object: TaggedObject,
        node: *mut TracedNode,
        slot: *mut usize,
        store_mode: TracedReferenceStoreMode,
    ) -> bool {
        let cpp_heap = Self::get_cpp_heap_if_unified_young_gc(this, (*this).isolate);
        if cpp_heap.is_null() {
            return false;
        }
        if matches!(store_mode, TracedReferenceStoreMode::InitializingStore) {
            // Don't record initializing stores.
            return false;
        }
        if (*this).is_marking {
            // If marking is in progress, the marking barrier will be issued later.
            return false;
        }
        if !HeapLayout::in_young_generation(object) {
            return false;
        }
        Self::is_cpp_gc_host_old(this, cpp_heap, slot as usize)
    }
}

impl TracedNode {
    /// Publishes all internal state to be consumed by other threads.
    #[inline(always)]
    pub unsafe fn publish(
        this: *mut Self,
        object: TaggedObject,
        needs_young_bit_update: bool,
        needs_black_allocation: bool,
        has_old_host: bool,
        is_droppable_value: bool,
    ) -> FullObjectSlot {
        (*this).flags = (((needs_young_bit_update as i32) << BIT_FIELD_SHIFT_1)
            | ((has_old_host as i32) << BIT_FIELD_SHIFT_4)
            | ((is_droppable_value as i32) << BIT_FIELD_SHIFT_3)
            | (1 << BIT_FIELD_SHIFT_0)) as u8;
        if needs_black_allocation {
            Self::set_markbit(this);
        }
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*(&raw mut (*this).object as *mut atomic<usize, AtomicBaseTrue<usize>>)).base.base,
            object.base.ptr(),
            MEMORY_ORDER_RELEASE,
        );
        FullObjectSlot::with_ptr_ptr(&raw const (*this).object)
    }
}

impl TracedHandles {
    #[inline(always)]
    pub unsafe fn create(
        this: *mut Self,
        value: usize,
        slot: *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> FullObjectSlot {
        let object = TaggedObject::with_o(value);
        let pair { first: block, second: node } = Self::allocate_node(this);
        let needs_young_bit_update = Self::needs_tracking_in_young_nodes(this, object, node);
        let has_old_host = Self::needs_to_be_remembered(this, object, node, slot, store_mode);
        let needs_black_allocation =
            (*this).is_marking && !matches!(store_mode, TracedReferenceStoreMode::InitializingStore);
        let is_droppable = matches!(reference_handling, TracedReferenceHandling::Droppable);
        let result_slot = TracedNode::publish(
            node,
            object,
            needs_young_bit_update,
            needs_black_allocation,
            has_old_host,
            is_droppable,
        );
        // Write barrier and young node tracking may be reordered, so move them below
        // `publish()`.
        if needs_young_bit_update && !TracedNodeBlock::in_young_list(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::push_front::<
                TracedNodeBlockBaseListTraits<YoungListTraits>,
            >(&raw mut (*this).young_blocks, block);
            (*this).num_young_blocks = (*this).num_young_blocks.wrapping_add(1);
        }
        if needs_black_allocation {
            WriteBarrier::marking_from_traced_handle(object);
        }
        result_slot
    }
}

impl TracedNode {
    pub unsafe fn construct(this: *mut Self, index: u16, next_free_index: u16) {
        (*this).object = NULL_ADDRESS;
        (*this).next_free_index = next_free_index;
        (*this).index = index;
        (*this).flags = 0;
        (*this).is_marked = AtomicBool::from_d(false);
        // TracedNode size should stay within 2 words.
        const { assert!(size_of::<Self>() <= (2 * SYSTEM_POINTER_SIZE) as usize) };
    }

    pub unsafe fn release(this: *mut Self, zap_value: usize) {
        // Clear all flags.
        (*this).flags = 0;
        Self::clear_markbit(this);
        Self::set_raw_object_non_atomic(this, zap_value);
    }
}

impl TracedNodeBlock {
    pub unsafe fn create(traced_handles: *mut TracedHandles) -> *mut Self {
        const { assert!(align_of::<Self>() >= align_of::<TracedNode>()) };
        const {
            assert!(
                size_of::<Self>() % align_of::<TracedNode>() == 0,
                "TracedNodeBlock size is used to auto-align node FAM storage."
            )
        };
        let min_wanted_size: usize = size_of::<Self>() + size_of::<TracedNode>() * Self::MIN_CAPACITY;
        let raw_result = allocate_at_least(min_wanted_size);
        let capacity =
            (raw_result.count.wrapping_sub(size_of::<Self>()) / size_of::<TracedNode>()).min(Self::MAX_CAPACITY);
        let _cmp = cmp_lt_impl_lhs_u16(capacity, u16::MAX);
        rt::check!(_cmp, v8_fatal, c"capacity < std::numeric_limits<TracedNode::IndexType>::max()");
        let result = make_pair_2::<*mut i8, usize>(raw_result.ptr, capacity);
        let p = result.first as *mut Self;
        Self::construct(p, traced_handles, result.second as u16);
        p
    }

    pub unsafe fn delete(block: *mut Self) { rt::free(block as *mut rt::c_void); }

    pub unsafe fn construct(this: *mut Self, traced_handles: *mut TracedHandles, capacity: u16) {
        (*this).overall_list_node = TracedNodeBlockListNode::new();
        (*this).usable_list_node = TracedNodeBlockListNode::new();
        (*this).young_list_node = TracedNodeBlockListNode::new();
        (*this).traced_handles = traced_handles;
        (*this).used = 0;
        (*this).capacity = capacity;
        (*this).first_free_node = 0;
        (*this).locally_freed = 0;
        (*this).reprocess = false;
        let mut i: u16 = 0;
        while (i as i32) < (*this).capacity as i32 - 1 {
            TracedNode::construct(Self::at_mut(this, i), i, i.wrapping_add(1));
            i += 1;
        }
        TracedNode::construct(
            Self::at_mut(this, (*this).capacity.wrapping_sub(1)),
            (*this).capacity.wrapping_sub(1),
            Self::INVALID_FREE_LIST_NODE_INDEX,
        );
    }

    pub unsafe fn from_mut(node: *mut TracedNode) -> *mut Self {
        let first_node = node.offset((TracedNode::index(node) as isize).wrapping_neg());
        (first_node as usize).wrapping_sub(size_of::<Self>()) as *mut Self
    }

    pub unsafe fn from(node: *const TracedNode) -> *const Self { Self::from_mut(node as *mut TracedNode) }

    pub unsafe fn free_node(this: *mut Self, node: *mut TracedNode, zap_value: usize) {
        TracedNode::release(node, zap_value);
        TracedNode::set_next_free(node, (*this).first_free_node);
        (*this).first_free_node = TracedNode::index(node);
        (*this).used = (*this).used.wrapping_sub(1);
    }
}

pub unsafe fn set_slot_thread_safe(slot: *mut *mut usize, val: *mut usize, order: memory_order) {
    __atomic_base::<*mut usize, __cxx_atomic_base_impl<*mut usize>>::store(
        slot as *mut __atomic_base<*mut usize, __cxx_atomic_base_impl<*mut usize>>,
        val,
        order,
    );
}

impl TracedHandles {
    #[inline(never)]
    pub unsafe fn refill_usable_node_blocks(this: *mut Self) {
        let block: *mut TracedNodeBlock;
        if vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::empty(&raw const (*this).empty_blocks) {
            block = TracedNodeBlock::create(this);
            (*this).block_size_bytes = (*this).block_size_bytes.wrapping_add(TracedNodeBlock::size_bytes(block));
        } else {
            block = *vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::back_mut(
                &raw mut (*this).empty_blocks,
            );
            vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::pop_back(&raw mut (*this).empty_blocks);
        }
        DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::push_front::<
            TracedNodeBlockBaseListTraits<UsableListTraits>,
        >(&raw mut (*this).usable_blocks, block);
        DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::push_front::<
            TracedNodeBlockBaseListTraits<OverallListTraits>,
        >(&raw mut (*this).blocks, block);
        (*this).num_blocks = (*this).num_blocks.wrapping_add(1);
    }

    #[inline(never)]
    pub unsafe fn refill_and_allocate_node(this: *mut Self) -> pair<*mut TracedNodeBlock, *mut TracedNode> {
        Self::refill_usable_node_blocks(this);
        Self::allocate_node_unchecked(this)
    }

    pub unsafe fn free_node(this: *mut Self, node: *mut TracedNode, zap_value: usize) {
        let block = TracedNodeBlock::from_mut(node);
        if (*this).disable_block_handling_on_free {
            // The list of blocks and used nodes will be updated separately.
            TracedNodeBlock::free_node(block, node, zap_value);
            return;
        }
        if TracedNodeBlock::is_full(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::push_front::<
                TracedNodeBlockBaseListTraits<UsableListTraits>,
            >(&raw mut (*this).usable_blocks, block);
        }
        TracedNodeBlock::free_node(block, node, zap_value);
        if TracedNodeBlock::is_empty(block) {
            DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::remove::<
                TracedNodeBlockBaseListTraits<UsableListTraits>,
            >(block);
            DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::remove::<
                TracedNodeBlockBaseListTraits<OverallListTraits>,
            >(block);
            if TracedNodeBlock::in_young_list(block) {
                DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                (*this).num_young_blocks = (*this).num_young_blocks.wrapping_sub(1);
            }
            (*this).num_blocks = (*this).num_blocks.wrapping_sub(1);
            vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::push_back_move(
                &raw mut (*this).empty_blocks,
                block,
            );
        }
        (*this).used_nodes = (*this).used_nodes.wrapping_sub(1);
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).blocks = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::new();
        (*this).num_blocks = 0;
        (*this).usable_blocks = DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::new();
        (*this).young_blocks = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::new();
        (*this).num_young_blocks = 0;
        (*this).empty_blocks = vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::new();
        (*this).isolate = isolate;
        (*this).is_marking = false;
        (*this).is_sweeping_on_mutator_thread = false;
        (*this).is_processing_weakness = false;
        (*this).used_nodes = 0;
        (*this).block_size_bytes = 0;
        (*this).disable_block_handling_on_free = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        let mut block_size_bytes: usize = 0;
        while !DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::empty::<
            TracedNodeBlockBaseListTraits<OverallListTraits>,
        >(&raw const (*this).blocks)
        {
            let block = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::front(&raw const (*this).blocks);
            DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::pop_front(&raw mut (*this).blocks);
            block_size_bytes = block_size_bytes.wrapping_add(TracedNodeBlock::size_bytes(block));
            TracedNodeBlock::delete(block);
        }
        for block in rt::values(
            vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::begin_mut(&raw mut (*this).empty_blocks)
                .__i,
            vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::end_mut(&raw mut (*this).empty_blocks).__i,
        ) {
            block_size_bytes = block_size_bytes.wrapping_add(TracedNodeBlock::size_bytes(block));
            TracedNodeBlock::delete(block);
        }
        vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::destroy(&raw mut (*this).empty_blocks);
    }

    pub unsafe fn destroy_with_node_block(this: *mut Self, node_block: *mut TracedNodeBlock, node: *mut TracedNode) {
        // If sweeping on the mutator thread is running then the handle destruction
        // may be a result of a Reset() call from a destructor. The node will be
        // reclaimed on the next cycle.
        //
        // This allows v8::TracedReference::Reset() calls from destructors on
        // objects that may be used from stack and heap.
        if (*this).is_sweeping_on_mutator_thread {
            return;
        }
        if (*this).is_marking {
            // Incremental/concurrent marking is running.
            //
            // On-heap traced nodes are released in the atomic pause in
            // `reset_dead_nodes()` when they are discovered as not marked. Eagerly clear
            // out the object here to avoid needlessly marking it from this point on.
            // The node will be reclaimed on the next cycle.
            TracedNode::set_raw_object_atomic(node, NULL_ADDRESS);
            return;
        }
        // In case marking and sweeping are off, the handle may be freed immediately.
        // Note that this includes also the case when invoking the first pass
        // callbacks during the atomic pause which requires releasing a node fully.
        Self::free_node(this, node, TRACED_HANDLE_EAGER_RESET_ZAP_VALUE);
    }
}

pub unsafe fn is_traced_handle_zap_value(value: usize) -> bool {
    let _cmp = cmp_ne_impl_usize(GLOBAL_HANDLE_ZAP_VALUE, value);
    rt::check!(_cmp, v8_fatal, c"kGlobalHandleZapValue != value");
    value == TRACED_HANDLE_EAGER_RESET_ZAP_VALUE
        || value == TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE
        || value == TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE
        || value == TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE
}

impl TracedHandles {
    pub unsafe fn copy(this: *mut Self, from_node: *const TracedNode, to: *mut *mut usize) {
        let o = Self::create(
            this,
            TracedNode::raw_object(from_node),
            to as *mut usize,
            TracedReferenceStoreMode::AssigningStore,
            TracedReferenceHandling::Default,
        );
        set_slot_thread_safe(to, o.base.location(), MEMORY_ORDER_RELEASE);
    }

    pub unsafe fn move_traced_node(
        this: *mut Self,
        from_node: *mut TracedNode,
        from: *mut *mut usize,
        to: *mut *mut usize,
    ) {
        // Deal with old "to".
        let mut to_node = TracedNode::from_location_mut(*to);
        if !(*to).is_null() {
            let to_node_block = TracedNodeBlock::from_mut(to_node);
            Self::destroy_with_node_block(this, to_node_block, to_node);
        }
        // Set "to" to "from".
        set_slot_thread_safe(to, *from, MEMORY_ORDER_RELAXED);
        to_node = from_node;
        // Deal with new "to"
        if (*this).is_marking {
            // Write barrier needs to cover node as well as object.
            TracedNode::set_markbit(to_node);
            WriteBarrier::marking_from_traced_handle(TracedNode::object(to_node));
        } else {
            let cpp_heap = Self::get_cpp_heap_if_unified_young_gc(this, (*this).isolate);
            if !cpp_heap.is_null() {
                let object_is_young_and_not_yet_recorded = !TracedNode::has_old_host(from_node)
                    && HeapLayout::in_young_generation(TracedNode::object(from_node));
                if object_is_young_and_not_yet_recorded && Self::is_cpp_gc_host_old(this, cpp_heap, to as usize) {
                    TracedNode::set_has_old_host(from_node, true);
                }
            }
        }
        set_slot_thread_safe(from, std::ptr::null_mut::<usize>(), MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn set_is_marking(this: *mut Self, value: bool) { (*this).is_marking = value; }

    pub unsafe fn set_is_sweeping_on_mutator_thread(this: *mut Self, value: bool) {
        (*this).is_sweeping_on_mutator_thread = value;
    }

    pub unsafe fn set_is_processing_weakness(this: *mut Self, value: bool) { (*this).is_processing_weakness = value; }

    pub unsafe fn get_node_bounds(ret: *mut VectorVoid, this: *const Self) {
        *ret = VectorVoid::new();
        let _block_bounds = rt::guard(ret);
        VectorVoid::reserve(ret, (*this).num_blocks);
        let mut begin = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::begin(&raw const (*this).blocks);
        let end = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::end(&raw const (*this).blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::eq_2(&raw mut begin, end) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::deref(&raw mut begin)
                as *const TracedNodeBlock;
            VectorVoid::push_back_move(
                ret,
                pair::<*const rt::c_void, *const rt::c_void>::with_u1(
                    TracedNodeBlock::nodes_begin_address(block),
                    TracedNodeBlock::nodes_end_address(block),
                ),
            );
            DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::inc::<
                TracedNodeBlockBaseListTraits<OverallListTraits>,
            >(&raw mut begin);
        }
        sort_with_comp::<
            __wrap_iter<*mut pair<*const rt::c_void, *const rt::c_void>>,
            GetNodeBoundsClosure,
            *mut pair<*const rt::c_void, *const rt::c_void>,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut pair<*const rt::c_void, *const rt::c_void>>>,
        >(VectorVoid::begin_mut(ret), VectorVoid::end_mut(ret), GetNodeBoundsClosure { _empty: 0 });
        core::mem::forget(_block_bounds);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNodeBoundsClosure {
    pub _empty: u8,
}

impl GetNodeBoundsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        pair1: pair<*const rt::c_void, *const rt::c_void>,
        pair2: pair<*const rt::c_void, *const rt::c_void>,
    ) -> bool {
        pair1.first < pair2.first
    }
}

rt::forward!(GetNodeBoundsClosure as CallWithOps<pair<*const rt::c_void, *const rt::c_void>, pair<*const rt::c_void, *const rt::c_void>, bool, pair<*const rt::c_void, *const rt::c_void>, pair<*const rt::c_void, *const rt::c_void>, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, pair1: pair<*const rt::c_void, *const rt::c_void>, pair2: pair<*const rt::c_void, *const rt::c_void>) -> bool = Self::call);

impl TracedHandles {
    /// Updates the list of young nodes that is maintained separately.
    pub unsafe fn update_list_of_young_nodes(this: *mut Self) {
        let needs_to_mark_as_old = !Self::get_cpp_heap_if_unified_young_gc(this, (*this).isolate).is_null();
        let mut it =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(
            &raw mut it,
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks),
        ) {
            let mut contains_young_node = false;
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut it);
            {
                let mut begin = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin, block);
                let mut end = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end, block);
                while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if HeapLayout::in_young_generation(TracedNode::object(node)) {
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
                    NodeIteratorImpl::inc(&raw mut begin);
                }
            }
            if contains_young_node {
                DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::inc::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(&raw mut it);
            } else {
                it = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::remove_at::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(&raw mut (*this).young_blocks, &raw mut it);
                (*this).num_young_blocks = (*this).num_young_blocks.wrapping_sub(1);
            }
        }
    }

    /// Deletes empty blocks. Sweeping must not be running.
    pub unsafe fn delete_empty_blocks(this: *mut Self) {
        // Keep one node block around for fast allocation/deallocation patterns.
        if vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::size(&raw const (*this).empty_blocks) <= 1 {
            return;
        }
        let mut i: usize = 1;
        while i < vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::size(&raw const (*this).empty_blocks)
        {
            let block = *vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::index_mut(
                &raw mut (*this).empty_blocks,
                i,
            );
            (*this).block_size_bytes = (*this).block_size_bytes.wrapping_sub(TracedNodeBlock::size_bytes(block));
            TracedNodeBlock::delete(block);
            i += 1;
        }
        vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::resize(&raw mut (*this).empty_blocks, 1);
        vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::shrink_to_fit(&raw mut (*this).empty_blocks);
    }

    pub unsafe fn reset_dead_nodes(this: *mut Self, should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>) {
        // Manual iteration as the block may be deleted in `free_node()`.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::begin(&raw const (*this).blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::eq_2(
            &raw mut it,
            DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::end(&raw const (*this).blocks),
        ) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::deref(
                &mut DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::post_inc(&raw mut it, 0),
            );
            {
                let mut begin = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin, block);
                let mut end = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end, block);
                while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin);
                        if !TracedNode::is_in_use(node) {
                            break 'next;
                        }
                        // Detect unreachable nodes first.
                        if !TracedNode::markbit(node) {
                            Self::free_node(this, node, TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE);
                            break 'next;
                        }
                        // Node was reachable. Clear the markbit for the next GC.
                        TracedNode::clear_markbit(node);
                        // TODO(v8:13141): Turn into a DCHECK after some time.
                        check!(
                            !rt::known(should_reset_handle)(
                                Isolate::heap_mut((*this).isolate),
                                rt::same_bytes(TracedNode::location(node))
                            ),
                            c"!should_reset_handle(isolate_->heap(), node->location())"
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin);
                }
            }
            if TracedNodeBlock::in_young_list(block) {
                DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                (*this).num_young_blocks = (*this).num_young_blocks.wrapping_sub(1);
            }
        }
        check!(
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::empty::<
                TracedNodeBlockBaseListTraits<YoungListTraits>,
            >(&raw const (*this).young_blocks),
            c"young_blocks_.empty()"
        );
    }

    pub unsafe fn reset_young_dead_nodes(
        this: *mut Self,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        // Manual iteration as the block may be deleted in `free_node()`.
        let mut it =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(
            &raw mut it,
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks),
        ) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(
                &mut DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::post_inc(&raw mut it, 0),
            );
            {
                let mut begin = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin, block);
                let mut end = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end, block);
                while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if !TracedNode::markbit(node) {
                            Self::free_node(this, node, TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE);
                            break 'next;
                        }
                        // Node was reachable. Clear the markbit for the next GC.
                        TracedNode::clear_markbit(node);
                        // TODO(v8:13141): Turn into a DCHECK after some time.
                        check!(
                            !rt::known(should_reset_handle)(
                                Isolate::heap_mut((*this).isolate),
                                rt::same_bytes(TracedNode::location(node))
                            ),
                            c"!should_reset_handle(isolate_->heap(), node->location())"
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin);
                }
            }
        }
    }

    pub unsafe fn supports_clearing_weak_non_live_wrappers(this: *mut Self) -> bool {
        if !V8_FLAGS.reclaim_unmodified_wrappers.to_bool() {
            return false;
        }
        if Heap::get_embedder_roots_handler(Isolate::heap_mut((*this).isolate)).is_null() {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessor<Derived> {
    pub heap: *mut Heap,
    pub young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, YoungListTraits>,
    pub num_young_blocks: usize,
    pub trace_id: usize,
    pub processed_young_blocks: atomic<usize, AtomicBaseTrue<usize>>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessorJob<Derived> {
    pub base: JobTask,
    pub derived: *mut Derived,
}

impl ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn new(derived: *mut ClearWeaknessProcessor) -> Self {
        let mut this = Self { base: JobTask::new(), derived };
        this.base.vptr = rt::table!(PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_CLEAR_WEAKNESS_PROCESSOR_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_by_pointer(this: *mut Self, delegate: *mut JobDelegate) {
        Self::run::<
            { ClearWeaknessProcessor::MAIN_THREAD_SCOPE as u32 },
            { ClearWeaknessProcessor::BACKGROUND_THREAD_SCOPE as u32 },
        >(this, delegate)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_max_concurrency_by_pointer(this: *const Self, worker_count: usize) -> usize {
        Self::get_max_concurrency(this, worker_count)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

impl ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn new(derived: *mut ComputeWeaknessProcessor) -> Self {
        let mut this = Self { base: JobTask::new(), derived };
        this.base.vptr = rt::table!(PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_COMPUTE_WEAKNESS_PROCESSOR_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_by_pointer(this: *mut Self, delegate: *mut JobDelegate) {
        Self::run::<
            { ComputeWeaknessProcessor::MAIN_THREAD_SCOPE as u32 },
            { ComputeWeaknessProcessor::BACKGROUND_THREAD_SCOPE as u32 },
        >(this, delegate)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_max_concurrency_by_pointer(this: *const Self, worker_count: usize) -> usize {
        Self::get_max_concurrency(this, worker_count)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

impl<Derived: Copy> ParallelWeakHandlesProcessorJob<Derived> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run<const N: u32, const M: u32>(this: *mut Self, delegate: *mut JobDelegate)
    where
        Derived: ProcessBlock<true> + ProcessBlock<false>,
    {
        if JobDelegate::is_joining_thread(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(ParallelWeakHandlesProcessor::<Derived>::heap(
                    (*this).derived as *const ParallelWeakHandlesProcessor<Derived>,
                )),
                ScopeId::from_raw(N),
                ThreadKind::Main,
            ));
            // is_main_thread=
            Self::run_impl::<true>(this, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(ParallelWeakHandlesProcessor::<Derived>::heap(
                    (*this).derived as *const ParallelWeakHandlesProcessor<Derived>,
                )),
                ScopeId::from_raw(M),
                ThreadKind::Background,
            ));
            // is_main_thread=
            Self::run_impl::<false>(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let processed_young_blocks = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>))
                .processed_young_blocks
                .base
                .base,
            MEMORY_ORDER_RELAXED,
        );
        if (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>)).num_young_blocks < processed_young_blocks
        {
            return 0;
        }
        if !V8_FLAGS.parallel_reclaim_unmodified_wrappers.to_bool() {
            return 1;
        }
        let blocks_left = (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>))
            .num_young_blocks
            .wrapping_sub(processed_young_blocks);
        let max_parallel_tasks: usize = 3;
        let blocks_per_task: usize = 8;
        let wanted_tasks = blocks_left.wrapping_add(8 - 1) / blocks_per_task;
        max_parallel_tasks.min(wanted_tasks)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run_impl<const IS_MAIN_THREAD: bool>(this: *mut Self, delegate: *mut JobDelegate)
    where
        Derived: ProcessBlock<IS_MAIN_THREAD>,
    {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::<Derived>::heap(
                (*this).derived as *const ParallelWeakHandlesProcessor<Derived>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(
            (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>)).young_blocks,
        );
        let mut current: usize = 0;
        let mut index = AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>)).processed_young_blocks.base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        while index < (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>)).num_young_blocks {
            while current < index {
                DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::post_inc(&raw mut it, 0);
                current += 1;
            }
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut it);
            <Derived as ProcessBlock<IS_MAIN_THREAD>>::process_block((*this).derived, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if JobDelegate::should_yield(delegate) {
                return;
            }
            index = AtomicBaseTrue::<usize>::fetch_add(
                &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<Derived>)).processed_young_blocks.base,
                1,
                MEMORY_ORDER_RELAXED,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ParallelWeakHandlesProcessorJobVtable<Derived>)).delete)(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessorJobVtable<Derived> {
    pub destroy: unsafe fn(*mut ParallelWeakHandlesProcessorJob<Derived>),
    pub delete: unsafe fn(*mut ParallelWeakHandlesProcessorJob<Derived>),
    pub run: unsafe fn(*mut ParallelWeakHandlesProcessorJob<Derived>, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ParallelWeakHandlesProcessorJob<Derived>, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_CLEAR_WEAKNESS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessorJobVtable<ClearWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParallelWeakHandlesProcessorJobVtable::<ClearWeaknessProcessor> {
        destroy: ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::destroy,
        delete: |p0| unsafe {
            ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::run_by_pointer,
        get_max_concurrency: ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::get_max_concurrency_by_pointer,
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub static PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_COMPUTE_WEAKNESS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessorJobVtable<ComputeWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParallelWeakHandlesProcessorJobVtable::<ComputeWeaknessProcessor> {
        destroy: ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::destroy,
        delete: |p0| unsafe {
            ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::run_by_pointer,
        get_max_concurrency:
            ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::get_max_concurrency_by_pointer,
    },
},));

impl<Derived: Copy> ParallelWeakHandlesProcessor<Derived> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, YoungListTraits>,
        num_young_blocks: usize,
    ) {
        (*this).heap = heap;
        (*this).young_blocks = young_blocks;
        (*this).num_young_blocks = num_young_blocks;
        (*this).trace_id = this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize;
        (*this).processed_young_blocks = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self)
    where
        unique_ptr<ParallelWeakHandlesProcessorJob<Derived>, default_delete<ParallelWeakHandlesProcessorJob<Derived>>>:
            rt::Destroy,
        ParallelWeakHandlesProcessorJob<Derived>: New<Derived>,
        Derived: RunValue,
    {
        JobHandle::join(
            rt::scoped(Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserBlocking,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<
                        ParallelWeakHandlesProcessorJob<Derived>,
                        default_delete<ParallelWeakHandlesProcessorJob<Derived>>,
                    >,
                    ParallelWeakHandlesProcessorJob<Derived>,
                >(
                    &mut rt::scoped(make_unique::<
                        ParallelWeakHandlesProcessorJob<Derived>,
                        unique_ptr<
                            ParallelWeakHandlesProcessorJob<Derived>,
                            default_delete<ParallelWeakHandlesProcessorJob<Derived>>,
                        >,
                    >(<ParallelWeakHandlesProcessorJob<Derived> as New<
                        Derived,
                    >>::new(this as *mut Derived)))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: <Derived as RunValue>::value().p() }),
            ))
            .0
            .arrow(),
        );
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> Delete<(), (), ()> for ParallelWeakHandlesProcessorJob<Derived> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { ParallelWeakHandlesProcessorJob::<Derived>::delete(this) }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> as New<ClearWeaknessProcessor>: new(derived: *mut ClearWeaknessProcessor) -> Self = ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::new);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> as New<ComputeWeaknessProcessor>: new(derived: *mut ComputeWeaknessProcessor) -> Self = ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::new);

#[cfg(not(feature = "libv8.so"))]
pub trait ProcessBlock<const IS_MAIN_THREAD: bool>: Sized {
    unsafe fn process_block(this: *mut Self, block: *mut TracedNodeBlock);
}

#[cfg(not(feature = "libv8.so"))]
pub trait New<Derived>: Sized {
    unsafe fn new(derived: *mut Derived) -> Self;
}

#[cfg(not(feature = "libv8.so"))]
pub trait RunValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeWeaknessProcessor {
    pub base: ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
}

impl ComputeWeaknessProcessor {
    pub const MAIN_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;

    pub const BACKGROUND_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, YoungListTraits>,
        num_young_blocks: usize,
    ) {
        ParallelWeakHandlesProcessor::<Self>::construct(
            this as *mut ParallelWeakHandlesProcessor<Self>,
            heap,
            young_blocks,
            num_young_blocks,
        );
    }

    #[inline]
    pub unsafe fn process_block(this: *mut Self, block: *mut TracedNodeBlock) {
        {
            let mut begin = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin, block);
            let mut end = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end, block);
            while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                'next: {
                    let node = NodeIteratorImpl::deref(&raw mut begin);
                    if !TracedNode::is_in_young_list(node) {
                        break 'next;
                    }
                    if TracedNode::is_droppable(node) && JSObject::is_unmodified_api_object(TracedNode::location(node))
                    {
                        TracedNode::set_weak(node, true);
                    }
                }
                NodeIteratorImpl::inc(&raw mut begin);
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: bool> ProcessBlock<N> for ComputeWeaknessProcessor {
    #[inline(always)]
    unsafe fn process_block(this: *mut Self, block: *mut TracedNodeBlock) {
        ComputeWeaknessProcessor::process_block(this, block)
    }
}

impl TracedHandles {
    /// Computes whether young weak objects should be considered roots for young
    /// generation garbage collections  or just be treated weakly. Per default
    /// objects are considered as roots. Objects are treated not as root when both
    /// - `JSObject::is_unmodified_api_object` returns true;
    /// - the `EmbedderRootsHandler` also does not consider them as roots;
    pub unsafe fn compute_weakness_for_young_objects(this: *mut Self) {
        if !Self::supports_clearing_weak_non_live_wrappers(this) {
            return;
        }
        rt::local!(
            job = ComputeWeaknessProcessor::construct(
                Isolate::heap_mut((*this).isolate),
                &raw mut (*this).young_blocks,
                (*this).num_young_blocks
            )
        );
        ParallelWeakHandlesProcessor::<ComputeWeaknessProcessor>::run(
            job as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeaknessProcessor {
    pub base: ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
    pub visitor: *mut RootVisitor,
    pub handler: *mut EmbedderRootsHandler,
    pub should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
}

impl ClearWeaknessProcessor {
    pub const MAIN_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_TRACED_HANDLES_RESET_PARALLEL;

    pub const BACKGROUND_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        young_blocks: *mut DoublyThreadedList<*mut TracedNodeBlock, YoungListTraits>,
        num_young_blocks: usize,
        heap: *mut Heap,
        visitor: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        ParallelWeakHandlesProcessor::<Self>::construct(
            this as *mut ParallelWeakHandlesProcessor<Self>,
            heap,
            young_blocks,
            num_young_blocks,
        );
        (*this).visitor = visitor;
        (*this).handler = Heap::get_embedder_roots_handler(heap);
        (*this).should_reset_handle = should_reset_handle;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn process_block_no_is_main_thread(this: *mut Self, block: *mut TracedNodeBlock) {
        let saved_used_nodes_in_block = TracedNodeBlock::used(block);
        {
            let mut begin = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin, block);
            let mut end = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end, block);
            while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                'next: {
                    let node = NodeIteratorImpl::deref(&raw mut begin);
                    if !TracedNode::is_weak(node) {
                        break 'next;
                    }
                    let should_reset: bool = rt::known((*this).should_reset_handle)(
                        ParallelWeakHandlesProcessor::<Self>::heap(this as *const ParallelWeakHandlesProcessor<Self>),
                        rt::same_bytes(TracedNode::location(node)),
                    );
                    if should_reset {
                        let mut slot = TracedNode::location(node);
                        let node_cleared = EmbedderRootsHandler::dyn_try_reset_root(
                            (*this).handler,
                            &raw mut slot as *const TracedReference<Value>,
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            TracedNode::set_raw_object_non_atomic(node, TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        } else {
                            TracedNodeBlock::set_reprocessing(block, true);
                        }
                    } else {
                        TracedNode::set_weak(node, false);
                        if !(*this).visitor.is_null() {
                            RootVisitor::dyn_visit_root_pointer(
                                (*this).visitor,
                                Root::TracedHandles,
                                std::ptr::null::<i8>(),
                                TracedNode::location(node),
                            );
                        }
                    }
                }
                NodeIteratorImpl::inc(&raw mut begin);
            }
        }
        TracedNodeBlock::set_locally_freed(
            block,
            saved_used_nodes_in_block.wrapping_sub(TracedNodeBlock::used(block)) as u16,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn process_block_is_main_thread(this: *mut Self, block: *mut TracedNodeBlock) {
        let saved_used_nodes_in_block = TracedNodeBlock::used(block);
        {
            let mut begin = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin, block);
            let mut end = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end, block);
            while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                'next: {
                    let node = NodeIteratorImpl::deref(&raw mut begin);
                    if !TracedNode::is_weak(node) {
                        break 'next;
                    }
                    let should_reset: bool = rt::known((*this).should_reset_handle)(
                        ParallelWeakHandlesProcessor::<Self>::heap(this as *const ParallelWeakHandlesProcessor<Self>),
                        rt::same_bytes(TracedNode::location(node)),
                    );
                    if should_reset {
                        let mut slot = TracedNode::location(node);
                        let node_cleared = true;
                        EmbedderRootsHandler::reset_root(
                            (*this).handler,
                            &raw mut slot as *const TracedReference<Value>,
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            TracedNode::set_raw_object_non_atomic(node, TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        } else {
                            TracedNodeBlock::set_reprocessing(block, true);
                        }
                    } else {
                        TracedNode::set_weak(node, false);
                        if !(*this).visitor.is_null() {
                            RootVisitor::dyn_visit_root_pointer(
                                (*this).visitor,
                                Root::TracedHandles,
                                std::ptr::null::<i8>(),
                                TracedNode::location(node),
                            );
                        }
                    }
                }
                NodeIteratorImpl::inc(&raw mut begin);
            }
        }
        TracedNodeBlock::set_locally_freed(
            block,
            saved_used_nodes_in_block.wrapping_sub(TracedNodeBlock::used(block)) as u16,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClearWeaknessProcessor as ProcessBlock<false>: process_block(this: *mut Self, block: *mut TracedNodeBlock) = Self::process_block_no_is_main_thread);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClearWeaknessProcessor as ProcessBlock<true>: process_block(this: *mut Self, block: *mut TracedNodeBlock) = Self::process_block_is_main_thread);

impl TracedHandles {
    /// Processes the weak objects that have been computed in
    /// `compute_weakness_for_young_objects()`.
    pub unsafe fn process_weak_young_objects(
        this: *mut Self,
        visitor: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        if !Self::supports_clearing_weak_non_live_wrappers(this) {
            return;
        }
        let heap = Isolate::heap_mut((*this).isolate);
        // reset_root() below should not trigger allocations in CppGC.
        let cpp_heap = CppHeap::from(Heap::cpp_heap(heap));
        HeapBase::enter_disallow_gc_scope(cpp_heap as *mut HeapBase);
        HeapBase::enter_no_gc_scope(cpp_heap as *mut HeapBase);
        (*this).disable_block_handling_on_free = true;
        rt::local!(
            job = ClearWeaknessProcessor::construct(
                &raw mut (*this).young_blocks,
                (*this).num_young_blocks,
                heap,
                visitor,
                should_reset_handle
            )
        );
        ParallelWeakHandlesProcessor::<ClearWeaknessProcessor>::run(
            job as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
        );
        (*this).disable_block_handling_on_free = false;
        // Post processing on block level.
        let mut it =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(
            &raw mut it,
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks),
        ) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut it);
            // Avoid iterator invalidation by incrementing iterator here before a block
            // is possible removed below.
            DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::post_inc(&raw mut it, 0);
            // Freeing a node will not make the block fuller, so is_full() should mean
            // that the block was already not usable before freeing.
            check_implies!(
                TracedNodeBlock::is_full(block),
                !DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::contains(
                    &raw const (*this).usable_blocks,
                    block
                ),
                c"block->IsFull() implies !usable_blocks_.Contains(block)"
            );
            if !TracedNodeBlock::is_full(block) && !TracedNodeBlock::is_empty(block) {
                // A block is usable but may have been full before. Check if we need to
                // add it to the usable blocks.
                if !DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::contains(
                    &raw const (*this).usable_blocks,
                    block,
                ) {
                    DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::push_front::<
                        TracedNodeBlockBaseListTraits<UsableListTraits>,
                    >(&raw mut (*this).usable_blocks, block);
                }
            } else if TracedNodeBlock::is_empty(block) {
                // A non-empty block got empty during freeing. The block must not require
                // reprocessing which would mean that at least one node was not yet freed.
                if DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::contains(
                    &raw const (*this).usable_blocks,
                    block,
                ) {
                    DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::remove::<
                        TracedNodeBlockBaseListTraits<UsableListTraits>,
                    >(block);
                }
                DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<OverallListTraits>,
                >(block);
                DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                (*this).num_young_blocks = (*this).num_young_blocks.wrapping_sub(1);
                vector::<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>::push_back_copy(
                    &raw mut (*this).empty_blocks,
                    block,
                );
                (*this).num_blocks = (*this).num_blocks.wrapping_sub(1);
            }
            let v = TracedNodeBlock::consume_locally_freed(block) as usize;
            (*this).used_nodes = (*this).used_nodes.wrapping_sub(v);
            // Handle reprocessing of blocks because `TryReset()` was not able to reset
            // a node concurrently.
            if !TracedNodeBlock::needs_reprocessing(block) {
                continue;
            }
            TracedNodeBlock::set_reprocessing(block, false);
            // is_main_thread=
            ClearWeaknessProcessor::process_block_is_main_thread(job, block);
            // The nodes are fully freed and accounted but still reported as locally
            // freed as we reuse the processor.
            TracedNodeBlock::consume_locally_freed(block);
        }
        HeapBase::leave_no_gc_scope(cpp_heap as *mut HeapBase);
        HeapBase::leave_disallow_gc_scope(cpp_heap as *mut HeapBase);
    }

    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::begin(&raw const (*this).blocks);
        let end = DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::end(&raw const (*this).blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::eq_2(&raw mut begin, end) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::deref(&raw mut begin);
            {
                let mut begin_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while NodeIteratorImpl::ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin_2);
                        if !TracedNode::is_in_use(node) {
                            break 'next;
                        }
                        RootVisitor::dyn_visit_root_pointer(
                            visitor,
                            Root::TracedHandles,
                            std::ptr::null::<i8>(),
                            TracedNode::location(node),
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin_2);
                }
            }
            DoublyThreadedListIterator::<*mut TracedNodeBlock, OverallListTraits>::inc::<
                TracedNodeBlockBaseListTraits<OverallListTraits>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn iterate_young(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        let end = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(&raw mut begin, end) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut begin);
            {
                let mut begin_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while NodeIteratorImpl::ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        RootVisitor::dyn_visit_root_pointer(
                            visitor,
                            Root::TracedHandles,
                            std::ptr::null::<i8>(),
                            TracedNode::location(node),
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin_2);
                }
            }
            DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::inc::<
                TracedNodeBlockBaseListTraits<YoungListTraits>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn iterate_young_roots(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        let end = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(&raw mut begin, end) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut begin);
            {
                let mut begin_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while NodeIteratorImpl::ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if TracedNode::is_weak(node) {
                            break 'next;
                        }
                        RootVisitor::dyn_visit_root_pointer(
                            visitor,
                            Root::TracedHandles,
                            std::ptr::null::<i8>(),
                            TracedNode::location(node),
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin_2);
                }
            }
            DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::inc::<
                TracedNodeBlockBaseListTraits<YoungListTraits>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn iterate_and_mark_young_roots_with_old_hosts(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        let end = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(&raw mut begin, end) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut begin);
            {
                let mut begin_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while NodeIteratorImpl::ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin_2);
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
                        check!(
                            HeapLayout::in_young_generation(TracedNode::object(node)),
                            c"HeapLayout::InYoungGeneration(node->object())"
                        );
                        RootVisitor::dyn_visit_root_pointer(
                            visitor,
                            Root::TracedHandles,
                            std::ptr::null::<i8>(),
                            TracedNode::location(node),
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin_2);
                }
            }
            DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::inc::<
                TracedNodeBlockBaseListTraits<YoungListTraits>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn iterate_young_roots_with_old_hosts_for_testing(this: *mut Self, visitor: *mut RootVisitor) {
        let mut begin =
            DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::begin(&raw const (*this).young_blocks);
        let end = DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::end(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::eq_2(&raw mut begin, end) {
            let block = DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::deref(&raw mut begin);
            {
                let mut begin_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::begin(&raw mut begin_2, block);
                let mut end_2 = rt::room!(NodeIteratorImpl);
                TracedNodeBlock::end(&raw mut end_2, block);
                while NodeIteratorImpl::ne(&raw const begin_2, &raw const end_2) {
                    'next: {
                        let node = NodeIteratorImpl::deref(&raw mut begin_2);
                        if !TracedNode::is_in_young_list(node) {
                            break 'next;
                        }
                        if !TracedNode::has_old_host(node) {
                            break 'next;
                        }
                        if TracedNode::is_weak(node) {
                            break 'next;
                        }
                        RootVisitor::dyn_visit_root_pointer(
                            visitor,
                            Root::TracedHandles,
                            std::ptr::null::<i8>(),
                            TracedNode::location(node),
                        );
                    }
                    NodeIteratorImpl::inc(&raw mut begin_2);
                }
            }
            DoublyThreadedListIterator::<*mut TracedNodeBlock, YoungListTraits>::inc::<
                TracedNodeBlockBaseListTraits<YoungListTraits>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn destroy_with_location(location: *mut usize) {
        if location.is_null() {
            return;
        }
        let node = TracedNode::from_location_mut(location);
        let node_block = TracedNodeBlock::from_mut(node);
        let traced_handles = TracedNodeBlock::traced_handles(node_block);
        Self::destroy_with_node_block(traced_handles, node_block, node);
    }

    pub unsafe fn copy_usize(from: *const *const usize, to: *mut *mut usize) {
        let from_node = TracedNode::from_location(*from);
        let node_block = TracedNodeBlock::from(from_node);
        let traced_handles = TracedNodeBlock::traced_handles(node_block);
        Self::copy(traced_handles, from_node, to);
    }

    pub unsafe fn move_(from: *mut *mut usize, to: *mut *mut usize) {
        // Fast path for moving from an empty reference.
        if (*from).is_null() {
            Self::destroy_with_location(*to);
            set_slot_thread_safe(to, std::ptr::null_mut::<usize>(), MEMORY_ORDER_RELAXED);
            return;
        }
        let from_node = TracedNode::from_location_mut(*from);
        let node_block = TracedNodeBlock::from_mut(from_node);
        let traced_handles = TracedNodeBlock::traced_handles(node_block);
        Self::move_traced_node(traced_handles, from_node, from, to);
    }
}

pub unsafe fn mark_object(obj: TaggedObject, node: *mut TracedNode, mark_mode: MarkMode) -> TaggedObject {
    if matches!(mark_mode, MarkMode::OnlyYoung) && !TracedNode::is_in_young_list(node) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    TracedNode::set_markbit(node);
    // Being in the young list, the node may still point to an old object, in
    // which case we want to keep the node marked, but not follow the reference.
    if matches!(mark_mode, MarkMode::OnlyYoung) && !HeapLayout::in_young_generation(obj) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    obj
}

impl TracedHandles {
    pub unsafe fn mark(location: *mut usize, mark_mode: MarkMode) -> TaggedObject {
        // The load synchronizes internal bitfields that are also read atomically
        // from the concurrent marker. The counterpart is `TracedNode::publish()`.
        let object = TaggedObject::with_o(__atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*(location as *mut atomic<usize, AtomicBaseTrue<usize>>)).base.base,
            MEMORY_ORDER_ACQUIRE,
        ));
        let node = TracedNode::from_location_mut(location);
        mark_object(object, node, mark_mode)
    }

    pub unsafe fn mark_conservatively(node: *mut TracedNode, mark_mode: MarkMode) -> TaggedObject {
        mark_object(TracedNode::object(node), node, mark_mode)
    }

    pub unsafe fn is_valid_in_use_node(location: *const usize) -> bool {
        let node = TracedNode::from_location(location);
        // This method is called after mark bits have been cleared.
        // Released nodes are zapped with one of the `kTracedHandle*zap_value`s, see
        // `TracedNodeBlock::free_node()`, and never with `GLOBAL_HANDLE_ZAP_VALUE`.
        check_implies!(
            TracedNode::is_in_use(node),
            !is_traced_handle_zap_value(TracedNode::raw_object(node)),
            c"node->is_in_use() implies !IsTracedHandleZapValue(node->raw_object())"
        );
        check_implies!(
            !TracedNode::is_in_use(node),
            is_traced_handle_zap_value(TracedNode::raw_object(node)),
            c"!node->is_in_use() implies IsTracedHandleZapValue(node->raw_object())"
        );
        TracedNode::is_in_use(node)
    }

    pub unsafe fn has_young(this: *const Self) -> bool {
        !DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::empty::<
            TracedNodeBlockBaseListTraits<YoungListTraits>,
        >(&raw const (*this).young_blocks)
    }
}

impl ConservativeTracedHandlesNodeScanner {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        TracedHandles::get_node_bounds(&raw mut (*this).traced_node_bounds, Isolate::traced_handles(isolate));
    }

    pub unsafe fn try_get_node_from_inner_pointer(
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

    pub unsafe fn try_find_node(this: *const Self, hint: *const rt::c_void) -> *mut TracedNode {
        let upper_it = upper_bound_with_comp::<
            __wrap_iter<*const pair<*const rt::c_void, *const rt::c_void>>,
            *const rt::c_void,
            TryFindNodeClosure,
        >(
            VectorVoid::begin(&raw const (*this).traced_node_bounds),
            VectorVoid::end(&raw const (*this).traced_node_bounds),
            &raw const hint,
            TryFindNodeClosure { _empty: 0 },
        );
        // Also checks emptiness as begin() == end() on empty bounds.
        if eq_wrap_iter_wrap_iter::<pair<*const rt::c_void, *const rt::c_void>>(
            upper_it,
            VectorVoid::begin(&raw const (*this).traced_node_bounds),
        ) {
            return std::ptr::null_mut::<TracedNode>();
        }
        let bounds = next::<__wrap_iter<*const pair<*const rt::c_void, *const rt::c_void>>>(upper_it, -1);
        if hint < (*bounds.arrow()).second {
            return Self::try_get_node_from_inner_pointer(hint as *mut usize, (*bounds.arrow()).first as *mut usize);
        }
        std::ptr::null_mut::<TracedNode>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFindNodeClosure {
    pub _empty: u8,
}

impl TryFindNodeClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        needle: *const rt::c_void,
        pair: pair<*const rt::c_void, *const rt::c_void>,
    ) -> bool {
        needle < pair.first
    }
}

rt::forward!(TryFindNodeClosure as CallWithNeedle<rt::c_void, pair<*const rt::c_void, *const rt::c_void>, pair<*const rt::c_void, *const rt::c_void>>: call(this: *const Self, needle: *const rt::c_void, pair: pair<*const rt::c_void, *const rt::c_void>) -> bool = Self::call);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/handles/traced_handles.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
