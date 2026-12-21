// Copyright 2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h, src/handles/global-handles.cc, src/handles/global-handles.h

use crate::include::v8_callbacks::{
    GCCallbackFlags, GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE, GC_CALLBACK_FLAG_FORCED,
    GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING, GC_TYPE_PROCESS_WEAK_CALLBACKS, NO_GC_CALLBACK_FLAGS,
};
use crate::include::v8_internal::{Internals, NULL_ADDRESS};
use crate::include::v8_persistent_handle::PersistentHandleVisitor;
use crate::include::v8_platform::Task;
use crate::include::v8_profiler::HeapProfiler;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_weak_callback_info::{EMBEDDER_FIELDS_IN_WEAK_CALLBACK, WeakCallbackType};
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::functional::function_6;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_410_VALUE, source_location};
use crate::lib::utility::make_pair;
use crate::lib::vector::{VectorGlobalHandlesNode, vector, vector_2};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::growing_circular_queue::GrowingCircularQueue;
use crate::src::base::logging::{check, check_with_msg, v8_fatal};
use crate::src::common::assert_scope::{DisallowJSObjectModification, DisallowJavascriptExecution};
use crate::src::common::globals::{GLOBAL_HANDLE_ZAP_VALUE, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{GCCallbacksScope, Heap, HeapStats, StrongRootAllocatorUsize};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{HeapObject, is_js_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullObjectSlot, memset_pointer};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedUnion};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::tasks::task_utils::make_cancelable_task;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_weak_callback_info::WeakCallbackInfo;
#[cfg(feature = "libv8.so")]
use crate::include::v8_persistent_handle::Persistent;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::assert_scope::AllowJSObjectModification, src::common::assert_scope::AllowJavascriptExecution,
    src::heap::heap::HeapState,
};

/// Global handles hold handles that are independent of stack-state and can have
/// callbacks and finalizers attached to them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles {
    pub isolate: Ptr<Isolate>,
    pub regular_nodes: unique_ptr<NodeSpace, default_delete<NodeSpace>>,
    /// Contains all nodes holding young objects. Note: when the list
    /// is accessed, some of the objects may have been promoted already.
    pub young_nodes: vector<Ptr<GlobalHandlesNode>, allocator<Ptr<GlobalHandlesNode>>>,
    pub pending_phantom_callbacks: VectorGlobalHandlesNode,
    pub second_pass_callbacks: vector<PendingPhantomCallback, allocator<PendingPhantomCallback>>,
    pub second_pass_callbacks_task_posted: bool,
    pub last_gc_custom_callbacks: usize,
}

impl GlobalHandles {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn has_young(&self) -> bool { !self.young_nodes.empty() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingPhantomCallback {
    pub callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
    pub parameter: Ptr<rt::c_void>,
    pub embedder_fields: [Ptr<rt::c_void>; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvocationType {
    FirstPass,
    SecondPass,
}

#[cfg(not(feature = "libv8.so"))]
impl PendingPhantomCallback {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        parameter: Ptr<rt::c_void>,
        embedder_fields: Ptr<Ptr<rt::c_void>>,
    ) -> Self {
        let mut this = Self { callback, parameter, embedder_fields: rt::room!([Ptr<rt::c_void>; 2]) };
        for i in 0..EMBEDDER_FIELDS_IN_WEAK_CALLBACK {
            *this.embedder_fields.p().cast::<Ptr<rt::c_void>>().offset(i as isize).m() =
                *embedder_fields.offset(i as isize);
        }
        this
    }

    #[inline]
    pub unsafe fn callback(&self) -> Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)> { self.callback }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EternalHandles {
    pub size: i32,
    pub blocks: vector<Ptr<usize>, allocator<Ptr<usize>>>,
    pub young_node_indices: vector<i32, allocator<i32>>,
}

impl EternalHandles {
    #[inline]
    pub unsafe fn new() -> Self { Self { size: 0, blocks: vector::new(), young_node_indices: vector::new() } }

    /// Grab the handle for an existing EternalHandle.
    #[inline]
    pub unsafe fn get(&self, index: i32) -> Handle<Object> { Handle::with_location(self.get_location(index)) }

    #[inline]
    pub unsafe fn handles_count(&self) -> usize { self.size as usize }

    pub const SHIFT: i32 = 8;

    pub const SIZE: i32 = 1 << Self::SHIFT;

    pub const MASK: i32 = 0xff;

    /// Gets the slot for an index. This returns an Address* rather than an
    /// ObjectSlot in order to avoid #including slots.h in this header file.
    #[inline]
    // DCHECK(index >= 0 && index < size);
    pub unsafe fn get_location(&self, index: i32) -> Ptr<usize> {
        (*self.blocks.index_mut((index >> Self::SHIFT) as usize)).offset((index & Self::MASK) as isize)
    }
}

/// A vector of global Handles which automatically manages the backing of those
/// Handles as a vector of strong-rooted addresses. Handles returned by the
/// vector are valid as long as they are present in the vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleVector<T> {
    pub locations: vector_2<usize, StrongRootAllocatorUsize>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> GlobalHandleVector<T> {
    #[inline]
    pub unsafe fn destroy(&self) { self.locations.destroy(); }

    #[inline]
    pub unsafe fn push(&self, val: Tagged<T>) { self.locations.push_back_usize(Ptr::to(&mut val.base.base.ptr())); }

    #[inline]
    pub unsafe fn begin(&self) -> GlobalHandleVectorIterator<T> {
        GlobalHandleVectorIterator::new(self.locations.begin())
    }

    #[inline]
    pub unsafe fn end(&self) -> GlobalHandleVectorIterator<T> { GlobalHandleVectorIterator::new(self.locations.end()) }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        Self {
            locations: vector_2::<usize, StrongRootAllocatorUsize>::new(StrongRootAllocatorUsize::new(heap)),
            _of: PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleVectorIterator<T> {
    pub it: __wrap_iter<Ptr<usize>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> GlobalHandleVectorIterator<T> {
    #[inline]
    pub unsafe fn new(it: __wrap_iter<Ptr<usize>>) -> Self { Self { it, _of: PhantomData } }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.it.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Handle_2<T> { Handle_2::with_location(self.it.deref()) }

    #[inline]
    pub unsafe fn ne(&self, that: Self) -> bool { !eq_wrap_iter(self.it, that.it) }
}

impl GlobalHandleVector<HeapObject> {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.locations.empty() }

    #[inline]
    pub unsafe fn push_heap_object(&self, val: TaggedHeapObject) {
        self.locations.push_back_usize(Ptr::to(&mut val.base.ptr()));
    }

    /// Handles into the GlobalHandleVector become invalid when they are removed,
    /// so "pop" returns a raw object rather than a handle.
    #[inline]
    pub unsafe fn pop(&self) -> TaggedHeapObject {
        let obj = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(*self.locations.back()));
        self.locations.pop_back();
        obj
    }
}

/// A circular queue of global Handles which automatically manages the backing of
/// those Handles as a queue of strong-rooted addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleCircularQueue {
    pub locations: GrowingCircularQueue<usize, StrongRootAllocatorUsize>,
}

impl GlobalHandleCircularQueue {
    #[inline]
    pub unsafe fn destroy(&self) { self.locations.destroy(); }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.locations.empty() }

