// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/traced-handles-inl.h, src/handles/traced-handles.cc, src/handles/traced-handles.h

use crate::include::v8_embedder_heap::EmbedderRootsHandler;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_platform::{JobDelegate, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReferenceHandling, TracedReferenceStoreMode};
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp, upper_bound_2};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic, memory_order,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, next};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::source_location::source_location;
use crate::lib::utility::{make_pair, make_pair_3, pair};
use crate::lib::vector::{VectorVoid, vector};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField,
};
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, Next, NonEmpty, Prev};
use crate::src::base::logging::{check, check_implies, v8_fatal};
use crate::src::common::globals::{
    GLOBAL_HANDLE_ZAP_VALUE, SYSTEM_POINTER_SIZE, TRACED_HANDLE_EAGER_RESET_ZAP_VALUE,
    TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE, TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE,
    TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE, ThreadKind,
};
use crate::src::copies::base::platform::memory::allocate_at_least;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::v8::V8;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::visitors::{Root, RootVisitor};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location_impl;
#[cfg(feature = "libv8.so")]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "dchecks")]
use crate::{src::heap::cppgc_internal::heap_base::HeapBase};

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
    pub unsafe fn from_location_mut(location: Ptr<usize>) -> Ptr<Self> { location.cast() }

    #[inline]
    pub unsafe fn from_location(location: Ptr<usize>) -> Ptr<Self> { location.cast() }

    #[inline]
    pub unsafe fn index(&self) -> u16 { self.index }

    #[inline]
    pub unsafe fn is_weak(&self) -> bool {
        BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_weak(&self, v: bool) {
        self.m().flags =
            BitField::<bool, 2, 1, u8>::update::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
                self.flags, v,
            );
    }

    #[inline]
    pub unsafe fn is_droppable(&self) -> bool {
        BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_in_use(&self) -> bool {
        BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_in_young_list(&self) -> bool {
        BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_in_young_list(&self, v: bool) {
        self.m().flags =
            BitField::<bool, 1, 1, u8>::update::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0>(
                self.flags, v,
            );
    }

    #[inline]
    pub unsafe fn next_free(&self) -> u16 { self.next_free_index }

    #[inline]
    pub unsafe fn set_next_free(&self, next_free_index: u16) { self.m().next_free_index = next_free_index; }

    #[inline]
    pub unsafe fn set_markbit(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_marked, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn markbit(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_marked, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn clear_markbit(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_marked, false, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn has_old_host(&self) -> bool {
        BitField::<bool, 4, 1, u8>::decode::<{ BitField::<bool, 4, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_has_old_host(&self, v: bool) {
        self.m().flags =
            BitField::<bool, 4, 1, u8>::update::<{ BitField::<bool, 4, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0>(
                self.flags, v,
            );
    }

    #[inline]
    pub unsafe fn set_raw_object_atomic(&self, value: usize) {
        self.object.p().cast::<atomic<usize, __atomic_base<usize>>>().store(value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn set_raw_object_non_atomic(&self, value: usize) { self.m().object = value; }

    #[inline]
    pub unsafe fn raw_object(&self) -> usize { self.object }

    #[inline]
    pub unsafe fn object(&self) -> TaggedObject { TaggedObject::with_usize(self.object) }

    #[inline]
    pub unsafe fn location(&self) -> FullObjectSlot { FullObjectSlot::with_ptr_ptr(self.object.p()) }
}

// TracedNode should not take more than 2 words.
const _: () = assert!(size_of::<TracedNode>() <= (2 * SYSTEM_POINTER_SIZE) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlock {
    pub overall_list_node: TracedNodeBlockListNode,
    pub usable_list_node: TracedNodeBlockListNode,
    pub young_list_node: TracedNodeBlockListNode,
    pub traced_handles: Ptr<TracedHandles>,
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
    pub block: Ptr<TracedNodeBlock>,
    pub current_index: u16,
}

impl NodeIteratorImpl {
    #[inline]
    pub unsafe fn new(block: Ptr<TracedNodeBlock>) -> Self { Self { block, current_index: 0 } }

    #[inline]
    pub unsafe fn with_current_index(block: Ptr<TracedNodeBlock>, current_index: u16) -> Self {
        Self { block, current_index }
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<TracedNode> { self.block.at_mut(self.current_index) }

    #[inline]
    pub unsafe fn eq(&self, rhs: Ptr<Self>) -> bool {
        rhs.block == self.block && rhs.current_index == self.current_index
    }

    #[inline]
    pub unsafe fn ne(&self, rhs: Ptr<Self>) -> bool { !self.eq(rhs) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().current_index = self.current_index.wrapping_add(1);
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlockListNode {
    pub prev: Ptr<Ptr<TracedNodeBlock>>,
    pub next: Ptr<TracedNodeBlock>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedNodeBlockBaseListTraits<ConcreteTraits> {
    pub _empty: u8,
    pub _of: PhantomData<ConcreteTraits>,
}

impl<ConcreteTraits: Copy> TracedNodeBlockBaseListTraits<ConcreteTraits> {
    #[inline]
    pub unsafe fn prev(tnb: Ptr<TracedNodeBlock>) -> Ptr<Ptr<Ptr<TracedNodeBlock>>>
    where
        ConcreteTraits: GetListNode,
    {
        <ConcreteTraits as GetListNode>::get_list_node(tnb).prev.p()
    }

    #[inline]
    pub unsafe fn next(tnb: Ptr<TracedNodeBlock>) -> Ptr<Ptr<TracedNodeBlock>>
    where
        ConcreteTraits: GetListNode,
    {
        <ConcreteTraits as GetListNode>::get_list_node(tnb).next.p()
    }

    #[inline]
    pub unsafe fn non_empty(tnb: Ptr<TracedNodeBlock>) -> bool { !tnb.is_null() }

    #[inline]
    pub unsafe fn in_use(tnb: Ptr<TracedNodeBlock>) -> bool
    where
        ConcreteTraits: GetListNode,
    {
        !(*Self::prev(tnb)).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverallListTraits {
    pub _empty: u8,
}

impl OverallListTraits {
    #[inline]
    pub unsafe fn get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode> { tnb.overall_list_node.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsableListTraits {
    pub _empty: u8,
}

impl UsableListTraits {
    #[inline]
    pub unsafe fn get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode> { tnb.usable_list_node.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungListTraits {
    pub _empty: u8,
}

impl YoungListTraits {
    #[inline]
    pub unsafe fn get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode> { tnb.young_list_node.p() }
}

impl TracedNodeBlockListNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { prev: Ptr::null(), next: Ptr::null() } }
}

impl TracedNodeBlock {
    pub const MIN_CAPACITY: usize = 256;

    pub const MAX_CAPACITY: usize = (u16::MAX as i32 - 1) as usize;

    pub const INVALID_FREE_LIST_NODE_INDEX: u16 = 65535;

    #[inline]
    pub unsafe fn at_mut(&self, index: u16) -> Ptr<TracedNode> {
        self.p().add(1).cast::<TracedNode>().offset(index as isize)
    }

    #[inline]
    pub unsafe fn at(&self, index: u16) -> Ptr<TracedNode> { self.at_mut(index) }

    #[inline]
    pub unsafe fn nodes_begin_address(&self) -> Ptr<rt::c_void> { self.at(0).cast() }

    #[inline]
    pub unsafe fn nodes_end_address(&self) -> Ptr<rt::c_void> { self.at(self.capacity).cast() }

    #[inline]
    pub unsafe fn traced_handles(&self) -> Ptr<TracedHandles> { self.traced_handles }

    #[inline]
    pub unsafe fn begin(&self, ret: Ptr<NodeIteratorImpl>) { *ret.m() = NodeIteratorImpl::new(self.p()); }

    #[inline]
    pub unsafe fn end(&self, ret: Ptr<NodeIteratorImpl>) {
        *ret.m() = NodeIteratorImpl::with_current_index(self.p(), self.capacity);
    }

    #[inline]
    pub unsafe fn is_full(&self) -> bool { self.used == self.capacity }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.used == 0 }

    #[inline]
    pub unsafe fn used(&self) -> usize { self.used as usize }

    #[inline]
    pub unsafe fn size_bytes(&self) -> usize { size_of::<Self>() + self.capacity as usize * size_of::<TracedNode>() }

    #[inline]
    pub unsafe fn in_young_list(&self) -> bool { TracedNodeBlockBaseListTraits::<YoungListTraits>::in_use(self.p()) }

    #[inline]
    pub unsafe fn needs_reprocessing(&self) -> bool { self.reprocess }

    #[inline]
    pub unsafe fn set_reprocessing(&self, value: bool) { self.m().reprocess = value; }

    #[inline]
    pub unsafe fn set_locally_freed(&self, count: u16) {
        rt::dcheck!(self.locally_freed == 0);
        self.m().locally_freed = count;
    }

    #[inline]
    pub unsafe fn consume_locally_freed(&self) -> u16 {
        let locally_freed = self.locally_freed;
        self.m().locally_freed = 0;
        locally_freed
    }
}

pub trait GetListNode: Sized {
    unsafe fn get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode>;
}

impl<ConcreteTraits: Copy> Prev<Ptr<TracedNodeBlock>> for TracedNodeBlockBaseListTraits<ConcreteTraits>
where
    ConcreteTraits: GetListNode,
{
    #[inline(always)]
    unsafe fn prev(tnb: Ptr<TracedNodeBlock>) -> Ptr<Ptr<Ptr<TracedNodeBlock>>> {
        TracedNodeBlockBaseListTraits::<ConcreteTraits>::prev(tnb)
    }
}

impl<ConcreteTraits: Copy> Next<Ptr<TracedNodeBlock>> for TracedNodeBlockBaseListTraits<ConcreteTraits>
where
    ConcreteTraits: GetListNode,
{
    #[inline(always)]
    unsafe fn next(tnb: Ptr<TracedNodeBlock>) -> Ptr<Ptr<TracedNodeBlock>> {
        TracedNodeBlockBaseListTraits::<ConcreteTraits>::next(tnb)
    }
}

impl<ConcreteTraits: Copy> NonEmpty<Ptr<TracedNodeBlock>> for TracedNodeBlockBaseListTraits<ConcreteTraits> {
    #[inline(always)]
    unsafe fn non_empty(tnb: Ptr<TracedNodeBlock>) -> bool {
        TracedNodeBlockBaseListTraits::<ConcreteTraits>::non_empty(tnb)
    }
}

rt::forward!(OverallListTraits as GetListNode: get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode> = Self::get_list_node);
rt::forward!(UsableListTraits as GetListNode: get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode> = Self::get_list_node);
rt::forward!(YoungListTraits as GetListNode: get_list_node(tnb: Ptr<TracedNodeBlock>) -> Ptr<TracedNodeBlockListNode> = Self::get_list_node);

/// TracedHandles hold handles that must go through cppgc's tracing methods. The
/// handles do otherwise not keep their pointees alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedHandles {
    pub blocks: DoublyThreadedList<Ptr<TracedNodeBlock>, OverallListTraits>,
    pub num_blocks: usize,
    pub usable_blocks: DoublyThreadedList<Ptr<TracedNodeBlock>, UsableListTraits>,
    pub young_blocks: DoublyThreadedList<Ptr<TracedNodeBlock>, YoungListTraits>,
    pub num_young_blocks: usize,
    /// Fully empty blocks that are neither referenced from any stale references in
    /// destructors nor from young nodes.
    pub empty_blocks: vector<Ptr<TracedNodeBlock>, allocator<Ptr<TracedNodeBlock>>>,
    pub isolate: Ptr<Isolate>,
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
    pub unsafe fn used_node_count(&self) -> usize { self.used_nodes }

    #[inline]
    pub unsafe fn total_size_bytes(&self) -> usize { self.block_size_bytes }

    #[inline]
    pub unsafe fn used_size_bytes(&self) -> usize { size_of::<TracedNode>().wrapping_mul(self.used_nodes) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesNodeScanner {
    pub traced_node_bounds: VectorVoid,
}

impl ConservativeTracedHandlesNodeScanner {
    #[inline]
    pub unsafe fn destroy(&self) { self.traced_node_bounds.destroy(); }
}

impl TracedNodeBlock {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn allocate_node(&self) -> Ptr<TracedNode> {
        rt::dcheck!(self.used != self.capacity);
        rt::dcheck!(self.first_free_node != Self::INVALID_FREE_LIST_NODE_INDEX);
        let node = self.at_mut(self.first_free_node);
        self.m().first_free_node = node.next_free();
        self.m().used = self.used.wrapping_add(1);
        rt::dcheck!(!node.is_in_use());
        node
    }
}

impl TracedHandles {
    #[inline(always)]
    pub unsafe fn allocate_node(&self) -> pair<Ptr<TracedNodeBlock>, Ptr<TracedNode>> {
        if self.usable_blocks.empty::<TracedNodeBlockBaseListTraits<UsableListTraits>>() {
            return self.refill_and_allocate_node();
        }
        self.allocate_node_unchecked()
    }

    #[inline(always)]
    pub unsafe fn allocate_node_unchecked(&self) -> pair<Ptr<TracedNodeBlock>, Ptr<TracedNode>> {
        let block = self.usable_blocks.front();
        let node = block.allocate_node();
        // DCHECK(node->IsMetadataCleared());
        if block.is_full() {
            DoublyThreadedList::<Ptr<TracedNodeBlock>, UsableListTraits>::remove::<
                TracedNodeBlockBaseListTraits<UsableListTraits>,
            >(block);
        }
        self.m().used_nodes = self.used_nodes.wrapping_add(1);
        make_pair::<Ptr<Ptr<TracedNodeBlock>>, Ptr<Ptr<TracedNode>>, _, _, _, _>(block, node)
    }

    #[inline(always)]
    // DCHECK(!node->is_in_young_list());
    pub unsafe fn needs_tracking_in_young_nodes(&self, object: TaggedObject, node: Ptr<TracedNode>) -> bool {
        HeapLayout::in_young_generation(object)
    }

    #[inline(always)]
    pub unsafe fn get_cpp_heap_if_unified_young_gc(&self, isolate: Ptr<Isolate>) -> Ptr<CppHeap> {
        // TODO(v8:13475) Consider removing this check when unified-young-gen becomes
        // default.
        if !V8_FLAGS.cppgc_young_generation.to_value() {
            return Ptr::null();
        }
        let cpp_heap = CppHeap::from(isolate.heap_mut().cpp_heap());
        if cpp_heap.generational_gc_supported() {
            return cpp_heap;
        }
        Ptr::null()
    }

    #[inline(always)]
    pub unsafe fn is_cpp_gc_host_old(&self, cpp_heap: Ptr<CppHeap>, host: usize) -> bool {
        rt::dcheck!(host != 0);
        rt::dcheck!(HeapBase::generational_gc_supported(&*cpp_heap));
        let host_ptr = Ptr::new(host as *mut rt::c_void);
        let page = BasePage::from_inner_address_mut(cpp_heap.cast(), host_ptr);
        // TracedReference may be created on stack, in which case assume it's young
        // and doesn't need to be remembered, since it'll anyway be scanned.
        if page.is_null() {
            return false;
        }
        !page.object_header_from_inner_address_mut::<{ AccessMode::Atomic as u8 }>(host_ptr).is_young()
    }

    #[inline(always)]
    pub unsafe fn needs_to_be_remembered(
        &self,
        object: TaggedObject,
        node: Ptr<TracedNode>,
        slot: Ptr<usize>,
        store_mode: TracedReferenceStoreMode,
    ) -> bool {
        rt::dcheck!(!node.has_old_host());
        let cpp_heap = self.get_cpp_heap_if_unified_young_gc(self.isolate);
        if cpp_heap.is_null() {
            return false;
        }
        if matches!(store_mode, TracedReferenceStoreMode::InitializingStore) {
            // Don't record initializing stores.
            return false;
        }
        if self.is_marking {
            // If marking is in progress, the marking barrier will be issued later.
            return false;
        }
        if !HeapLayout::in_young_generation(object) {
            return false;
        }
        self.is_cpp_gc_host_old(cpp_heap, slot.raw() as usize)
    }
}

impl TracedNode {
    /// Publishes all internal state to be consumed by other threads.
    #[inline(always)]
    pub unsafe fn publish(
        &self,
        object: TaggedObject,
        needs_young_bit_update: bool,
        needs_black_allocation: bool,
        has_old_host: bool,
        is_droppable_value: bool,
    ) -> FullObjectSlot {
        // DCHECK(IsMetadataCleared());
        self.m().flags = ((needs_young_bit_update as i32).wrapping_shl(BIT_FIELD_SHIFT_1 as u32)
            | (has_old_host as i32).wrapping_shl(BIT_FIELD_SHIFT_4 as u32)
            | (is_droppable_value as i32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
            | (1 << BIT_FIELD_SHIFT_0)) as u8;
        if needs_black_allocation {
            self.set_markbit();
        }
        self.object.p().cast::<atomic<usize, __atomic_base<usize>>>().store(object.ptr(), MEMORY_ORDER_RELEASE);
        FullObjectSlot::with_ptr_ptr(self.object.p())
    }
}

impl TracedHandles {
    #[inline(always)]
    pub unsafe fn create(
        &self,
        value: usize,
        slot: Ptr<usize>,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> FullObjectSlot {
        rt::dcheck!(!slot.is_null());
        rt::dcheck!(!self.is_processing_weakness);
        let object = TaggedObject::with_usize(value);
        let pair { first: block, second: node } = self.allocate_node();
        let needs_young_bit_update = self.needs_tracking_in_young_nodes(object, node);
        let has_old_host = self.needs_to_be_remembered(object, node, slot, store_mode);
        let needs_black_allocation =
            self.is_marking && !matches!(store_mode, TracedReferenceStoreMode::InitializingStore);
        let is_droppable = matches!(reference_handling, TracedReferenceHandling::Droppable);
        let result_slot =
            node.publish(object, needs_young_bit_update, needs_black_allocation, has_old_host, is_droppable);
        // Write barrier and young node tracking may be reordered, so move them below
        // `publish()`.
        if needs_young_bit_update && !block.in_young_list() {
            self.young_blocks.push_front::<TracedNodeBlockBaseListTraits<YoungListTraits>>(block);
            rt::dcheck!(block.in_young_list());
            self.m().num_young_blocks = self.num_young_blocks.wrapping_add(1);
        }
        if needs_black_allocation {
            WriteBarrier::marking_from_traced_handle(object);
        }
        result_slot
    }
}

impl TracedNode {
    pub unsafe fn construct(&self, index: u16, next_free_index: u16) {
        self.m().object = NULL_ADDRESS;
        self.m().next_free_index = next_free_index;
        self.m().index = index;
        self.m().flags = 0;
        self.m().is_marked = AtomicBool::from_value(false);
        // TracedNode size should stay within 2 words.
        const { assert!(size_of::<Self>() <= (2 * SYSTEM_POINTER_SIZE) as usize) };
        rt::dcheck!(!self.is_in_use());
        rt::dcheck!(!self.is_in_young_list());
        rt::dcheck!(!self.is_weak());
        rt::dcheck!(!self.markbit());
        rt::dcheck!(!self.has_old_host());
        rt::dcheck!(!self.is_droppable());
    }

    pub unsafe fn release(&self, zap_value: usize) {
        rt::dcheck!(self.is_in_use());
        // Clear all flags.
        self.m().flags = 0;
        self.clear_markbit();
        self.set_raw_object_non_atomic(zap_value);
        // DCHECK(IsMetadataCleared());
    }
}

impl TracedNodeBlock {
    pub unsafe fn create(traced_handles: Ptr<TracedHandles>) -> Ptr<Self> {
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
        let _cmp = capacity < u16::MAX as usize;
        rt::check!(_cmp, v8_fatal, c"capacity < std::numeric_limits<TracedNode::IndexType>::max()");
        let result = make_pair_3(raw_result.ptr, capacity);
        let p = result.first.cast::<Self>();
        p.construct(traced_handles, result.second as u16);
        p
    }

    pub unsafe fn delete(block: Ptr<Self>) { rt::free(block.cast::<rt::c_void>()); }

    pub unsafe fn construct(&self, traced_handles: Ptr<TracedHandles>, capacity: u16) {
        self.m().overall_list_node = TracedNodeBlockListNode::new();
        self.m().usable_list_node = TracedNodeBlockListNode::new();
        self.m().young_list_node = TracedNodeBlockListNode::new();
        self.m().traced_handles = traced_handles;
        self.m().used = 0;
        self.m().capacity = capacity;
        self.m().first_free_node = 0;
        self.m().locally_freed = 0;
        self.m().reprocess = false;
        let mut i: u16 = 0;
        while (i as i32) < self.capacity as i32 - 1 {
            self.at_mut(i).construct(i, i.wrapping_add(1));
            i += 1;
        }
        self.at_mut(self.capacity.wrapping_sub(1))
            .construct(self.capacity.wrapping_sub(1), Self::INVALID_FREE_LIST_NODE_INDEX);
    }

    pub unsafe fn from_mut(node: Ptr<TracedNode>) -> Ptr<Self> {
        let first_node = node.offset((node.index() as isize).wrapping_neg());
        Ptr::new((first_node.raw() as usize).wrapping_sub(size_of::<Self>()) as *mut Self)
    }

    pub unsafe fn from(node: Ptr<TracedNode>) -> Ptr<Self> { Self::from_mut(node) }

    pub unsafe fn free_node(&self, node: Ptr<TracedNode>, zap_value: usize) {
        rt::dcheck!(node.is_in_use());
        node.release(zap_value);
        rt::dcheck!(!node.is_in_use());
        node.set_next_free(self.first_free_node);
        self.m().first_free_node = node.index();
        self.m().used = self.used.wrapping_sub(1);
    }
}

pub unsafe fn set_slot_thread_safe(slot: Ptr<Ptr<usize>>, val: Ptr<usize>, order: memory_order) {
    slot.cast::<AtomicBaseFalse<Ptr<usize>, __cxx_atomic_base_impl<Ptr<usize>>>>().store(val, order);
}

impl TracedHandles {
    #[inline(never)]
    pub unsafe fn refill_usable_node_blocks(&self) {
        let block: Ptr<TracedNodeBlock>;
        if self.empty_blocks.empty() {
            block = TracedNodeBlock::create(self.p());
            self.m().block_size_bytes = self.block_size_bytes.wrapping_add(block.size_bytes());
        } else {
            block = *self.empty_blocks.back_mut();
            self.empty_blocks.pop_back();
        }
        self.usable_blocks.push_front::<TracedNodeBlockBaseListTraits<UsableListTraits>>(block);
        self.blocks.push_front::<TracedNodeBlockBaseListTraits<OverallListTraits>>(block);
        self.m().num_blocks = self.num_blocks.wrapping_add(1);
        rt::dcheck!(!block.in_young_list());
        rt::dcheck!(block.is_empty());
        // DCHECK_EQ(usable_blocks.front(), block);
        // DCHECK(!usable_blocks.empty());
    }

    #[inline(never)]
    pub unsafe fn refill_and_allocate_node(&self) -> pair<Ptr<TracedNodeBlock>, Ptr<TracedNode>> {
        self.refill_usable_node_blocks();
        self.allocate_node_unchecked()
    }

    pub unsafe fn free_node(&self, node: Ptr<TracedNode>, zap_value: usize) {
        let block = TracedNodeBlock::from_mut(node);
        if self.disable_block_handling_on_free {
            // The list of blocks and used nodes will be updated separately.
            block.free_node(node, zap_value);
            return;
        }
        if block.is_full() {
            // DCHECK(!usable_blocks.contains_slow(&block));
            self.usable_blocks.push_front::<TracedNodeBlockBaseListTraits<UsableListTraits>>(block);
        }
        block.free_node(node, zap_value);
        if block.is_empty() {
            DoublyThreadedList::<Ptr<TracedNodeBlock>, UsableListTraits>::remove::<
                TracedNodeBlockBaseListTraits<UsableListTraits>,
            >(block);
            DoublyThreadedList::<Ptr<TracedNodeBlock>, OverallListTraits>::remove::<
                TracedNodeBlockBaseListTraits<OverallListTraits>,
            >(block);
            if block.in_young_list() {
                DoublyThreadedList::<Ptr<TracedNodeBlock>, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                rt::dcheck!(!block.in_young_list());
                self.m().num_young_blocks = self.num_young_blocks.wrapping_sub(1);
            }
            self.m().num_blocks = self.num_blocks.wrapping_sub(1);
            self.empty_blocks.push_back_move(block);
        }
        self.m().used_nodes = self.used_nodes.wrapping_sub(1);
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().blocks = DoublyThreadedList::<Ptr<TracedNodeBlock>, OverallListTraits>::new();
        self.m().num_blocks = 0;
        self.m().usable_blocks = DoublyThreadedList::<Ptr<TracedNodeBlock>, UsableListTraits>::new();
        self.m().young_blocks = DoublyThreadedList::<Ptr<TracedNodeBlock>, YoungListTraits>::new();
        self.m().num_young_blocks = 0;
        self.m().empty_blocks = vector::<Ptr<TracedNodeBlock>, allocator<Ptr<TracedNodeBlock>>>::new();
        self.m().isolate = isolate;
        self.m().is_marking = false;
        self.m().is_sweeping_on_mutator_thread = false;
        self.m().is_processing_weakness = false;
        self.m().used_nodes = 0;
        self.m().block_size_bytes = 0;
        self.m().disable_block_handling_on_free = false;
    }

    pub unsafe fn destroy(&self) {
        let mut block_size_bytes: usize = 0;
        while !self.blocks.empty::<TracedNodeBlockBaseListTraits<OverallListTraits>>() {
            let block = self.blocks.front();
            self.blocks.pop_front();
            block_size_bytes = block_size_bytes.wrapping_add(block.size_bytes());
            TracedNodeBlock::delete(block);
        }
        for block in rt::values(self.empty_blocks.begin_mut().__i, self.empty_blocks.end_mut().__i) {
            block_size_bytes = block_size_bytes.wrapping_add(block.size_bytes());
            TracedNodeBlock::delete(block);
        }
        rt::dcheck!(block_size_bytes == self.block_size_bytes);
        self.empty_blocks.destroy();
    }

    pub unsafe fn destroy_with_node_block(&self, node_block: Ptr<TracedNodeBlock>, node: Ptr<TracedNode>) {
        rt::dcheck!(!self.is_marking || !self.is_sweeping_on_mutator_thread);
        rt::dcheck!(!self.is_sweeping_on_mutator_thread || !self.is_marking);
        rt::dcheck!(!self.is_processing_weakness);
        // If sweeping on the mutator thread is running then the handle destruction
        // may be a result of a Reset() call from a destructor. The node will be
        // reclaimed on the next cycle.
        //
        // This allows v8::TracedReference::Reset() calls from destructors on
        // objects that may be used from stack and heap.
        if self.is_sweeping_on_mutator_thread {
            return;
        }
        if self.is_marking {
            // Incremental/concurrent marking is running.
            //
            // On-heap traced nodes are released in the atomic pause in
            // `reset_dead_nodes()` when they are discovered as not marked. Eagerly clear
            // out the object here to avoid needlessly marking it from this point on.
            // The node will be reclaimed on the next cycle.
            node.set_raw_object_atomic(NULL_ADDRESS);
            return;
        }
        // In case marking and sweeping are off, the handle may be freed immediately.
        // Note that this includes also the case when invoking the first pass
        // callbacks during the atomic pause which requires releasing a node fully.
        self.free_node(node, TRACED_HANDLE_EAGER_RESET_ZAP_VALUE);
    }
}

pub unsafe fn is_traced_handle_zap_value(value: usize) -> bool {
    let _cmp = GLOBAL_HANDLE_ZAP_VALUE != value;
    rt::check!(_cmp, v8_fatal, c"kGlobalHandleZapValue != value");
    value == TRACED_HANDLE_EAGER_RESET_ZAP_VALUE
        || value == TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE
        || value == TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE
        || value == TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE
}

impl TracedHandles {
    pub unsafe fn copy(&self, from_node: Ptr<TracedNode>, to: Ptr<Ptr<usize>>) {
        rt::dcheck!(!self.is_processing_weakness);
        rt::dcheck!(!is_traced_handle_zap_value(from_node.raw_object()));
        let o = self.create(
            from_node.raw_object(),
            to.cast(),
            TracedReferenceStoreMode::AssigningStore,
            TracedReferenceHandling::Default,
        );
        set_slot_thread_safe(to, o.location(), MEMORY_ORDER_RELEASE);
    }

    pub unsafe fn move_traced_node(&self, from_node: Ptr<TracedNode>, from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) {
        rt::dcheck!(!self.is_processing_weakness);
        rt::dcheck!(from_node.is_in_use());
        // Deal with old "to".
        let mut to_node = TracedNode::from_location_mut(*to);
        rt::dcheck!((*to).is_null() || to_node.is_in_use());
        rt::dcheck!((*to).is_null() || !is_traced_handle_zap_value(to_node.raw_object()));
        rt::dcheck!(!is_traced_handle_zap_value(from_node.raw_object()));
        if !(*to).is_null() {
            let to_node_block = TracedNodeBlock::from_mut(to_node);
            self.destroy_with_node_block(to_node_block, to_node);
        }
        // Set "to" to "from".
        set_slot_thread_safe(to, *from, MEMORY_ORDER_RELAXED);
        to_node = from_node;
        // Deal with new "to"
        rt::dcheck!(!(*to).is_null());
        rt::dcheck!(*from == *to);
        if self.is_marking {
            // Write barrier needs to cover node as well as object.
            to_node.set_markbit();
            WriteBarrier::marking_from_traced_handle(to_node.object());
        } else {
            let cpp_heap = self.get_cpp_heap_if_unified_young_gc(self.isolate);
            if !cpp_heap.is_null() {
                let object_is_young_and_not_yet_recorded =
                    !from_node.has_old_host() && HeapLayout::in_young_generation(from_node.object());
                if object_is_young_and_not_yet_recorded && self.is_cpp_gc_host_old(cpp_heap, to.raw() as usize) {
                    rt::dcheck!(from_node.is_in_young_list());
                    from_node.set_has_old_host(true);
                }
            }
        }
        set_slot_thread_safe(from, Ptr::null(), MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn set_is_marking(&self, value: bool) {
        rt::dcheck!(self.is_marking == !value);
        self.m().is_marking = value;
    }

    pub unsafe fn set_is_sweeping_on_mutator_thread(&self, value: bool) {
        rt::dcheck!(self.is_sweeping_on_mutator_thread == !value);
        self.m().is_sweeping_on_mutator_thread = value;
    }

    pub unsafe fn set_is_processing_weakness(&self, value: bool) {
        rt::dcheck!(self.is_processing_weakness == !value);
        self.m().is_processing_weakness = value;
    }

    pub unsafe fn get_node_bounds(&self, ret: Ptr<VectorVoid>) {
        *ret.m() = VectorVoid::new();
        let _block_bounds = rt::guard(ret);
        ret.reserve(self.num_blocks);
        let begin = self.blocks.begin();
        let end = self.blocks.end();
        while !begin.eq_2(end) {
            let block = begin.deref();
            ret.push_back_move(pair::with_u1(block.nodes_begin_address(), block.nodes_end_address()));
            begin.inc::<TracedNodeBlockBaseListTraits<OverallListTraits>>();
        }
        sort_with_comp::<
            _,
            _,
            Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
            _,
            _,
            __unwrap_iter_impl<__wrap_iter<Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>>>,
        >(ret.begin_mut(), ret.end_mut(), GetNodeBoundsClosure { _empty: 0 });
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
        &self,
        pair1: pair<Ptr<rt::c_void>, Ptr<rt::c_void>>,
        pair2: pair<Ptr<rt::c_void>, Ptr<rt::c_void>>,
    ) -> bool {
        pair1.first < pair2.first
    }
}

impl TracedHandles {
    /// Updates the list of young nodes that is maintained separately.
    pub unsafe fn update_list_of_young_nodes(&self) {
        let needs_to_mark_as_old = !self.get_cpp_heap_if_unified_young_gc(self.isolate).is_null();
        let mut it = self.young_blocks.begin();
        while !it.eq_2(self.young_blocks.end()) {
            let mut contains_young_node = false;
            let block = it.deref();
            rt::dcheck!(block.in_young_list());
            {
                rt::local!(NodeIteratorImpl, mut begin = block.begin());
                rt::local!(NodeIteratorImpl, mut end = block.end());
                while begin.ne(end.p()) {
                    'next: {
                        let node = begin.deref();
                        if !node.is_in_young_list() {
                            break 'next;
                        }
                        rt::dcheck!(node.is_in_use());
                        if HeapLayout::in_young_generation(node.object()) {
                            contains_young_node = true;
                            // The node was discovered through a cppgc object, which will be
                            // immediately promoted. Remember the object.
                            if needs_to_mark_as_old {
                                node.set_has_old_host(true);
                            }
                        } else {
                            node.set_is_in_young_list(false);
                            node.set_has_old_host(false);
                        }
                    }
                    begin.inc();
                }
            }
            if contains_young_node {
                it.inc::<TracedNodeBlockBaseListTraits<YoungListTraits>>();
            } else {
                it = self.young_blocks.remove_at::<TracedNodeBlockBaseListTraits<YoungListTraits>, TracedNodeBlockBaseListTraits<YoungListTraits>>(it.p());
                rt::dcheck!(!block.in_young_list());
                self.m().num_young_blocks = self.num_young_blocks.wrapping_sub(1);
            }
        }
    }

    /// Deletes empty blocks. Sweeping must not be running.
    pub unsafe fn delete_empty_blocks(&self) {
        // Keep one node block around for fast allocation/deallocation patterns.
        if self.empty_blocks.size() <= 1 {
            return;
        }
        let mut i: usize = 1;
        while i < self.empty_blocks.size() {
            let block = *self.empty_blocks.index_mut(i);
            rt::dcheck!(block.is_empty());
            rt::dcheck!(self.block_size_bytes >= block.size_bytes());
            self.m().block_size_bytes = self.block_size_bytes.wrapping_sub(block.size_bytes());
            TracedNodeBlock::delete(block);
            i += 1;
        }
        self.empty_blocks.resize(1);
        self.empty_blocks.shrink_to_fit();
    }

    pub unsafe fn reset_dead_nodes(&self, should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>) {
        // Manual iteration as the block may be deleted in `free_node()`.
        let it = self.blocks.begin();
        while !it.eq_2(self.blocks.end()) {
            let block = (*Ptr::to(&mut it.post_inc(0))).deref();
            {
                rt::local!(NodeIteratorImpl, mut begin = block.begin());
                rt::local!(NodeIteratorImpl, mut end = block.end());
                while begin.ne(end.p()) {
                    'next: {
                        let node = begin.deref();
                        if !node.is_in_use() {
                            break 'next;
                        }
                        // Detect unreachable nodes first.
                        if !node.markbit() {
                            self.free_node(node, TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE);
                            break 'next;
                        }
                        // Node was reachable. Clear the markbit for the next GC.
                        node.clear_markbit();
                        // TODO(v8:13141): Turn into a DCHECK after some time.
                        check!(
                            !rt::known(should_reset_handle)(
                                self.isolate.heap_mut().raw(),
                                rt::same_bytes(node.location())
                            ),
                            c"!should_reset_handle(isolate_->heap(), node->location())"
                        );
                    }
                    begin.inc();
                }
            }
            if block.in_young_list() {
                DoublyThreadedList::<Ptr<TracedNodeBlock>, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                rt::dcheck!(!block.in_young_list());
                self.m().num_young_blocks = self.num_young_blocks.wrapping_sub(1);
            }
        }
        check!(self.young_blocks.empty::<TracedNodeBlockBaseListTraits<YoungListTraits>>(), c"young_blocks_.empty()");
    }

    pub unsafe fn reset_young_dead_nodes(&self, should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>) {
        // Manual iteration as the block may be deleted in `free_node()`.
        let it = self.young_blocks.begin();
        while !it.eq_2(self.young_blocks.end()) {
            let block = (*Ptr::to(&mut it.post_inc(0))).deref();
            rt::local!(NodeIteratorImpl, mut begin = block.begin());
            rt::local!(NodeIteratorImpl, mut end = block.end());
            while begin.ne(end.p()) {
                'next: {
                    let node = begin.deref();
                    if !node.is_in_young_list() {
                        break 'next;
                    }
                    rt::dcheck!(node.is_in_use());
                    rt::dcheck!(!node.has_old_host() || node.markbit());
                    if !node.markbit() {
                        self.free_node(node, TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE);
                        break 'next;
                    }
                    // Node was reachable. Clear the markbit for the next GC.
                    node.clear_markbit();
                    // TODO(v8:13141): Turn into a DCHECK after some time.
                    check!(
                        !rt::known(should_reset_handle)(self.isolate.heap_mut().raw(), rt::same_bytes(node.location())),
                        c"!should_reset_handle(isolate_->heap(), node->location())"
                    );
                }
                begin.inc();
            }
        }
    }

    pub unsafe fn supports_clearing_weak_non_live_wrappers(&self) -> bool {
        rt::dcheck!(!self.is_marking);
        if !V8_FLAGS.reclaim_unmodified_wrappers.to_value() {
            return false;
        }
        if self.isolate.heap_mut().get_embedder_roots_handler().is_null() {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessor<Derived> {
    pub heap: Ptr<Heap>,
    pub young_blocks: Ptr<DoublyThreadedList<Ptr<TracedNodeBlock>, YoungListTraits>>,
    pub num_young_blocks: usize,
    pub trace_id: usize,
    pub processed_young_blocks: atomic<usize, __atomic_base<usize>>,
    pub _of: PhantomData<Derived>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessorJob<Derived> {
    pub base: JobTask,
    pub derived: Ptr<Derived>,
}

rt::derives!([Derived: Copy] ParallelWeakHandlesProcessorJob<Derived>, base: JobTask);

impl ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn new(derived: Ptr<ClearWeaknessProcessor>) -> Self {
        let mut this = Self { base: JobTask::new(), derived };
        this.vptr = Ptr::new(rt::table!(PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_CLEAR_WEAKNESS_PROCESSOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let processed_young_blocks = self.derived.processed_young_blocks.load(MEMORY_ORDER_RELAXED);
        if self.derived.num_young_blocks < processed_young_blocks {
            return 0;
        }
        if !V8_FLAGS.parallel_reclaim_unmodified_wrappers.to_value() {
            return 1;
        }
        let blocks_left = self.derived.num_young_blocks.wrapping_sub(processed_young_blocks);
        let max_parallel_tasks: usize = 3;
        let blocks_per_task: usize = 8;
        let wanted_tasks = blocks_left.wrapping_add(8 - 1) / blocks_per_task;
        max_parallel_tasks.min(wanted_tasks)
    }
}

impl ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn new(derived: Ptr<ComputeWeaknessProcessor>) -> Self {
        let mut this = Self { base: JobTask::new(), derived };
        this.vptr = Ptr::new(rt::table!(PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_COMPUTE_WEAKNESS_PROCESSOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let processed_young_blocks = self.derived.processed_young_blocks.load(MEMORY_ORDER_RELAXED);
        if self.derived.num_young_blocks < processed_young_blocks {
            return 0;
        }
        if !V8_FLAGS.parallel_reclaim_unmodified_wrappers.to_value() {
            return 1;
        }
        let blocks_left = self.derived.num_young_blocks.wrapping_sub(processed_young_blocks);
        let max_parallel_tasks: usize = 3;
        let blocks_per_task: usize = 8;
        let wanted_tasks = blocks_left.wrapping_add(8 - 1) / blocks_per_task;
        max_parallel_tasks.min(wanted_tasks)
    }
}

impl<Derived: Copy> ParallelWeakHandlesProcessorJob<Derived> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run<const N: u32, const M: u32>(&self, delegate: Ptr<JobDelegate>)
    where
        Self: RunImpl<true> + RunImpl<false>,
    {
        if delegate.is_joining_thread() {
            // DCHECK_NE(GCTracer::Scope::MC_SWEEP, scope_id);
            // DCHECK_NE(GCTracer::Scope::MC_BACKGROUND_SWEEPING, scope_id);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.derived.cast::<ParallelWeakHandlesProcessor<Derived>>().heap().tracer(),
                ScopeId::from_raw(N),
                ThreadKind::Main,
            ));
            // is_main_thread=
            <Self as RunImpl<true>>::run_impl(self, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.derived.cast::<ParallelWeakHandlesProcessor<Derived>>().heap().tracer(),
                ScopeId::from_raw(M),
                ThreadKind::Background,
            ));
            // is_main_thread=
            <Self as RunImpl<false>>::run_impl(self, delegate);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ParallelWeakHandlesProcessorJobVtable<Derived>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn run_impl<const IS_MAIN_THREAD: bool>(&self, delegate: Ptr<JobDelegate>)
    where
        ClearWeaknessProcessor: ProcessBlock<IS_MAIN_THREAD>,
    {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(self.derived.heap().isolate()));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let it = self.derived.young_blocks.begin();
        let mut current: usize = 0;
        let mut index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        while index < self.derived.num_young_blocks {
            while current < index {
                it.post_inc(0);
                current += 1;
            }
            let block = it.deref();
            // DCHECK(block->in_young_list());
            <ClearWeaknessProcessor as ProcessBlock<IS_MAIN_THREAD>>::process_block(&self.derived, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if delegate.should_yield() {
                return;
            }
            index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(self.derived.heap().isolate()));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let it = self.derived.young_blocks.begin();
        let mut current: usize = 0;
        let mut index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        while index < self.derived.num_young_blocks {
            while current < index {
                it.post_inc(0);
                current += 1;
            }
            let block = it.deref();
            // DCHECK(block->in_young_list());
            self.derived.process_block(block);
            // TracedNodeBlock is the minimum granularity of processing.
            if delegate.should_yield() {
                return;
            }
            index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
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
    type_info: ptr::null(),
    slots: ParallelWeakHandlesProcessorJobVtable::<ClearWeaknessProcessor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe {
            (*p0).run::<{ ClearWeaknessProcessor::MAIN_THREAD_SCOPE as u32 }, { ClearWeaknessProcessor::BACKGROUND_THREAD_SCOPE as u32 }>(Ptr::new(p1))
        },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub static PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_COMPUTE_WEAKNESS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessorJobVtable<ComputeWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParallelWeakHandlesProcessorJobVtable::<ComputeWeaknessProcessor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe {
            (*p0).run::<{ ComputeWeaknessProcessor::MAIN_THREAD_SCOPE as u32 }, { ComputeWeaknessProcessor::BACKGROUND_THREAD_SCOPE as u32 }>(Ptr::new(p1))
        },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl<Derived: Copy> ParallelWeakHandlesProcessor<Derived> {
    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        young_blocks: Ptr<DoublyThreadedList<Ptr<TracedNodeBlock>, YoungListTraits>>,
        num_young_blocks: usize,
    ) {
        self.m().heap = heap;
        self.m().young_blocks = young_blocks;
        self.m().num_young_blocks = num_young_blocks;
        self.m().trace_id = self.p().raw() as usize ^ self.heap.tracer().current_epoch() as usize;
        self.m().processed_young_blocks = atomic::<usize, __atomic_base<usize>>::from_value(0);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self)
    where
        unique_ptr<ParallelWeakHandlesProcessorJob<Derived>, default_delete<ParallelWeakHandlesProcessorJob<Derived>>>:
            rt::Destroy,
        ParallelWeakHandlesProcessorJob<Derived>: New<Derived>,
        Derived: RunValue,
    {
        rt::scoped(
            V8::get_current_platform().create_job(
                TaskPriority::UserBlocking,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<
                            ParallelWeakHandlesProcessorJob<Derived>,
                            default_delete<ParallelWeakHandlesProcessorJob<Derived>>,
                        >,
                    >(<ParallelWeakHandlesProcessorJob<Derived> as New<
                        Derived,
                    >>::new(self.p().cast())))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: <Derived as RunValue>::value().p() }),
            ),
        )
        .0
        .join();
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> as New<ClearWeaknessProcessor>: new(derived: Ptr<ClearWeaknessProcessor>) -> Self = Self::new);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> as New<ComputeWeaknessProcessor>: new(derived: Ptr<ComputeWeaknessProcessor>) -> Self = Self::new);

#[cfg(not(feature = "libv8.so"))]
pub trait RunImpl<const IS_MAIN_THREAD: bool>: Sized {
    unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ProcessBlock<const IS_MAIN_THREAD: bool>: Sized {
    unsafe fn process_block(&self, block: Ptr<TracedNodeBlock>);
}

#[cfg(not(feature = "libv8.so"))]
impl<const IS_MAIN_THREAD: bool> RunImpl<IS_MAIN_THREAD> for ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>
where
    ClearWeaknessProcessor: ProcessBlock<IS_MAIN_THREAD>,
{
    #[inline(always)]
    unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>) {
        ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::run_impl::<IS_MAIN_THREAD>(self, delegate)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: bool> RunImpl<N> for ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> {
    #[inline(always)]
    unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>) {
        ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::run_impl(self, delegate)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait New<Derived>: Sized {
    unsafe fn new(derived: Ptr<Derived>) -> Self;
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

rt::derives!(ComputeWeaknessProcessor, base: ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>);

impl ComputeWeaknessProcessor {
    pub const MAIN_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;

    pub const BACKGROUND_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        young_blocks: Ptr<DoublyThreadedList<Ptr<TracedNodeBlock>, YoungListTraits>>,
        num_young_blocks: usize,
    ) {
        ParallelWeakHandlesProcessor::<Self>::construct(self, heap, young_blocks, num_young_blocks);
    }

    #[inline]
    pub unsafe fn process_block(&self, block: Ptr<TracedNodeBlock>) {
        rt::local!(NodeIteratorImpl, mut begin = block.begin());
        rt::local!(NodeIteratorImpl, mut end = block.end());
        while begin.ne(end.p()) {
            'next: {
                let node = begin.deref();
                if !node.is_in_young_list() {
                    break 'next;
                }
                // DCHECK(node->is_in_use());
                // DCHECK(!node->is_weak());
                if node.is_droppable() && JSObject::is_unmodified_api_object(node.location()) {
                    node.set_weak(true);
                }
            }
            begin.inc();
        }
    }
}

impl TracedHandles {
    /// Computes whether young weak objects should be considered roots for young
    /// generation garbage collections  or just be treated weakly. Per default
    /// objects are considered as roots. Objects are treated not as root when both
    /// - `JSObject::is_unmodified_api_object` returns true;
    /// - the `EmbedderRootsHandler` also does not consider them as roots;
    pub unsafe fn compute_weakness_for_young_objects(&self) {
        if !self.supports_clearing_weak_non_live_wrappers() {
            return;
        }
        rt::local!(
            job = ComputeWeaknessProcessor::construct(
                self.isolate.heap_mut(),
                self.young_blocks.p(),
                self.num_young_blocks
            )
        );
        job.run();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeaknessProcessor {
    pub base: ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
    pub visitor: Ptr<RootVisitor>,
    pub handler: Ptr<EmbedderRootsHandler>,
    pub should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
}

rt::derives!(ClearWeaknessProcessor, base: ParallelWeakHandlesProcessor<ClearWeaknessProcessor>);

impl ClearWeaknessProcessor {
    pub const MAIN_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_TRACED_HANDLES_RESET_PARALLEL;

    pub const BACKGROUND_THREAD_SCOPE: ScopeId = ScopeId::SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL;

    #[inline]
    pub unsafe fn construct(
        &self,
        young_blocks: Ptr<DoublyThreadedList<Ptr<TracedNodeBlock>, YoungListTraits>>,
        num_young_blocks: usize,
        heap: Ptr<Heap>,
        visitor: Ptr<RootVisitor>,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        ParallelWeakHandlesProcessor::<Self>::construct(self, heap, young_blocks, num_young_blocks);
        self.m().visitor = visitor;
        self.m().handler = heap.get_embedder_roots_handler();
        self.m().should_reset_handle = should_reset_handle;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn process_block_no_is_main_thread(&self, block: Ptr<TracedNodeBlock>) {
        let saved_used_nodes_in_block = block.used();
        {
            rt::local!(NodeIteratorImpl, mut begin = block.begin());
            rt::local!(NodeIteratorImpl, mut end = block.end());
            while begin.ne(end.p()) {
                'next: {
                    let node = begin.deref();
                    if !node.is_weak() {
                        break 'next;
                    }
                    // DCHECK(node->is_in_use());
                    // DCHECK(node->is_in_young_list());
                    let should_reset: bool =
                        rt::known(self.should_reset_handle)(self.heap().raw(), rt::same_bytes(node.location()));
                    if should_reset {
                        let mut slot = node.location();
                        let node_cleared = self.handler.dyn_try_reset_root(slot.p().cast());
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            node.set_raw_object_non_atomic(TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        // DCHECK(!node->is_in_use());
                        // DCHECK(!node->is_weak());
                        } else {
                            block.set_reprocessing(true);
                        }
                    } else {
                        node.set_weak(false);
                        if !self.visitor.is_null() {
                            self.visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                        }
                    }
                }
                begin.inc();
            }
        }
        // DCHECK_GE(saved_used_nodes_in_block, block->used());
        block.set_locally_freed(saved_used_nodes_in_block.wrapping_sub(block.used()) as u16);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn process_block_is_main_thread(&self, block: Ptr<TracedNodeBlock>) {
        let saved_used_nodes_in_block = block.used();
        {
            rt::local!(NodeIteratorImpl, mut begin = block.begin());
            rt::local!(NodeIteratorImpl, mut end = block.end());
            while begin.ne(end.p()) {
                'next: {
                    let node = begin.deref();
                    if !node.is_weak() {
                        break 'next;
                    }
                    // DCHECK(node->is_in_use());
                    // DCHECK(node->is_in_young_list());
                    let should_reset: bool =
                        rt::known(self.should_reset_handle)(self.heap().raw(), rt::same_bytes(node.location()));
                    if should_reset {
                        let mut slot = node.location();
                        let node_cleared = true;
                        self.handler.reset_root(slot.p().cast());
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            node.set_raw_object_non_atomic(TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        // DCHECK(!node->is_in_use());
                        // DCHECK(!node->is_weak());
                        } else {
                            block.set_reprocessing(true);
                        }
                    } else {
                        node.set_weak(false);
                        if !self.visitor.is_null() {
                            self.visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                        }
                    }
                }
                begin.inc();
            }
        }
        // DCHECK_GE(saved_used_nodes_in_block, block->used());
        block.set_locally_freed(saved_used_nodes_in_block.wrapping_sub(block.used()) as u16);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClearWeaknessProcessor as ProcessBlock<false>: process_block(&self, block: Ptr<TracedNodeBlock>) = Self::process_block_no_is_main_thread);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClearWeaknessProcessor as ProcessBlock<true>: process_block(&self, block: Ptr<TracedNodeBlock>) = Self::process_block_is_main_thread);

impl TracedHandles {
    /// Processes the weak objects that have been computed in
    /// `compute_weakness_for_young_objects()`.
    pub unsafe fn process_weak_young_objects(
        &self,
        visitor: Ptr<RootVisitor>,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        if !self.supports_clearing_weak_non_live_wrappers() {
            return;
        }
        let heap = self.isolate.heap_mut();
        // reset_root() below should not trigger allocations in CppGC.
        let cpp_heap = CppHeap::from(heap.cpp_heap());
        cpp_heap.enter_disallow_gc_scope();
        cpp_heap.enter_no_gc_scope();
        self.m().disable_block_handling_on_free = true;
        rt::local!(
            job = ClearWeaknessProcessor::construct(
                self.young_blocks.p(),
                self.num_young_blocks,
                heap,
                visitor,
                should_reset_handle
            )
        );
        job.run();
        self.m().disable_block_handling_on_free = false;
        // Post processing on block level.
        let it = self.young_blocks.begin();
        while !it.eq_2(self.young_blocks.end()) {
            let block = it.deref();
            // Avoid iterator invalidation by incrementing iterator here before a block
            // is possible removed below.
            it.post_inc(0);
            rt::dcheck!(block.in_young_list());
            // Freeing a node will not make the block fuller, so is_full() should mean
            // that the block was already not usable before freeing.
            check_implies!(
                block.is_full(),
                !self.usable_blocks.contains(block),
                c"block->IsFull() implies !usable_blocks_.Contains(block)"
            );
            if !block.is_full() && !block.is_empty() {
                // A block is usable but may have been full before. Check if we need to
                // add it to the usable blocks.
                if !self.usable_blocks.contains(block) {
                    // DCHECK(!block->InUsableList());
                    self.usable_blocks.push_front::<TracedNodeBlockBaseListTraits<UsableListTraits>>(block);
                    // DCHECK(block->InUsableList());
                }
            } else if block.is_empty() {
                // A non-empty block got empty during freeing. The block must not require
                // reprocessing which would mean that at least one node was not yet freed.
                rt::dcheck!(!block.needs_reprocessing());
                if self.usable_blocks.contains(block) {
                    // DCHECK(block->InUsableList());
                    DoublyThreadedList::<Ptr<TracedNodeBlock>, UsableListTraits>::remove::<
                        TracedNodeBlockBaseListTraits<UsableListTraits>,
                    >(block);
                    // DCHECK(!block->InUsableList());
                }
                DoublyThreadedList::<Ptr<TracedNodeBlock>, OverallListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<OverallListTraits>,
                >(block);
                rt::dcheck!(block.in_young_list());
                DoublyThreadedList::<Ptr<TracedNodeBlock>, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                rt::dcheck!(!block.in_young_list());
                self.m().num_young_blocks = self.num_young_blocks.wrapping_sub(1);
                self.empty_blocks.push_back_copy(block);
                self.m().num_blocks = self.num_blocks.wrapping_sub(1);
            }
            let v = block.consume_locally_freed() as usize;
            self.m().used_nodes = self.used_nodes.wrapping_sub(v);
            // Handle reprocessing of blocks because `TryReset()` was not able to reset
            // a node concurrently.
            if !block.needs_reprocessing() {
                continue;
            }
            block.set_reprocessing(false);
            // is_main_thread=
            job.process_block_is_main_thread(block);
            rt::dcheck!(!block.needs_reprocessing());
            // The nodes are fully freed and accounted but still reported as locally
            // freed as we reuse the processor.
            block.consume_locally_freed();
            // DCHECK_GT(locally_freed, 0);
        }
        cpp_heap.leave_no_gc_scope();
        cpp_heap.leave_disallow_gc_scope();
    }

    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>) {
        let begin = self.blocks.begin();
        let end = self.blocks.end();
        while !begin.eq_2(end) {
            {
                let block = begin.deref();
                rt::local!(NodeIteratorImpl, mut begin_2 = block.begin());
                rt::local!(NodeIteratorImpl, mut end_2 = block.end());
                while begin_2.ne(end_2.p()) {
                    'next: {
                        let node = begin_2.deref();
                        if !node.is_in_use() {
                            break 'next;
                        }
                        visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                    }
                    begin_2.inc();
                }
            }
            begin.inc::<TracedNodeBlockBaseListTraits<OverallListTraits>>();
        }
    }

    pub unsafe fn iterate_young(&self, visitor: Ptr<RootVisitor>) {
        let begin = self.young_blocks.begin();
        let end = self.young_blocks.end();
        while !begin.eq_2(end) {
            {
                let block = begin.deref();
                rt::local!(NodeIteratorImpl, mut begin_2 = block.begin());
                rt::local!(NodeIteratorImpl, mut end_2 = block.end());
                while begin_2.ne(end_2.p()) {
                    'next: {
                        let node = begin_2.deref();
                        if !node.is_in_young_list() {
                            break 'next;
                        }
                        rt::dcheck!(node.is_in_use());
                        visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                    }
                    begin_2.inc();
                }
            }
            begin.inc::<TracedNodeBlockBaseListTraits<YoungListTraits>>();
        }
    }

    pub unsafe fn iterate_young_roots(&self, visitor: Ptr<RootVisitor>) {
        rt::dcheck!(!self.is_marking);
        let begin = self.young_blocks.begin();
        let end = self.young_blocks.end();
        while !begin.eq_2(end) {
            {
                let block = begin.deref();
                rt::dcheck!(block.in_young_list());
                rt::local!(NodeIteratorImpl, mut begin_2 = block.begin());
                rt::local!(NodeIteratorImpl, mut end_2 = block.end());
                while begin_2.ne(end_2.p()) {
                    'next: {
                        let node = begin_2.deref();
                        if !node.is_in_young_list() {
                            break 'next;
                        }
                        rt::dcheck!(node.is_in_use());
                        if node.is_weak() {
                            break 'next;
                        }
                        visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                    }
                    begin_2.inc();
                }
            }
            begin.inc::<TracedNodeBlockBaseListTraits<YoungListTraits>>();
        }
    }

    pub unsafe fn iterate_and_mark_young_roots_with_old_hosts(&self, visitor: Ptr<RootVisitor>) {
        rt::dcheck!(!self.is_marking);
        let begin = self.young_blocks.begin();
        let end = self.young_blocks.end();
        while !begin.eq_2(end) {
            {
                let block = begin.deref();
                rt::local!(NodeIteratorImpl, mut begin_2 = block.begin());
                rt::local!(NodeIteratorImpl, mut end_2 = block.end());
                while begin_2.ne(end_2.p()) {
                    'next: {
                        let node = begin_2.deref();
                        if !node.is_in_young_list() {
                            break 'next;
                        }
                        rt::dcheck!(node.is_in_use());
                        if !node.has_old_host() {
                            break 'next;
                        }
                        if node.is_weak() {
                            break 'next;
                        }
                        node.set_markbit();
                        check!(
                            HeapLayout::in_young_generation(node.object()),
                            c"HeapLayout::InYoungGeneration(node->object())"
                        );
                        visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                    }
                    begin_2.inc();
                }
            }
            begin.inc::<TracedNodeBlockBaseListTraits<YoungListTraits>>();
        }
    }

    pub unsafe fn iterate_young_roots_with_old_hosts_for_testing(&self, visitor: Ptr<RootVisitor>) {
        rt::dcheck!(!self.is_marking);
        let begin = self.young_blocks.begin();
        let end = self.young_blocks.end();
        while !begin.eq_2(end) {
            {
                let block = begin.deref();
                rt::local!(NodeIteratorImpl, mut begin_2 = block.begin());
                rt::local!(NodeIteratorImpl, mut end_2 = block.end());
                while begin_2.ne(end_2.p()) {
                    'next: {
                        let node = begin_2.deref();
                        if !node.is_in_young_list() {
                            break 'next;
                        }
                        rt::dcheck!(node.is_in_use());
                        if !node.has_old_host() {
                            break 'next;
                        }
                        if node.is_weak() {
                            break 'next;
                        }
                        visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                    }
                    begin_2.inc();
                }
            }
            begin.inc::<TracedNodeBlockBaseListTraits<YoungListTraits>>();
        }
    }

    pub unsafe fn destroy_with_location(location: Ptr<usize>) {
        if location.is_null() {
            return;
        }
        let node = TracedNode::from_location_mut(location);
        let node_block = TracedNodeBlock::from_mut(node);
        let traced_handles = node_block.traced_handles();
        traced_handles.destroy_with_node_block(node_block, node);
    }

    pub unsafe fn copy_usize(from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) {
        rt::dcheck!(!(*from).is_null());
        rt::dcheck!((*to).is_null());
        let from_node = TracedNode::from_location(*from);
        let node_block = TracedNodeBlock::from(from_node);
        let traced_handles = node_block.traced_handles();
        traced_handles.copy(from_node, to);
    }

    pub unsafe fn move_(from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) {
        // Fast path for moving from an empty reference.
        if (*from).is_null() {
            Self::destroy_with_location(*to);
            set_slot_thread_safe(to, Ptr::null(), MEMORY_ORDER_RELAXED);
            return;
        }
        let from_node = TracedNode::from_location_mut(*from);
        let node_block = TracedNodeBlock::from_mut(from_node);
        let traced_handles = node_block.traced_handles();
        traced_handles.move_traced_node(from_node, from, to);
    }
}

pub unsafe fn mark_object(obj: TaggedObject, node: Ptr<TracedNode>, mark_mode: MarkMode) -> TaggedObject {
    if matches!(mark_mode, MarkMode::OnlyYoung) && !node.is_in_young_list() {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    node.set_markbit();
    // Being in the young list, the node may still point to an old object, in
    // which case we want to keep the node marked, but not follow the reference.
    if matches!(mark_mode, MarkMode::OnlyYoung) && !HeapLayout::in_young_generation(obj) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    obj
}

impl TracedHandles {
    pub unsafe fn mark(location: Ptr<usize>, mark_mode: MarkMode) -> TaggedObject {
        // The load synchronizes internal bitfields that are also read atomically
        // from the concurrent marker. The counterpart is `TracedNode::publish()`.
        let object =
            TaggedObject::with_usize(location.cast::<atomic<usize, __atomic_base<usize>>>().load(MEMORY_ORDER_ACQUIRE));
        let node = TracedNode::from_location_mut(location);
        rt::dcheck!(node.is_in_use());
        mark_object(object, node, mark_mode)
    }

    // DCHECK_NOT_NULL(node);
    // DCHECK(node->is_in_use());
    pub unsafe fn mark_conservatively(node: Ptr<TracedNode>, mark_mode: MarkMode) -> TaggedObject {
        mark_object(node.object(), node, mark_mode)
    }

    pub unsafe fn is_valid_in_use_node(location: Ptr<usize>) -> bool {
        let node = TracedNode::from_location(location);
        // This method is called after mark bits have been cleared.
        rt::dcheck!(!node.markbit());
        // Released nodes are zapped with one of the `kTracedHandle*zap_value`s, see
        // `TracedNodeBlock::free_node()`, and never with `GLOBAL_HANDLE_ZAP_VALUE`.
        check_implies!(
            node.is_in_use(),
            !is_traced_handle_zap_value(node.raw_object()),
            c"node->is_in_use() implies !IsTracedHandleZapValue(node->raw_object())"
        );
        check_implies!(
            !node.is_in_use(),
            is_traced_handle_zap_value(node.raw_object()),
            c"!node->is_in_use() implies IsTracedHandleZapValue(node->raw_object())"
        );
        node.is_in_use()
    }

    pub unsafe fn has_young(&self) -> bool {
        !self.young_blocks.empty::<TracedNodeBlockBaseListTraits<YoungListTraits>>()
    }
}

impl ConservativeTracedHandlesNodeScanner {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        isolate.traced_handles().get_node_bounds(self.traced_node_bounds.p());
    }

    pub unsafe fn try_get_node_from_inner_pointer(
        inner_location: Ptr<usize>,
        traced_node_block_base: Ptr<usize>,
    ) -> Ptr<TracedNode> {
        // Compute the `TracedNode` address based on its inner pointer.
        let delta = (inner_location.raw() as usize).wrapping_sub(traced_node_block_base.raw() as usize) as isize;
        let index = delta as usize / size_of::<TracedNode>();
        let node = traced_node_block_base.cast::<TracedNode>().add(index);
        if !node.is_in_use() {
            return Ptr::null();
        }
        node
    }

    pub unsafe fn try_find_node(&self, hint: Ptr<rt::c_void>) -> Ptr<TracedNode> {
        let upper_it = upper_bound_2(
            self.traced_node_bounds.begin(),
            self.traced_node_bounds.end(),
            hint.p(),
            TryFindNodeClosure { _empty: 0 },
        );
        // Also checks emptiness as begin() == end() on empty bounds.
        if eq_wrap_iter(upper_it, self.traced_node_bounds.begin()) {
            return Ptr::null();
        }
        let bounds = next(upper_it, -1);
        if hint < bounds.second {
            return Self::try_get_node_from_inner_pointer(hint.cast(), bounds.first.cast());
        }
        Ptr::null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFindNodeClosure {
    pub _empty: u8,
}

impl TryFindNodeClosure {
    #[inline]
    pub unsafe fn call(&self, needle: Ptr<rt::c_void>, pair: pair<Ptr<rt::c_void>, Ptr<rt::c_void>>) -> bool {
        needle < pair.first
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/handles/traced_handles.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