    #[inline]
    pub unsafe fn enqueue(&self, val: TaggedHeapObject) { self.locations.enqueue(val.base.ptr()); }

    #[inline]
    pub unsafe fn dequeue(&self) -> TaggedHeapObject {
        cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(self.locations.dequeue()))
    }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        Self { locations: GrowingCircularQueue::new(StrongRootAllocatorUsize::new(heap)) }
    }
}

impl GlobalHandles {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn create<T: Copy>(&self, value: Tagged<T>) -> Handle_2<T> {
        // The compiler should only pick this method if T is not Object.
        cast::<T, Object, _, _>(self.create_object(TaggedObject::from_tagged_impl(value.base.base)))
    }

    #[inline]
    pub unsafe fn create_2<T: Copy>(&self, value: Tagged<T>) -> Handle_2<T> {
        // The compiler should only pick this method if T is not Object.
        trusted_cast::<T, Object, _, _>(self.create_object(TaggedObject::from_tagged_impl(value.base.base)))
    }

    #[inline]
    pub unsafe fn create_union<T: Copy>(&self, value: TaggedUnion<T>) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        cast::<T, Object, _, _>(self.create_object(TaggedObject::from_tagged_impl(value.base.base)))
    }

    #[inline]
    pub unsafe fn create_fixed_array(
        &self,
        value: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
    ) -> Handle<ReadOnly<FixedArray>> {
        // The compiler should only pick this method if T is not Object.
        cast::<ReadOnly<FixedArray>, Object, _, _>(
            self.create_object(TaggedObject::from_tagged_impl(value.base.base.base)),
        )
    }
}

pub const BLOCK_SIZE: usize = 256;

/// Various internal weakness types for Persistent and Global handles.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WeaknessType {
    /// Weakness with custom callback and an embedder-provided parameter.
    Callback,
    /// Weakness with custom callback and an embedder-provided parameter. In
    /// addition the first two embedder fields are passed along. Note that the
    /// internal fields must contain aligned non-V8 pointers. Getting pointers to
    /// V8 objects through this interface would be GC unsafe so in that case the
    /// embedder gets a null pointer instead.
    CallbackWithTwoEmbedderFields,
    /// Weakness where the handle is automatically reset in the garbage collector
    /// when the object is no longer reachable.
    NoCallback,
}

impl WeaknessType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Callback as i32 || number > Self::NoCallback as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeBlock {
    pub nodes: [GlobalHandlesNode; BLOCK_SIZE],
    pub next: Ptr<NodeBlock>,
    pub global_handles: Ptr<GlobalHandles>,
    pub space: Ptr<NodeSpace>,
    pub next_used: Ptr<NodeBlock>,
    pub prev_used: Ptr<NodeBlock>,
    pub used_nodes: u32,
}

impl NodeBlock {
    #[inline]
    pub unsafe fn construct(&self, global_handles: Ptr<GlobalHandles>, space: Ptr<NodeSpace>, next: Ptr<Self>) {
        rt::construct_array(self.nodes.p().cast::<GlobalHandlesNode>(), rt::len(self.nodes.p()), |e_1| {
            *e_1.m() = GlobalHandlesNode::new()
        });
        self.m().next = next;
        self.m().global_handles = global_handles;
        self.m().space = space;
        self.m().next_used = Ptr::null();
        self.m().prev_used = Ptr::null();
        self.m().used_nodes = 0;
    }

    #[inline]
    pub unsafe fn at(&self, index: usize) -> Ptr<GlobalHandlesNode> {
        self.nodes.p().cast::<GlobalHandlesNode>().add(index)
    }

    #[inline]
    pub unsafe fn space(&self) -> Ptr<NodeSpace> { self.space }

    #[inline]
    pub unsafe fn global_handles(&self) -> Ptr<GlobalHandles> { self.global_handles }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn next_used(&self) -> Ptr<Self> { self.next_used }

    #[inline(always)]
    pub unsafe fn from(node: Ptr<GlobalHandlesNode>) -> Ptr<Self> {
        let first_node = node.offset((node.index() as isize).wrapping_neg());
        let block = first_node.cast::<Self>();
        // DCHECK_EQ(node, block->at(node->index()));
        block
    }

    #[inline(always)]
    pub unsafe fn increase_usage(&self) -> bool {
        // DCHECK_LT(used_nodes, BLOCK_SIZE);
        let v = self.used_nodes;
        self.m().used_nodes = v.wrapping_add(1);
        v == 0
    }

    #[inline(always)]
    pub unsafe fn list_add(&self, top: Ptr<Ptr<Self>>) {
        let old_top = *top;
        *top.m() = self.p();
        self.m().next_used = old_top;
        self.m().prev_used = Ptr::null();
        if !old_top.is_null() {
            old_top.m().prev_used = self.p();
        }
    }

    #[inline(always)]
    pub unsafe fn decrease_usage(&self) -> bool {
        // DCHECK_GT(used_nodes, 0);
        self.m().used_nodes = self.used_nodes.wrapping_sub(1);
        self.used_nodes == 0
    }

    #[inline(always)]
    pub unsafe fn list_remove(&self, top: Ptr<Ptr<Self>>) {
        if !self.next_used.is_null() {
            self.next_used.m().prev_used = self.prev_used;
        }
        if !self.prev_used.is_null() {
            self.prev_used.m().next_used = self.next_used;
        }
        if self.p() == *top {
            *top.m() = self.next_used;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeIterator {
    pub block: Ptr<NodeBlock>,
    pub index: usize,
}

impl NodeIterator {
    #[inline]
    pub unsafe fn new(block: Ptr<NodeBlock>) -> Self { Self { block, index: 0 } }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.block != other.block }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().index = self.index.wrapping_add(1);
        if self.index < BLOCK_SIZE {
            return self.p();
        }
        self.m().index = 0;
        self.m().block = self.block.next_used();
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<GlobalHandlesNode> { self.block.at(self.index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeSpace {
    pub global_handles: Ptr<GlobalHandles>,
    pub first_block: Ptr<NodeBlock>,
    pub first_used_block: Ptr<NodeBlock>,
    pub first_free: Ptr<GlobalHandlesNode>,
    pub blocks: usize,
    pub handles_count: usize,
}

impl NodeSpace {
    #[inline]
    pub unsafe fn new(global_handles: Ptr<GlobalHandles>) -> Self {
        Self {
            global_handles,
            first_block: Ptr::null(),
            first_used_block: Ptr::null(),
            first_free: Ptr::null(),
            blocks: 0,
            handles_count: 0,
        }
    }

    #[inline]
    pub unsafe fn begin(&self) -> NodeIterator { NodeIterator::new(self.first_used_block) }

    #[inline]
    pub unsafe fn end(&self) -> NodeIterator { NodeIterator::new(Ptr::null()) }

    #[inline]
    pub unsafe fn total_size(&self) -> usize {
        self.blocks.wrapping_mul(size_of::<GlobalHandlesNode>()).wrapping_mul(BLOCK_SIZE)
    }

    #[inline]
    pub unsafe fn handles_count(&self) -> usize { self.handles_count }

    pub unsafe fn destroy(&self) {
        let mut block = self.first_block;
        while !block.is_null() {
            let tmp = block.next();
            if !block.is_null() {
                rt::operator_delete(block.cast::<rt::c_void>());
            }
            block = tmp;
        }
    }

    #[inline(always)]
    pub unsafe fn allocate(&self) -> Ptr<GlobalHandlesNode> {
        if self.first_free.is_null() {
            let p = rt::operator_new(size_of::<NodeBlock>()).cast::<NodeBlock>();
            p.construct(self.global_handles, self.p(), self.first_block);
            self.m().first_block = p;
            self.m().blocks = self.blocks.wrapping_add(1);
            self.put_nodes_on_free_list(self.first_block);
        }
        // DCHECK_NOT_NULL(first_free);
        let node = self.first_free;
        self.m().first_free = self.first_free.next_free();
        let block = NodeBlock::from(node);
        if block.increase_usage() {
            block.list_add(self.first_used_block.p());
        }
        self.global_handles.isolate().counters().global_handles().increment(1);
        self.m().handles_count = self.handles_count.wrapping_add(1);
        node
    }

    pub unsafe fn put_nodes_on_free_list(&self, block: Ptr<NodeBlock>) {
        let mut i = (BLOCK_SIZE - 1) as i32;
        while i >= 0 {
            let node = block.at(i as usize);
            let index = i as u8;
            // DCHECK_EQ(i, index);
            node.set_index(index);
            node.free(self.first_free);
            self.m().first_free = node;
            i -= 1;
        }
    }

    pub unsafe fn release(node: Ptr<GlobalHandlesNode>) {
        let block = NodeBlock::from(node);
        block.space().free(node);
    }

    #[inline(always)]
    pub unsafe fn free(&self, node: Ptr<GlobalHandlesNode>) {
        check!(node.is_in_use(), c"node->IsInUse()");
        node.release(self.first_free);
        self.m().first_free = node;
        let block = NodeBlock::from(node);
        if block.decrease_usage() {
            block.list_remove(self.first_used_block.p());
        }
        self.global_handles.isolate().counters().global_handles().decrement(1);
        self.m().handles_count = self.handles_count.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeBase {
    /// Storage for object pointer.
    ///
    /// Placed first to avoid offset computation. The stored data is equivalent to
    /// an Object. It is stored as a plain Address for convenience (smallest number
    /// of casts), and because it is a private implementation detail: the public
    /// interface provides type safety.
    pub object: usize,
    /// Class id set by the embedder.
    pub class_id: u16,
    /// Index in the containing handle block.
    pub index: u8,
    pub flags: u8,
    /// The meaning of this field depends on node state:
    /// - Node in free list: Stores next free node pointer.
    /// - Otherwise, specific to the node implementation.
    pub data: NodeBaseUnion,
}

/// The meaning of this field depends on node state:
/// - Node in free list: Stores next free node pointer.
/// - Otherwise, specific to the node implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeBaseUnion {
    pub next_free: Ptr<GlobalHandlesNode>,
}

impl NodeBaseUnion {
    #[inline(always)]
    pub unsafe fn parameter(&self) -> Ptr<Ptr<rt::c_void>> {
        Ptr::new(&raw const self.next_free as *mut Ptr<rt::c_void>)
    }
}

impl NodeBase {
    #[inline]
    pub unsafe fn from_location(location: Ptr<usize>) -> Ptr<GlobalHandlesNode> { location.cast() }

    #[inline]
    // DCHECK_EQ(offsetof(NodeBase, object), 0);
    // DCHECK_EQ(offsetof(NodeBase, class_id), Internals::NODE_CLASS_ID_OFFSET);
    // DCHECK_EQ(offsetof(NodeBase, flags), Internals::NODE_FLAGS_OFFSET);
    pub unsafe fn new() -> Self {
        Self { object: NULL_ADDRESS, class_id: 0, index: 0, flags: 0, data: NodeBaseUnion::new() }
    }

    #[inline]
    pub unsafe fn free(&self, free_list: Ptr<GlobalHandlesNode>) {
        self.clear_fields();
        self.as_child().mark_as_free();
        self.m().data.next_free = free_list;
    }

    /// Publishes all internal state to be consumed by other threads.
    #[inline]
    pub unsafe fn publish(&self, object: TaggedObject) -> Handle<Object> {
        // DCHECK(!as_child()->is_in_use());
        *self.data.parameter().m() = Ptr::null();
        self.as_child().mark_as_used();
        self.object.p().cast::<atomic<usize, __atomic_base<usize>>>().store(object.ptr(), MEMORY_ORDER_RELEASE);
        // DCHECK(as_child()->is_in_use());
        self.handle()
    }

    #[inline]
    pub unsafe fn release(&self, free_list: Ptr<GlobalHandlesNode>) {
        // DCHECK(as_child()->is_in_use());
        self.free(free_list);
        // DCHECK(!as_child()->is_in_use());
    }

    #[inline]
    pub unsafe fn object(&self) -> TaggedObject { TaggedObject::with_usize(self.object) }

    #[inline]
    pub unsafe fn location(&self) -> FullObjectSlot { FullObjectSlot::with_ptr_ptr(self.object.p()) }

    #[inline]
    pub unsafe fn handle(&self) -> Handle<Object> { Handle::with_location(self.object.p()) }

    #[inline]
    pub unsafe fn index(&self) -> u8 { self.index }

    #[inline]
    pub unsafe fn set_index(&self, value: u8) { self.m().index = value; }

    #[inline]
    pub unsafe fn wrapper_class_id(&self) -> u16 { self.class_id }

    #[inline]
    pub unsafe fn set_parameter(&self, parameter: Ptr<rt::c_void>) {
        // DCHECK(as_child()->is_in_use());
        *self.data.parameter().m() = parameter;
    }

    #[inline]
    // DCHECK(as_child()->is_in_use());
    pub unsafe fn parameter(&self) -> Ptr<rt::c_void> { *self.data.parameter() }

    #[inline]
    pub unsafe fn as_child(&self) -> Ptr<GlobalHandlesNode> { self.p().cast() }

    #[inline]
    pub unsafe fn clear_fields(&self) {
        // Zap the values for eager trapping.
        self.m().object = GLOBAL_HANDLE_ZAP_VALUE;
        self.m().class_id = HeapProfiler::PERSISTENT_HANDLE_NO_CLASS_ID;
        self.as_child().clear_impl_fields();
    }
}

impl NodeBaseUnion {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_free: Ptr::null() } }
}

pub unsafe fn extract_internal_fields(jsobject: Tagged<JSObject>, embedder_fields: Ptr<Ptr<rt::c_void>>, len: i32) {
    let field_count = jsobject.get_embedder_field_count();
    for i in 0..len {
        if field_count == i {
            break;
        }
        let mut pointer = Ptr::<rt::c_void>::null();
        if EmbedderDataSlot::with_object(jsobject, i)
            .deprecated_to_aligned_pointer(IsolateForPointerCompression::new(Isolate::Current()), pointer.p())
        {
            *embedder_fields.offset(i as isize).m() = pointer;
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesNode {
    pub base: NodeBase,
    /// Handle specific callback - might be a weak reference in disguise.
    pub weak_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
}

rt::derives!(GlobalHandlesNode, base: NodeBase);

/// State transition diagram:
/// FREE -> NORMAL <-> WEAK -> {NEAR_DEATH, FREE} -> FREE
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GlobalHandlesNodeState {
    FREE = 0,
    /// Strong global handle.
    NORMAL,
    /// Flagged as weak and still considered as live.
    WEAK,
    /// Temporary state used in GC to sanity check that handles are reset in
    /// their first pass callback.
    NEAR_DEATH,
}

impl GlobalHandlesNodeState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NEAR_DEATH as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl GlobalHandlesNode {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { base: NodeBase::new(), weak_callback: None };
        const { assert!(BitField::<GlobalHandlesNodeState, 0, 2, u8>::MASK_NODE_STATE as i32 == Internals::NODE_STATE_MASK) };
        const { assert!(GlobalHandlesNodeState::WEAK as i32 == Internals::NODE_STATE_IS_WEAK_VALUE) };
        this.set_in_young_list(false);
        this
    }

    #[inline]
    pub unsafe fn label(&self) -> Ptr<i8> {
        if matches!(self.state(), GlobalHandlesNodeState::NORMAL) {
            (*self.data.parameter()).cast()
        } else {
            Ptr::null()
        }
    }

    // State and flag accessors.

    #[inline]
    pub unsafe fn state(&self) -> GlobalHandlesNodeState {
        BitField::<GlobalHandlesNodeState, 0, 2, u8>::decode(self.flags)
    }

    #[inline]
    pub unsafe fn set_state(&self, state: GlobalHandlesNodeState) {
        self.m().flags = BitField::<GlobalHandlesNodeState, 0, 2, u8>::update::<
            { BitField::<GlobalHandlesNodeState, 0, 2, u8>::MASK_NODE_STATE },
            0,
            0,
        >(self.flags, state);
    }

    #[inline]
    pub unsafe fn is_in_young_list(&self) -> bool {
        BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_in_young_list(&self, v: bool) {
        self.m().flags =
            BitField::<bool, 2, 1, u8>::update::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
                self.flags, v,
            );
    }

    #[inline]
    pub unsafe fn weakness_type(&self) -> WeaknessType { BitField::<WeaknessType, 3, 2, u8>::decode(self.flags) }

    #[inline]
    pub unsafe fn set_weakness_type(&self, weakness_type: WeaknessType) {
        self.m().flags = BitField::<WeaknessType, 3, 2, u8>::update::<
            { BitField::<WeaknessType, 3, 2, u8>::MASK_WEAKNESS_TYPE },
            0,
            0,
        >(self.flags, weakness_type);
    }

    #[inline]
    pub unsafe fn is_weak(&self) -> bool { matches!(self.state(), GlobalHandlesNodeState::WEAK) }

    #[inline]
    pub unsafe fn is_in_use(&self) -> bool { !matches!(self.state(), GlobalHandlesNodeState::FREE) }

    #[inline]
    pub unsafe fn is_phantom_reset_handle(&self) -> bool { matches!(self.weakness_type(), WeaknessType::NoCallback) }

    #[inline]
    pub unsafe fn is_weak_or_strong_retainer(&self) -> bool {
        matches!(self.state(), GlobalHandlesNodeState::NORMAL) || matches!(self.state(), GlobalHandlesNodeState::WEAK)
    }

    #[inline]
    pub unsafe fn is_strong_retainer(&self) -> bool { matches!(self.state(), GlobalHandlesNodeState::NORMAL) }

    #[inline]
    pub unsafe fn is_weak_retainer(&self) -> bool { matches!(self.state(), GlobalHandlesNodeState::WEAK) }

    /// Accessors for next free node in the free list.
    #[inline]
    // DCHECK_EQ(FREE, state());
    pub unsafe fn next_free(&self) -> Ptr<Self> { self.data.next_free }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn make_weak_void(
        &self,
        parameter: Ptr<rt::c_void>,
        phantom_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        rt::dcheck!(phantom_callback.is_some());
        rt::dcheck!(self.is_in_use());
        let _cmp = self.object != GLOBAL_HANDLE_ZAP_VALUE;
        rt::check!(_cmp, v8_fatal, c"object_ != kGlobalHandleZapValue");
        self.set_state(GlobalHandlesNodeState::WEAK);
        match type_ {
            WeakCallbackType::Parameter => {
                self.set_weakness_type(WeaknessType::Callback);
            }
            WeakCallbackType::InternalFields => {
                self.set_weakness_type(WeaknessType::CallbackWithTwoEmbedderFields);
            }
        }
        self.set_parameter(parameter);
        self.m().weak_callback = phantom_callback;
    }

    #[inline]
    pub unsafe fn make_weak(&self, location_addr: Ptr<Ptr<usize>>) {
        rt::dcheck!(self.is_in_use());
        let _cmp = self.object != GLOBAL_HANDLE_ZAP_VALUE;
        rt::check!(_cmp, v8_fatal, c"object_ != kGlobalHandleZapValue");
        self.set_state(GlobalHandlesNodeState::WEAK);
        self.set_weakness_type(WeaknessType::NoCallback);
        self.set_parameter(location_addr.cast());
        self.m().weak_callback = None;
    }

    #[inline]
    pub unsafe fn clear_weakness(&self) -> Ptr<rt::c_void> {
        rt::dcheck!(self.is_in_use());
        let p = self.parameter();
        self.set_state(GlobalHandlesNodeState::NORMAL);
        self.set_parameter(Ptr::null());
        p
    }

    #[inline]
    pub unsafe fn annotate_strong_retainer(&self, label: Ptr<i8>) {
        rt::dcheck!(matches!(self.state(), GlobalHandlesNodeState::NORMAL));
        *self.data.parameter().m() = label.cast();
    }

    #[inline]
    pub unsafe fn collect_phantom_callback_data(&self, pending_phantom_callbacks: Ptr<VectorGlobalHandlesNode>) {
        rt::dcheck!(
            matches!(self.weakness_type(), WeaknessType::Callback)
                || matches!(self.weakness_type(), WeaknessType::CallbackWithTwoEmbedderFields)
        );
        rt::dcheck!(self.weak_callback.is_some());
        let mut embedder_fields: [Ptr<rt::c_void>; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize] =
            [Ptr::null(), Ptr::null()];
        if matches!(self.weakness_type(), WeaknessType::CallbackWithTwoEmbedderFields) && is_js_object(self.object()) {
            extract_internal_fields(
                cast::<JSObject, Object, _, _>(self.object()),
                embedder_fields.p().cast(),
                EMBEDDER_FIELDS_IN_WEAK_CALLBACK,
            );
        }
        // Zap with something dangerous.
        self.location().store(TaggedObject::with_usize(0xCA11));
        pending_phantom_callbacks.push_back(Ptr::to(&mut make_pair::<
            Ptr<Self>,
            PendingPhantomCallback,
            _,
            Ptr<PendingPhantomCallback>,
            Ptr<Self>,
            PendingPhantomCallback,
        >(
            self.p(),
            Ptr::to(&mut PendingPhantomCallback::new(self.weak_callback, self.parameter(), embedder_fields.p().cast())),
        )));
        rt::dcheck!(self.is_in_use());
        self.set_state(GlobalHandlesNodeState::NEAR_DEATH);
    }

    #[inline]
    pub unsafe fn reset_phantom_handle(&self) {
        rt::dcheck!(matches!(self.weakness_type(), WeaknessType::NoCallback));
        rt::dcheck!(self.weak_callback.is_none());
        let handle = self.parameter().cast::<Ptr<usize>>();
        *handle.m() = Ptr::null();
        NodeSpace::release(self.p());
    }

    #[inline]
    pub unsafe fn mark_as_free(&self) { self.set_state(GlobalHandlesNodeState::FREE); }

    #[inline]
    pub unsafe fn mark_as_used(&self) { self.set_state(GlobalHandlesNodeState::NORMAL); }

    #[inline]
    pub unsafe fn global_handles(&self) -> Ptr<GlobalHandles> { NodeBlock::from(self.p()).global_handles() }

    /// Fields that are not used for managing node memory.
    #[inline]
    pub unsafe fn clear_impl_fields(&self) { self.m().weak_callback = None; }
}

impl GlobalHandles {
    pub unsafe fn total_size(&self) -> usize { self.regular_nodes.total_size() }

    pub unsafe fn used_size(&self) -> usize {
        self.regular_nodes.handles_count().wrapping_mul(size_of::<GlobalHandlesNode>())
    }

    /// Number of global handles.
    pub unsafe fn handles_count(&self) -> usize { self.regular_nodes.handles_count() }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().regular_nodes =
            make_unique::<_, unique_ptr<NodeSpace, default_delete<NodeSpace>>>(NodeSpace::new(self.p()));
        self.m().young_nodes = vector::<Ptr<GlobalHandlesNode>, allocator<Ptr<GlobalHandlesNode>>>::new();
        self.m().pending_phantom_callbacks = VectorGlobalHandlesNode::new();
        self.m().second_pass_callbacks = vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::new();
        self.m().second_pass_callbacks_task_posted = false;
        self.m().last_gc_custom_callbacks = 0;
    }

    pub unsafe fn destroy(&self) {
        self.second_pass_callbacks.destroy();
        self.pending_phantom_callbacks.destroy();
        self.young_nodes.destroy();
        self.regular_nodes.destroy::<(), (), (), ()>();
    }
}

pub unsafe fn needs_tracking_in_young_nodes(value: TaggedObject, node: Ptr<GlobalHandlesNode>) -> bool {
    HeapLayout::in_young_generation(value) && !node.is_in_young_list()
}

impl GlobalHandles {
    /// Creates a new global handle that is alive until Destroy is called.
    pub unsafe fn create_object(&self, value: TaggedObject) -> Handle<Object> {
        let node = self.regular_nodes.allocate();
        if needs_tracking_in_young_nodes(value, node) {
            self.young_nodes.push_back_copy(node);
            node.set_in_young_list(true);
        }
        node.publish(value)
    }

    pub unsafe fn create_usize(&self, value: usize) -> Handle<Object> {
        self.create_object(TaggedObject::with_usize(value))
    }

    pub unsafe fn copy_global(location: Ptr<usize>) -> Handle<Object> {
        rt::dcheck!(!location.is_null());
        let global_handles = NodeBase::from_location(location).global_handles();
        global_handles.create_usize(*location)
    }

    //
    // API for regular handles.

    pub unsafe fn move_global(from: Ptr<Ptr<usize>>, to: Ptr<Ptr<usize>>) {
        rt::dcheck!(!(*from).is_null());
        rt::dcheck!(!(*to).is_null());
        rt::dcheck!(*from == *to);
        let node = NodeBase::from_location(*from);
        if node.is_weak() && node.is_phantom_reset_handle() {
            node.set_parameter(to.cast());
        }
        // Strong handles do not require fixups.
    }

    pub unsafe fn destroy_with_location(location: Ptr<usize>) {
        if !location.is_null() {
            NodeSpace::release(NodeBase::from_location(location));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Make the global handle weak and set the callback parameter for the
    /// handle.  When the garbage collector recognizes that only weak global
    /// handles point to an object the callback function is invoked (for each
    /// handle) with the handle and corresponding parameter as arguments.  By
    /// default the handle still contains a pointer to the object that is being
    /// collected.  For this reason the object is not collected until the next
    /// GC.  For a phantom weak handle the handle is cleared (set to a Smi)
    /// before the callback is invoked, but the handle can still be identified
    /// in the callback by using the location() of the handle.
    pub unsafe fn make_weak_usize(
        location: Ptr<usize>,
        parameter: Ptr<rt::c_void>,
        phantom_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        NodeBase::from_location(location).make_weak_void(parameter, phantom_callback, type_);
    }

    pub unsafe fn make_weak(location_addr: Ptr<Ptr<usize>>) {
        NodeBase::from_location(*location_addr).make_weak(location_addr);
    }

    /// Clear the weakness of a global handle.
    pub unsafe fn clear_weakness(location: Ptr<usize>) -> Ptr<rt::c_void> {
        NodeBase::from_location(location).clear_weakness()
    }

    pub unsafe fn annotate_strong_retainer(location: Ptr<usize>, label: Ptr<i8>) {
        NodeBase::from_location(location).annotate_strong_retainer(label);
    }

    /// Tells whether global handle is weak.
    pub unsafe fn is_weak(location: Ptr<usize>) -> bool { NodeBase::from_location(location).is_weak() }

    /// Clears a weak `node` for which `should_reset_node()` returns true.
    ///
    /// Returns false if a node is weak and alive which requires further
    /// processing, and true in all other cases (e.g. also strong nodes).
    #[inline(always)]
    pub unsafe fn reset_weak_node_if_dead(
        &self,
        node: Ptr<GlobalHandlesNode>,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) -> bool {
        rt::dcheck!(node.is_weak_retainer());
        if !rt::known(should_reset_handle)(self.isolate().heap_mut().raw(), rt::same_bytes(node.location())) {
            return false;
        }
        match node.weakness_type() {
            WeaknessType::NoCallback => {
                node.reset_phantom_handle();
            }
            WeaknessType::Callback | WeaknessType::CallbackWithTwoEmbedderFields => {
                node.collect_phantom_callback_data(self.pending_phantom_callbacks.p());
            }
        }
        true
    }

    /// Marks handles that are phantom or have callbacks based on the predicate
    /// |should_reset_handle| as pending.
    pub unsafe fn iterate_weak_roots_for_phantom_handles(
        &self,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        let range = self.regular_nodes.deref();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let node = begin.deref();
            if node.is_weak_retainer() {
                self.reset_weak_node_if_dead(node, should_reset_handle);
            }
            begin.inc();
        }
    }

    //  Note: The following *Young* methods are used for the Scavenger to
    //  identify and process handles in the young generation. The set of young
    //  handles is complete but the methods may encounter handles that are
    //  already in old space.

    /// Iterates over strong and dependent handles. See the note above.
    pub unsafe fn iterate_young_strong_and_dependent_roots(&self, v: Ptr<RootVisitor>) {
        for node in rt::values(self.young_nodes.begin_mut().__i, self.young_nodes.end_mut().__i) {
            if node.is_strong_retainer() {
                v.dyn_visit_root_pointer(Root::GlobalHandles, node.label(), node.location());
            }
        }
    }

    /// Processes all young weak objects:
    /// - Weak objects for which `should_reset_handle()` returns true are reset;
    /// - Others are passed to `v` iff `v` is not null.
    pub unsafe fn process_weak_young_objects(
        &self,
        v: Ptr<RootVisitor>,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        for node in rt::values(self.young_nodes.begin_mut().__i, self.young_nodes.end_mut().__i) {
            rt::dcheck!(node.is_in_young_list());
            if node.is_weak_retainer() && !self.reset_weak_node_if_dead(node, should_reset_handle) {
                // Node is weak and alive, so it should be passed onto the visitor if
                // present.
                if !v.is_null() {
                    v.dyn_visit_root_pointer(Root::GlobalHandles, node.label(), node.location());
                }
            }
        }
    }

    pub unsafe fn invoke_second_pass_phantom_callbacks(&self) {
        rt::dcheck!(!AllowJavascriptExecution::is_allowed(self.isolate()));
        rt::dcheck!(!AllowJSObjectModification::is_allowed(self.isolate()));
        // DCHECK(AllowGarbageCollection::is_allowed());
        if self.second_pass_callbacks.empty() {
            return;
        }
        // The callbacks may allocate, which in turn may lead to another GC run. If we
        // are already processing the callbacks, we do not want to start over from
        // within the inner GC. Newly added callbacks will always be run by the
        // outermost GC run only.
        rt::object!(scope = GCCallbacksScope::construct(self.isolate().heap_mut()));
        if scope.check_reenter() {
            self.isolate().heap_mut().call_gc_prologue_callbacks(
                GC_TYPE_PROCESS_WEAK_CALLBACKS,
                NO_GC_CALLBACK_FLAGS,
                ScopeId::HEAP_EXTERNAL_PROLOGUE,
            );
            {
                rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_EXTERNAL_SECOND_PASS_CALLBACKS);
                rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_EXTERNAL_SECOND_PASS_CALLBACKS);
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    self.isolate.heap_mut().tracer(),
                    ScopeId::HEAP_EXTERNAL_SECOND_PASS_CALLBACKS,
                    ThreadKind::Main,
                ));
                while !self.second_pass_callbacks.empty() {
                    let callback = *self.second_pass_callbacks.back_mut();
                    self.second_pass_callbacks.pop_back();
                    callback.invoke(self.isolate(), InvocationType::SecondPass);
                }
            }
            self.isolate().heap_mut().call_gc_epilogue_callbacks(
                GC_TYPE_PROCESS_WEAK_CALLBACKS,
                NO_GC_CALLBACK_FLAGS,
                ScopeId::HEAP_EXTERNAL_EPILOGUE,
            );
        }
    }
}

pub unsafe fn update_list_of_young_nodes_impl(
    isolate: Ptr<Isolate>,
    node_list: Ptr<vector<Ptr<GlobalHandlesNode>, allocator<Ptr<GlobalHandlesNode>>>>,
) {
    let mut last: usize = 0;
    for node in rt::values(node_list.begin_mut().__i, node_list.end_mut().__i) {
        // DCHECK(node->is_in_young_list());
        if node.is_in_use() && !matches!(node.state(), GlobalHandlesNodeState::NEAR_DEATH) {
            if HeapLayout::in_young_generation(node.object()) {
                *node_list
                    .index_mut({
                        let v = last;
                        last = v.wrapping_add(1);
                        v
                    })
                    .m() = node;
                isolate.heap_mut().increment_nodes_copied_in_new_space();
            } else {
                node.set_in_young_list(false);
                isolate.heap_mut().increment_nodes_promoted();
            }
        } else {
            node.set_in_young_list(false);
            isolate.heap_mut().increment_nodes_died_in_new_space(1);
        }
    }
    // DCHECK_LE(last, node_list->size());
    node_list.resize(last);
    node_list.shrink_to_fit();
}

pub unsafe fn clear_list_of_young_nodes_impl(
    isolate: Ptr<Isolate>,
    node_list: Ptr<vector<Ptr<GlobalHandlesNode>, allocator<Ptr<GlobalHandlesNode>>>>,
) {
    for node in rt::values(node_list.begin_mut().__i, node_list.end_mut().__i) {
        // DCHECK(node->is_in_young_list());
        node.set_in_young_list(false);
        // DCHECK_IMPLIES(node->is_in_use() && node->state() != T::NEAR_DEATH,
        //     !HeapLayout::in_young_generation(node->object()));
    }
    isolate.heap_mut().increment_nodes_died_in_new_space(node_list.size() as i32);
    node_list.clear();
    node_list.shrink_to_fit();
}

impl GlobalHandles {
    /// Updates the list of young nodes that is maintained separately.
    pub unsafe fn update_list_of_young_nodes(&self) {
        update_list_of_young_nodes_impl(self.isolate, self.young_nodes.p());
    }

    /// Clears the list of young nodes, assuming that the young generation is
    /// empty.
    pub unsafe fn clear_list_of_young_nodes(&self) {
        clear_list_of_young_nodes_impl(self.isolate, self.young_nodes.p());
    }

    pub unsafe fn invoke_first_pass_weak_callbacks(&self) -> usize {
        self.m().last_gc_custom_callbacks = 0;
        if self.pending_phantom_callbacks.empty() {
            return 0;
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.isolate().heap_mut().tracer(),
            ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES,
            ThreadKind::Main,
        ));
        let mut freed_nodes: usize = 0;
        rt::scoped!(VectorGlobalHandlesNode, pending_phantom_callbacks = VectorGlobalHandlesNode::new());
        pending_phantom_callbacks.swap(self.pending_phantom_callbacks.p());
        // The initial pass callbacks must simply clear the nodes.
        for pair in rt::each(pending_phantom_callbacks.begin_mut().__i, pending_phantom_callbacks.end_mut().__i) {
            let node = pair.first;
            rt::dcheck!(matches!(node.state(), GlobalHandlesNodeState::NEAR_DEATH));
            pair.second.invoke(self.isolate(), InvocationType::FirstPass);
            // Transition to second pass. It is required that the first pass callback
            // resets the handle using |v8::PersistentBase::Reset|. Also see comments
            // on |v8::WeakCallbackInfo|.
            check_with_msg!(
                matches!(node.state(), GlobalHandlesNodeState::FREE),
                c"Handle not reset in first callback. See comments on |v8::WeakCallbackInfo|."
            );
            if pair.second.callback().is_some() {
                self.second_pass_callbacks.push_back_copy_3(pair.second.p());
            }
            freed_nodes = freed_nodes.wrapping_add(1);
        }
        self.m().last_gc_custom_callbacks = freed_nodes;
        0
    }
}

#[cfg(not(feature = "libv8.so"))]
impl PendingPhantomCallback {
    pub unsafe fn invoke(&self, isolate: Ptr<Isolate>, type_: InvocationType) {
        rt::dcheck!(!AllowJavascriptExecution::is_allowed(isolate));
        rt::dcheck!(!AllowJSObjectModification::is_allowed(isolate));
        let mut callback_addr: Ptr<Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>> = Ptr::null();
        if matches!(type_, InvocationType::FirstPass) {
            callback_addr = self.callback.p();
        }
        let data = WeakCallbackInfo::<(), rt::c_void>::new(
            isolate.cast(),
            self.parameter,
            self.embedder_fields.p().cast(),
            callback_addr,
        );
        let callback = self.callback;
        self.m().callback = None;
        rt::known(callback)(data.p().raw());
    }
}

impl GlobalHandles {
    /// Schedule or invoke second pass weak callbacks.
    pub unsafe fn post_garbage_collection_processing(&self, gc_callback_flags: GCCallbackFlags) {
        // Process weak global handle callbacks. This must be done after the
        // GC is completely done, because the callbacks may invoke arbitrary
        // API functions.
        rt::dcheck!(matches!(self.isolate.heap_mut().gc_state(), HeapState::NOT_IN_GC));
        if self.second_pass_callbacks.empty() {
            return;
        }
        let synchronous_second_pass = self.isolate.memory_saver_mode_enabled()
            || V8_FLAGS.predictable.to_value()
            || self.isolate.heap_mut().is_tearing_down()
            || (gc_callback_flags
                & (GC_CALLBACK_FLAG_FORCED
                    | GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE
                    | GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING))
                != 0;
        if synchronous_second_pass {
            self.invoke_second_pass_phantom_callbacks();
            return;
        }
        if !self.second_pass_callbacks_task_posted {
            self.m().second_pass_callbacks_task_posted = true;
            rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.isolate().cast())).0.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_cancelable_task(Ptr::to(
                    &mut rt::scoped(make_cancelable_task(
                        self.isolate(),
                        Ptr::to(
                            &mut rt::scoped::<function_6>(rt::function!(move || {
                                rt::dcheck!(self.second_pass_callbacks_task_posted);
                                self.m().second_pass_callbacks_task_posted = false;
                                rt::object!(
                                    no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate())
                                );
                                rt::object!(
                                    no_js_object_modification =
                                        DisallowJSObjectModification::construct_with_isolate(self.isolate())
                                );
                                self.invoke_second_pass_phantom_callbacks();
                            }))
                            .0,
                        ),
                    ))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_410_VALUE.p() }),
            );
        }
    }

    pub unsafe fn iterate_strong_roots(&self, v: Ptr<RootVisitor>) {
        let range = self.regular_nodes.deref();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let node = begin.deref();
            if node.is_strong_retainer() {
                v.dyn_visit_root_pointer(Root::GlobalHandles, node.label(), node.location());
            }
            begin.inc();
        }
    }

    pub unsafe fn iterate_weak_roots(&self, v: Ptr<RootVisitor>) {
        let range = self.regular_nodes.deref();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let node = begin.deref();
            if node.is_weak() {
                v.dyn_visit_root_pointer(Root::GlobalHandles, node.label(), node.location());
            }
            begin.inc();
        }
    }

    pub unsafe fn iterate_all_roots(&self, v: Ptr<RootVisitor>) {
        let range = self.regular_nodes.deref();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let node = begin.deref();
            if node.is_weak_or_strong_retainer() {
                v.dyn_visit_root_pointer(Root::GlobalHandles, node.label(), node.location());
            }
            begin.inc();
        }
    }

    pub unsafe fn iterate_all_young_roots(&self, v: Ptr<RootVisitor>) {
        for node in rt::values(self.young_nodes.begin_mut().__i, self.young_nodes.end_mut().__i) {
            if node.is_weak_or_strong_retainer() {
                v.dyn_visit_root_pointer(Root::GlobalHandles, node.label(), node.location());
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn apply_persistent_handle_visitor(
        &self,
        visitor: Ptr<PersistentHandleVisitor>,
        node: Ptr<GlobalHandlesNode>,
    ) {
        let mut value = node.handle().location();
        visitor.dyn_visit_persistent_handle(value.p().cast(), node.wrapper_class_id());
    }

    pub unsafe fn iterate_all_roots_for_testing(&self, visitor: Ptr<PersistentHandleVisitor>) {
        let range = self.regular_nodes.deref();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let node = begin.deref();
            if node.is_weak_or_strong_retainer() {
                self.apply_persistent_handle_visitor(visitor, node);
            }
            begin.inc();
        }
    }

    pub unsafe fn record_stats(&self, stats: Ptr<HeapStats>) {
        stats.m().global_handle_count = 0;
        stats.m().weak_global_handle_count = 0;
        stats.m().pending_global_handle_count = 0;
        stats.m().near_death_global_handle_count = 0;
        stats.m().free_global_handle_count = 0;
        let range = self.regular_nodes.deref();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let node = begin.deref();
            stats.m().global_handle_count = stats.global_handle_count.wrapping_add(1);
            if matches!(node.state(), GlobalHandlesNodeState::WEAK) {
                stats.m().weak_global_handle_count = stats.weak_global_handle_count.wrapping_add(1);
            } else if matches!(node.state(), GlobalHandlesNodeState::NEAR_DEATH) {
                stats.m().near_death_global_handle_count = stats.near_death_global_handle_count.wrapping_add(1);
            } else if matches!(node.state(), GlobalHandlesNodeState::FREE) {
                stats.m().free_global_handle_count = stats.free_global_handle_count.wrapping_add(1);
            }
            begin.inc();
        }
    }
}

impl EternalHandles {
    pub unsafe fn destroy(&self) {
        for block in rt::values(self.blocks.begin_mut().__i, self.blocks.end_mut().__i) {
            if !block.is_null() {
                rt::operator_delete_array(block.cast::<rt::c_void>());
            }
        }
        self.young_node_indices.destroy();
        self.blocks.destroy();
    }

    /// Iterates over all handles.
    pub unsafe fn iterate_all_roots(&self, visitor: Ptr<RootVisitor>) {
        let mut limit = self.size;
        for block in rt::values(self.blocks.begin_mut().__i, self.blocks.end_mut().__i) {
            rt::dcheck!(limit > 0);
            visitor.visit_root_pointers(
                Root::EternalHandles,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(block),
                FullObjectSlot::with_ptr_ptr(block.offset(limit.min(Self::SIZE) as isize)),
            );
            limit = limit.wrapping_sub(Self::SIZE);
        }
    }

    /// Iterates over all handles which might be in the young generation.
    pub unsafe fn iterate_young_roots(&self, visitor: Ptr<RootVisitor>) {
        for index in rt::values(self.young_node_indices.begin_mut().__i, self.young_node_indices.end_mut().__i) {
            visitor.dyn_visit_root_pointer(
                Root::EternalHandles,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(self.get_location(index)),
            );
        }
    }

    /// Rebuilds new space list.
    pub unsafe fn post_garbage_collection_processing(&self) {
        let mut last: usize = 0;
        for index in rt::values(self.young_node_indices.begin_mut().__i, self.young_node_indices.end_mut().__i) {
            if HeapLayout::in_young_generation(TaggedObject::with_usize(*self.get_location(index))) {
                *self
                    .young_node_indices
                    .index_mut({
                        let v = last;
                        last = v.wrapping_add(1);
                        v
                    })
                    .m() = index;
            }
        }
        // DCHECK_LE(last, young_node_indices.size());
        self.young_node_indices.resize(last);
    }

    pub unsafe fn create(&self, isolate: Ptr<Isolate>, object: TaggedObject, index: Ptr<i32>) {
        // DCHECK_EQ(kInvalidIndex, *index);
        if object.eq(TaggedObject::new().base) {
            return;
        }
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base);
        // DCHECK_NE(the_hole, object);
        let block = self.size >> Self::SHIFT;
        let offset = self.size & Self::MASK;
        // Need to resize.
        if offset == 0 {
            let next_block = rt::operator_new_array(Self::SIZE as usize * size_of::<usize>()).cast::<usize>();
            memset_pointer(FullObjectSlot::with_ptr_ptr(next_block), the_hole, Self::SIZE as usize);
            self.blocks.push_back_copy(next_block);
        }
        // DCHECK_EQ(the_hole.ptr(), blocks[block][offset]);
        *(*self.blocks.index_mut(block as usize)).offset(offset as isize).m() = object.ptr();
        if HeapLayout::in_young_generation(object) {
            self.young_node_indices.push_back_copy(self.size);
        }
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        *index.m() = v;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/handles/global_handles.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
