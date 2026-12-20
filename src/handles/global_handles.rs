// Copyright 2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h, src/handles/global-handles.cc, src/handles/global-handles.h

use crate::include::v8_isolate;
use crate::include::v8_callbacks::{
    GCCallbackFlags, GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE, GC_CALLBACK_FLAG_FORCED,
    GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING, GC_TYPE_PROCESS_WEAK_CALLBACKS, NO_GC_CALLBACK_FLAGS,
};
use crate::include::v8_internal::{Internals, NULL_ADDRESS};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_persistent_handle::{Persistent, PersistentHandleVisitor};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_profiler::HeapProfiler;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{EMBEDDER_FIELDS_IN_WEAK_CALLBACK, WeakCallbackType};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::functional::function_6;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_19_VALUE, source_location};
use crate::lib::type_traits::Call_2;
use crate::lib::utility::make_pair_4;
use crate::lib::vector::{VectorGlobalHandlesNode, vector, vector_2};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::growing_circular_queue::GrowingCircularQueue;
use crate::src::base::logging::{check, check_with_msg, cmp_ne_impl_usize, v8_fatal};
use crate::src::common::assert_scope::{DisallowJSObjectModification, DisallowJavascriptExecution};
use crate::src::common::globals::{GLOBAL_HANDLE_ZAP_VALUE, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{GCCallbacksScope, Heap, HeapStats, StrongRootAllocatorUsize};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, StatsCounter};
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
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tasks::task_utils::make_cancelable_task;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_weak_callback_info::WeakCallbackInfo;

/// Global handles hold handles that are independent of stack-state and can have
/// callbacks and finalizers attached to them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles {
    pub isolate: *mut Isolate,
    pub regular_nodes: unique_ptr<NodeSpace, default_delete<NodeSpace>>,
    /// Contains all nodes holding young objects. Note: when the list
    /// is accessed, some of the objects may have been promoted already.
    pub young_nodes: vector<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>,
    pub pending_phantom_callbacks: VectorGlobalHandlesNode,
    pub second_pass_callbacks: vector<PendingPhantomCallback, allocator<PendingPhantomCallback>>,
    pub second_pass_callbacks_task_posted: bool,
    pub last_gc_custom_callbacks: usize,
}

impl GlobalHandles {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn has_young(this: *const Self) -> bool {
        !vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::empty(&raw const (*this).young_nodes)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingPhantomCallback {
    pub callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
    pub parameter: *mut rt::c_void,
    pub embedder_fields: [*mut rt::c_void; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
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
        parameter: *mut rt::c_void,
        embedder_fields: *mut *mut rt::c_void,
    ) -> Self {
        let mut this = Self { callback, parameter, embedder_fields: rt::room!([*mut rt::c_void; 2]) };
        for i in 0..EMBEDDER_FIELDS_IN_WEAK_CALLBACK {
            *(&raw mut this.embedder_fields as *mut *mut rt::c_void).offset(i as isize) =
                *embedder_fields.offset(i as isize);
        }
        this
    }

    #[inline]
    pub unsafe fn callback(this: *const Self) -> Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)> {
        (*this).callback
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EternalHandles {
    pub size: i32,
    pub blocks: vector<*mut usize, allocator<*mut usize>>,
    pub young_node_indices: vector<i32, allocator<i32>>,
}

impl EternalHandles {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size: 0,
            blocks: vector::<*mut usize, allocator<*mut usize>>::new(),
            young_node_indices: vector::<i32, allocator<i32>>::new(),
        }
    }

    /// Grab the handle for an existing EternalHandle.
    #[inline]
    pub unsafe fn get(this: *mut Self, index: i32) -> Handle<Object> {
        Handle::<Object>::with_location(Self::get_location(this, index))
    }

    #[inline]
    pub unsafe fn handles_count(this: *const Self) -> usize { (*this).size as usize }

    pub const SHIFT: i32 = 8;

    pub const SIZE: i32 = 1 << Self::SHIFT;

    pub const MASK: i32 = 0xff;

    /// Gets the slot for an index. This returns an Address* rather than an
    /// ObjectSlot in order to avoid #including slots.h in this header file.
    #[inline]
    pub unsafe fn get_location(this: *mut Self, index: i32) -> *mut usize {
        (*vector::<*mut usize, allocator<*mut usize>>::index_mut(
            &raw mut (*this).blocks,
            (index >> Self::SHIFT) as usize,
        ))
        .offset((index & Self::MASK) as isize)
    }
}

/// A vector of global Handles which automatically manages the backing of those
/// Handles as a vector of strong-rooted addresses. Handles returned by the
/// vector are valid as long as they are present in the vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleVector<T> {
    pub locations: vector_2<usize, StrongRootAllocatorUsize>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GlobalHandleVector<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector_2::<usize, StrongRootAllocatorUsize>::destroy(&raw mut (*this).locations);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, val: Tagged<T>) {
        vector_2::<usize, StrongRootAllocatorUsize>::push_back_usize(
            &raw mut (*this).locations,
            &mut val.base.base.ptr(),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> GlobalHandleVectorIterator<T> {
        GlobalHandleVectorIterator::<T>::new(vector_2::<usize, StrongRootAllocatorUsize>::begin(
            &raw mut (*this).locations,
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> GlobalHandleVectorIterator<T> {
        GlobalHandleVectorIterator::<T>::new(vector_2::<usize, StrongRootAllocatorUsize>::end(
            &raw mut (*this).locations,
        ))
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            locations: vector_2::<usize, StrongRootAllocatorUsize>::new(StrongRootAllocatorUsize::new(heap)),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleVectorIterator<T> {
    pub it: __wrap_iter<*mut usize>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GlobalHandleVectorIterator<T> {
    #[inline]
    pub unsafe fn new(it: __wrap_iter<*mut usize>) -> Self { Self { it, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut usize>::inc(&raw mut (*this).it);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> Handle<T> { Handle::<T>::with_location((*this).it.deref()) }

    #[inline]
    pub unsafe fn ne(this: *const Self, that: Self) -> bool { !eq_wrap_iter::<usize>((*this).it, that.it) }
}

impl GlobalHandleVector<HeapObject> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        vector_2::<usize, StrongRootAllocatorUsize>::empty(&raw const (*this).locations)
    }

    #[inline]
    pub unsafe fn push_heap_object(this: *mut Self, val: TaggedHeapObject) {
        vector_2::<usize, StrongRootAllocatorUsize>::push_back_usize(&raw mut (*this).locations, &mut val.base.ptr());
    }

    /// Handles into the GlobalHandleVector become invalid when they are removed,
    /// so "pop" returns a raw object rather than a handle.
    #[inline]
    pub unsafe fn pop(this: *mut Self) -> TaggedHeapObject {
        let obj = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(*vector_2::<
            usize,
            StrongRootAllocatorUsize,
        >::back(
            &raw mut (*this).locations,
        )));
        vector_2::<usize, StrongRootAllocatorUsize>::pop_back(&raw mut (*this).locations);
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
    pub unsafe fn destroy(this: *mut Self) {
        GrowingCircularQueue::<usize, StrongRootAllocatorUsize>::destroy(&raw mut (*this).locations);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        GrowingCircularQueue::<usize, StrongRootAllocatorUsize>::empty(&raw const (*this).locations)
    }

    #[inline]
    pub unsafe fn enqueue(this: *mut Self, val: TaggedHeapObject) {
        GrowingCircularQueue::<usize, StrongRootAllocatorUsize>::enqueue(&raw mut (*this).locations, val.base.ptr());
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self) -> TaggedHeapObject {
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(GrowingCircularQueue::<
            usize,
            StrongRootAllocatorUsize,
        >::dequeue(
            &raw mut (*this).locations
        )))
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            locations: GrowingCircularQueue::<usize, StrongRootAllocatorUsize>::new(StrongRootAllocatorUsize::new(
                heap,
            )),
        }
    }
}

impl GlobalHandles {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn create<T: Copy>(this: *mut Self, value: Tagged<T>) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        cast::<Handle<Object>, Handle<T>, T, Object>(Self::create_object(
            this,
            TaggedObject::from_tagged_impl(value.base.base),
        ))
    }

    #[inline]
    pub unsafe fn create_2<T: Copy>(this: *mut Self, value: Tagged<T>) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        trusted_cast::<Handle<Object>, Handle<T>, T, Object>(Self::create_object(
            this,
            TaggedObject::from_tagged_impl(value.base.base),
        ))
    }

    #[inline]
    pub unsafe fn create_union<T: Copy>(this: *mut Self, value: TaggedUnion<T>) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        cast::<Handle<Object>, Handle<T>, T, Object>(Self::create_object(
            this,
            TaggedObject::from_tagged_impl(value.base.base),
        ))
    }

    #[inline]
    pub unsafe fn create_fixed_array(
        this: *mut Self,
        value: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
    ) -> Handle<ReadOnly<FixedArray>> {
        // The compiler should only pick this method if T is not Object.
        cast::<Handle<Object>, Handle<ReadOnly<FixedArray>>, ReadOnly<FixedArray>, Object>(Self::create_object(
            this,
            TaggedObject::from_tagged_impl(value.base.base.base),
        ))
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
    pub next: *mut NodeBlock,
    pub global_handles: *mut GlobalHandles,
    pub space: *mut NodeSpace,
    pub next_used: *mut NodeBlock,
    pub prev_used: *mut NodeBlock,
    pub used_nodes: u32,
}

impl NodeBlock {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        global_handles: *mut GlobalHandles,
        space: *mut NodeSpace,
        next: *mut Self,
    ) {
        rt::construct_array(
            &raw mut (*this).nodes as *mut GlobalHandlesNode,
            rt::len(&raw const (*this).nodes),
            |e_1| *e_1 = GlobalHandlesNode::new(),
        );
        (*this).next = next;
        (*this).global_handles = global_handles;
        (*this).space = space;
        (*this).next_used = std::ptr::null_mut::<Self>();
        (*this).prev_used = std::ptr::null_mut::<Self>();
        (*this).used_nodes = 0;
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut GlobalHandlesNode {
        (&raw mut (*this).nodes as *mut GlobalHandlesNode).add(index)
    }

    #[inline]
    pub unsafe fn space(this: *const Self) -> *mut NodeSpace { (*this).space }

    #[inline]
    pub unsafe fn global_handles(this: *const Self) -> *mut GlobalHandles { (*this).global_handles }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next }

    #[inline]
    pub unsafe fn next_used(this: *const Self) -> *mut Self { (*this).next_used }

    #[inline(always)]
    pub unsafe fn from(node: *mut GlobalHandlesNode) -> *mut Self {
        let first_node = node.offset((NodeBase::index(node as *const NodeBase) as isize).wrapping_neg());
        let block = first_node as *mut Self;
        block
    }

    #[inline(always)]
    pub unsafe fn increase_usage(this: *mut Self) -> bool {
        let v = (*this).used_nodes;
        (*this).used_nodes = v.wrapping_add(1);
        v == 0
    }

    #[inline(always)]
    pub unsafe fn list_add(this: *mut Self, top: *mut *mut Self) {
        let old_top = *top;
        *top = this;
        (*this).next_used = old_top;
        (*this).prev_used = std::ptr::null_mut::<Self>();
        if !old_top.is_null() {
            (*old_top).prev_used = this;
        }
    }

    #[inline(always)]
    pub unsafe fn decrease_usage(this: *mut Self) -> bool {
        (*this).used_nodes = (*this).used_nodes.wrapping_sub(1);
        (*this).used_nodes == 0
    }

    #[inline(always)]
    pub unsafe fn list_remove(this: *mut Self, top: *mut *mut Self) {
        if !(*this).next_used.is_null() {
            (*(*this).next_used).prev_used = (*this).prev_used;
        }
        if !(*this).prev_used.is_null() {
            (*(*this).prev_used).next_used = (*this).next_used;
        }
        if this == *top {
            *top = (*this).next_used;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeIterator {
    pub block: *mut NodeBlock,
    pub index: usize,
}

impl NodeIterator {
    #[inline]
    pub unsafe fn new(block: *mut NodeBlock) -> Self { Self { block, index: 0 } }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.block != other.block }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(1);
        if (*this).index < BLOCK_SIZE {
            return this;
        }
        (*this).index = 0;
        (*this).block = NodeBlock::next_used((*this).block);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut GlobalHandlesNode { NodeBlock::at((*this).block, (*this).index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeSpace {
    pub global_handles: *mut GlobalHandles,
    pub first_block: *mut NodeBlock,
    pub first_used_block: *mut NodeBlock,
    pub first_free: *mut GlobalHandlesNode,
    pub blocks: usize,
    pub handles_count: usize,
}

impl NodeSpace {
    #[inline]
    pub unsafe fn new(global_handles: *mut GlobalHandles) -> Self {
        Self {
            global_handles,
            first_block: std::ptr::null_mut::<NodeBlock>(),
            first_used_block: std::ptr::null_mut::<NodeBlock>(),
            first_free: std::ptr::null_mut::<GlobalHandlesNode>(),
            blocks: 0,
            handles_count: 0,
        }
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> NodeIterator { NodeIterator::new((*this).first_used_block) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> NodeIterator { NodeIterator::new(std::ptr::null_mut::<NodeBlock>()) }

    #[inline]
    pub unsafe fn total_size(this: *const Self) -> usize {
        (*this).blocks.wrapping_mul(size_of::<GlobalHandlesNode>()).wrapping_mul(BLOCK_SIZE)
    }

    #[inline]
    pub unsafe fn handles_count(this: *const Self) -> usize { (*this).handles_count }

    pub unsafe fn destroy(this: *mut Self) {
        let mut block = (*this).first_block;
        while !block.is_null() {
            let tmp = NodeBlock::next(block);
            if !block.is_null() {
                rt::operator_delete(block as *mut rt::c_void);
            }
            block = tmp;
        }
    }

    #[inline(always)]
    pub unsafe fn allocate(this: *mut Self) -> *mut GlobalHandlesNode {
        if (*this).first_free.is_null() {
            let p = rt::operator_new(size_of::<NodeBlock>()) as *mut NodeBlock;
            NodeBlock::construct(p, (*this).global_handles, this, (*this).first_block);
            (*this).first_block = p;
            (*this).blocks = (*this).blocks.wrapping_add(1);
            Self::put_nodes_on_free_list(this, (*this).first_block);
        }
        let node = (*this).first_free;
        (*this).first_free = GlobalHandlesNode::next_free((*this).first_free);
        let block = NodeBlock::from(node);
        if NodeBlock::increase_usage(block) {
            NodeBlock::list_add(block, &raw mut (*this).first_used_block);
        }
        StatsCounter::increment(
            Counters::global_handles(Isolate::counters(GlobalHandles::isolate((*this).global_handles))),
            1,
        );
        (*this).handles_count = (*this).handles_count.wrapping_add(1);
        node
    }

    pub unsafe fn put_nodes_on_free_list(this: *mut Self, block: *mut NodeBlock) {
        let mut i = (BLOCK_SIZE - 1) as i32;
        while i >= 0 {
            let node = NodeBlock::at(block, i as usize);
            let index = i as u8;
            NodeBase::set_index(node as *mut NodeBase, index);
            NodeBase::free(node as *mut NodeBase, (*this).first_free);
            (*this).first_free = node;
            i -= 1;
        }
    }

    pub unsafe fn release(node: *mut GlobalHandlesNode) {
        let block = NodeBlock::from(node);
        Self::free(NodeBlock::space(block), node);
    }

    #[inline(always)]
    pub unsafe fn free(this: *mut Self, node: *mut GlobalHandlesNode) {
        check!(GlobalHandlesNode::is_in_use(node), c"node->IsInUse()");
        NodeBase::release(node as *mut NodeBase, (*this).first_free);
        (*this).first_free = node;
        let block = NodeBlock::from(node);
        if NodeBlock::decrease_usage(block) {
            NodeBlock::list_remove(block, &raw mut (*this).first_used_block);
        }
        StatsCounter::decrement(
            Counters::global_handles(Isolate::counters(GlobalHandles::isolate((*this).global_handles))),
            1,
        );
        (*this).handles_count = (*this).handles_count.wrapping_sub(1);
    }
}

rt::forward!(NodeSpace as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub next_free: *mut GlobalHandlesNode,
}

impl NodeBaseUnion {
    #[inline(always)]
    pub unsafe fn parameter(&self) -> *mut *mut rt::c_void { &raw const self.next_free as *mut *mut rt::c_void }
}

impl NodeBase {
    #[inline]
    pub unsafe fn from_location(location: *mut usize) -> *mut GlobalHandlesNode { location as *mut GlobalHandlesNode }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { object: NULL_ADDRESS, class_id: 0, index: 0, flags: 0, data: NodeBaseUnion::new() }
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, free_list: *mut GlobalHandlesNode) {
        Self::clear_fields(this);
        GlobalHandlesNode::mark_as_free(Self::as_child(this));
        (*this).data.next_free = free_list;
    }

    /// Publishes all internal state to be consumed by other threads.
    #[inline]
    pub unsafe fn publish(this: *mut Self, object: TaggedObject) -> Handle<Object> {
        *(*this).data.parameter() = std::ptr::null_mut::<rt::c_void>();
        GlobalHandlesNode::mark_as_used(Self::as_child(this));
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*(&raw mut (*this).object as *mut atomic<usize, AtomicBaseTrue<usize>>)).base.base,
            object.base.ptr(),
            MEMORY_ORDER_RELEASE,
        );
        Self::handle(this)
    }

    #[inline]
    pub unsafe fn release(this: *mut Self, free_list: *mut GlobalHandlesNode) { Self::free(this, free_list); }

    #[inline]
    pub unsafe fn object(this: *const Self) -> TaggedObject { TaggedObject::with_o((*this).object) }

    #[inline]
    pub unsafe fn location(this: *mut Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(&raw const (*this).object)
    }

    #[inline]
    pub unsafe fn handle(this: *mut Self) -> Handle<Object> { Handle::<Object>::with_location(&raw mut (*this).object) }

    #[inline]
    pub unsafe fn index(this: *const Self) -> u8 { (*this).index }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: u8) { (*this).index = value; }

    #[inline]
    pub unsafe fn wrapper_class_id(this: *const Self) -> u16 { (*this).class_id }

    #[inline]
    pub unsafe fn set_parameter(this: *mut Self, parameter: *mut rt::c_void) { *(*this).data.parameter() = parameter; }

    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *mut rt::c_void { *(*this).data.parameter() }

    #[inline]
    pub unsafe fn as_child(this: *mut Self) -> *mut GlobalHandlesNode { this as *mut GlobalHandlesNode }

    #[inline]
    pub unsafe fn clear_fields(this: *mut Self) {
        // Zap the values for eager trapping.
        (*this).object = GLOBAL_HANDLE_ZAP_VALUE;
        (*this).class_id = HeapProfiler::PERSISTENT_HANDLE_NO_CLASS_ID;
        GlobalHandlesNode::clear_impl_fields(Self::as_child(this));
    }
}

impl NodeBaseUnion {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_free: std::ptr::null_mut::<GlobalHandlesNode>() } }
}

pub unsafe fn extract_internal_fields(jsobject: Tagged<JSObject>, embedder_fields: *mut *mut rt::c_void, len: i32) {
    let field_count = JSObject::get_embedder_field_count(jsobject.arrow());
    for i in 0..len {
        if field_count == i {
            break;
        }
        let mut pointer = std::ptr::null_mut::<rt::c_void>();
        if EmbedderDataSlot::with_object(jsobject, i)
            .deprecated_to_aligned_pointer(IsolateForPointerCompression::new(Isolate::Current()), &raw mut pointer)
        {
            *embedder_fields.offset(i as isize) = pointer;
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
        let mut this = Self { base: NodeBase::new(), weak_callback: None };
        const { assert!(BitField::<GlobalHandlesNodeState, 0, 2, u8>::MASK_NODE_STATE as i32 == Internals::NODE_STATE_MASK) };
        const { assert!(GlobalHandlesNodeState::WEAK as i32 == Internals::NODE_STATE_IS_WEAK_VALUE) };
        Self::set_in_young_list(&raw mut this, false);
        this
    }

    #[inline]
    pub unsafe fn label(this: *const Self) -> *const i8 {
        if matches!(Self::state(this), GlobalHandlesNodeState::NORMAL) {
            *(*this).base.data.parameter() as *mut i8
        } else {
            std::ptr::null_mut::<i8>()
        }
    }

    // State and flag accessors.

    #[inline]
    pub unsafe fn state(this: *const Self) -> GlobalHandlesNodeState {
        BitField::<GlobalHandlesNodeState, 0, 2, u8>::decode((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: GlobalHandlesNodeState) {
        (*this).base.flags = BitField::<GlobalHandlesNodeState, 0, 2, u8>::update::<
            { BitField::<GlobalHandlesNodeState, 0, 2, u8>::MASK_NODE_STATE },
            0,
            0,
        >((*this).base.flags, state);
    }

    #[inline]
    pub unsafe fn is_in_young_list(this: *const Self) -> bool {
        BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_in_young_list(this: *mut Self, v: bool) {
        (*this).base.flags = BitField::<bool, 2, 1, u8>::update::<
            { BitField::<bool, 2, 1, u8>::MASK_BOOL },
            { BIT_FIELD_SHIFT_2 },
            0,
        >((*this).base.flags, v);
    }

    #[inline]
    pub unsafe fn weakness_type(this: *const Self) -> WeaknessType {
        BitField::<WeaknessType, 3, 2, u8>::decode((*this).base.flags)
    }

    #[inline]
    pub unsafe fn set_weakness_type(this: *mut Self, weakness_type: WeaknessType) {
        (*this).base.flags = BitField::<WeaknessType, 3, 2, u8>::update::<
            { BitField::<WeaknessType, 3, 2, u8>::MASK_WEAKNESS_TYPE },
            0,
            0,
        >((*this).base.flags, weakness_type);
    }

    #[inline]
    pub unsafe fn is_weak(this: *const Self) -> bool { matches!(Self::state(this), GlobalHandlesNodeState::WEAK) }

    #[inline]
    pub unsafe fn is_in_use(this: *const Self) -> bool { !matches!(Self::state(this), GlobalHandlesNodeState::FREE) }

    #[inline]
    pub unsafe fn is_phantom_reset_handle(this: *const Self) -> bool {
        matches!(Self::weakness_type(this), WeaknessType::NoCallback)
    }

    #[inline]
    pub unsafe fn is_weak_or_strong_retainer(this: *const Self) -> bool {
        matches!(Self::state(this), GlobalHandlesNodeState::NORMAL)
            || matches!(Self::state(this), GlobalHandlesNodeState::WEAK)
    }

    #[inline]
    pub unsafe fn is_strong_retainer(this: *const Self) -> bool {
        matches!(Self::state(this), GlobalHandlesNodeState::NORMAL)
    }

    #[inline]
    pub unsafe fn is_weak_retainer(this: *const Self) -> bool {
        matches!(Self::state(this), GlobalHandlesNodeState::WEAK)
    }

    /// Accessors for next free node in the free list.
    #[inline]
    pub unsafe fn next_free(this: *mut Self) -> *mut Self { (*this).base.data.next_free }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn make_weak_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        phantom_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        let _cmp = cmp_ne_impl_usize((*this).base.object, GLOBAL_HANDLE_ZAP_VALUE);
        rt::check!(_cmp, v8_fatal, c"object_ != kGlobalHandleZapValue");
        Self::set_state(this, GlobalHandlesNodeState::WEAK);
        match type_ {
            WeakCallbackType::Parameter => {
                Self::set_weakness_type(this, WeaknessType::Callback);
            }
            WeakCallbackType::InternalFields => {
                Self::set_weakness_type(this, WeaknessType::CallbackWithTwoEmbedderFields);
            }
        }
        NodeBase::set_parameter(this as *mut NodeBase, parameter);
        (*this).weak_callback = phantom_callback;
    }

    #[inline]
    pub unsafe fn make_weak(this: *mut Self, location_addr: *mut *mut usize) {
        let _cmp = cmp_ne_impl_usize((*this).base.object, GLOBAL_HANDLE_ZAP_VALUE);
        rt::check!(_cmp, v8_fatal, c"object_ != kGlobalHandleZapValue");
        Self::set_state(this, GlobalHandlesNodeState::WEAK);
        Self::set_weakness_type(this, WeaknessType::NoCallback);
        NodeBase::set_parameter(this as *mut NodeBase, location_addr as *mut rt::c_void);
        (*this).weak_callback = None;
    }

    #[inline]
    pub unsafe fn clear_weakness(this: *mut Self) -> *mut rt::c_void {
        let p = NodeBase::parameter(this as *const NodeBase);
        Self::set_state(this, GlobalHandlesNodeState::NORMAL);
        NodeBase::set_parameter(this as *mut NodeBase, std::ptr::null_mut::<rt::c_void>());
        p
    }

    #[inline]
    pub unsafe fn annotate_strong_retainer(this: *mut Self, label: *const i8) {
        *(*this).base.data.parameter() = label as *mut rt::c_void;
    }

    #[inline]
    pub unsafe fn collect_phantom_callback_data(
        this: *mut Self,
        pending_phantom_callbacks: *mut VectorGlobalHandlesNode,
    ) {
        let mut embedder_fields: [*mut rt::c_void; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize] =
            [std::ptr::null_mut::<rt::c_void>(), std::ptr::null_mut::<rt::c_void>()];
        if matches!(Self::weakness_type(this), WeaknessType::CallbackWithTwoEmbedderFields)
            && is_js_object(NodeBase::object(this as *const NodeBase))
        {
            extract_internal_fields(
                cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(NodeBase::object(this as *const NodeBase)),
                &raw mut embedder_fields as *mut *mut rt::c_void,
                EMBEDDER_FIELDS_IN_WEAK_CALLBACK,
            );
        }
        // Zap with something dangerous.
        NodeBase::location(this as *mut NodeBase).store(TaggedObject::with_o(0xCA11));
        VectorGlobalHandlesNode::push_back_move_4(
            pending_phantom_callbacks,
            &mut make_pair_4::<*mut Self, PendingPhantomCallback>(
                this,
                &mut PendingPhantomCallback::new(
                    (*this).weak_callback,
                    NodeBase::parameter(this as *const NodeBase),
                    &raw mut embedder_fields as *mut *mut rt::c_void,
                ),
            ),
        );
        Self::set_state(this, GlobalHandlesNodeState::NEAR_DEATH);
    }

    #[inline]
    pub unsafe fn reset_phantom_handle(this: *mut Self) {
        let handle = NodeBase::parameter(this as *const NodeBase) as *mut *mut usize;
        *handle = std::ptr::null_mut::<usize>();
        NodeSpace::release(this);
    }

    #[inline]
    pub unsafe fn mark_as_free(this: *mut Self) { Self::set_state(this, GlobalHandlesNodeState::FREE); }

    #[inline]
    pub unsafe fn mark_as_used(this: *mut Self) { Self::set_state(this, GlobalHandlesNodeState::NORMAL); }

    #[inline]
    pub unsafe fn global_handles(this: *mut Self) -> *mut GlobalHandles {
        NodeBlock::global_handles(NodeBlock::from(this))
    }

    /// Fields that are not used for managing node memory.
    #[inline]
    pub unsafe fn clear_impl_fields(this: *mut Self) { (*this).weak_callback = None; }
}

impl GlobalHandles {
    pub unsafe fn total_size(this: *const Self) -> usize { NodeSpace::total_size((*this).regular_nodes.arrow()) }

    pub unsafe fn used_size(this: *const Self) -> usize {
        NodeSpace::handles_count((*this).regular_nodes.arrow()).wrapping_mul(size_of::<GlobalHandlesNode>())
    }

    /// Number of global handles.
    pub unsafe fn handles_count(this: *const Self) -> usize { NodeSpace::handles_count((*this).regular_nodes.arrow()) }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).regular_nodes =
            make_unique::<NodeSpace, unique_ptr<NodeSpace, default_delete<NodeSpace>>>(NodeSpace::new(this));
        (*this).young_nodes = vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::new();
        (*this).pending_phantom_callbacks = VectorGlobalHandlesNode::new();
        (*this).second_pass_callbacks = vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::new();
        (*this).second_pass_callbacks_task_posted = false;
        (*this).last_gc_custom_callbacks = 0;
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::destroy(
            &raw mut (*this).second_pass_callbacks,
        );
        VectorGlobalHandlesNode::destroy(&raw mut (*this).pending_phantom_callbacks);
        vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::destroy(&raw mut (*this).young_nodes);
        unique_ptr::<NodeSpace, default_delete<NodeSpace>>::destroy_2::<()>(&raw mut (*this).regular_nodes);
    }
}

pub unsafe fn needs_tracking_in_young_nodes(value: TaggedObject, node: *mut GlobalHandlesNode) -> bool {
    HeapLayout::in_young_generation(value) && !GlobalHandlesNode::is_in_young_list(node)
}

impl GlobalHandles {
    /// Creates a new global handle that is alive until Destroy is called.
    pub unsafe fn create_object(this: *mut Self, value: TaggedObject) -> Handle<Object> {
        let node = NodeSpace::allocate((*this).regular_nodes.arrow());
        if needs_tracking_in_young_nodes(value, node) {
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::push_back_copy(
                &raw mut (*this).young_nodes,
                node,
            );
            GlobalHandlesNode::set_in_young_list(node, true);
        }
        NodeBase::publish(node as *mut NodeBase, value)
    }

    pub unsafe fn create_usize(this: *mut Self, value: usize) -> Handle<Object> {
        Self::create_object(this, TaggedObject::with_o(value))
    }

    pub unsafe fn copy_global(location: *mut usize) -> Handle<Object> {
        let global_handles = GlobalHandlesNode::global_handles(NodeBase::from_location(location));
        Self::create_usize(global_handles, *location)
    }

    //
    // API for regular handles.

    pub unsafe fn move_global(from: *mut *mut usize, to: *mut *mut usize) {
        let node = NodeBase::from_location(*from);
        if GlobalHandlesNode::is_weak(node) && GlobalHandlesNode::is_phantom_reset_handle(node) {
            NodeBase::set_parameter(node as *mut NodeBase, to as *mut rt::c_void);
        }
        // Strong handles do not require fixups.
    }

    pub unsafe fn destroy_with_location(location: *mut usize) {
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
        location: *mut usize,
        parameter: *mut rt::c_void,
        phantom_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        GlobalHandlesNode::make_weak_void(NodeBase::from_location(location), parameter, phantom_callback, type_);
    }

    pub unsafe fn make_weak(location_addr: *mut *mut usize) {
        GlobalHandlesNode::make_weak(NodeBase::from_location(*location_addr), location_addr);
    }

    /// Clear the weakness of a global handle.
    pub unsafe fn clear_weakness(location: *mut usize) -> *mut rt::c_void {
        GlobalHandlesNode::clear_weakness(NodeBase::from_location(location))
    }

    pub unsafe fn annotate_strong_retainer(location: *mut usize, label: *const i8) {
        GlobalHandlesNode::annotate_strong_retainer(NodeBase::from_location(location), label);
    }

    /// Tells whether global handle is weak.
    pub unsafe fn is_weak(location: *mut usize) -> bool {
        GlobalHandlesNode::is_weak(NodeBase::from_location(location))
    }

    /// Clears a weak `node` for which `should_reset_node()` returns true.
    ///
    /// Returns false if a node is weak and alive which requires further
    /// processing, and true in all other cases (e.g. also strong nodes).
    #[inline(always)]
    pub unsafe fn reset_weak_node_if_dead(
        this: *mut Self,
        node: *mut GlobalHandlesNode,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) -> bool {
        if !rt::known(should_reset_handle)(
            Isolate::heap_mut(Self::isolate(this)),
            rt::same_bytes(NodeBase::location(node as *mut NodeBase)),
        ) {
            return false;
        }
        match GlobalHandlesNode::weakness_type(node) {
            WeaknessType::NoCallback => {
                GlobalHandlesNode::reset_phantom_handle(node);
            }
            WeaknessType::Callback | WeaknessType::CallbackWithTwoEmbedderFields => {
                GlobalHandlesNode::collect_phantom_callback_data(node, &raw mut (*this).pending_phantom_callbacks);
            }
        }
        true
    }

    /// Marks handles that are phantom or have callbacks based on the predicate
    /// |should_reset_handle| as pending.
    pub unsafe fn iterate_weak_roots_for_phantom_handles(
        this: *mut Self,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        let range = (*this).regular_nodes.deref();
        let mut begin = NodeSpace::begin(range);
        let end = NodeSpace::end(range);
        while begin.ne(end) {
            let node = NodeIterator::deref(&raw mut begin);
            if GlobalHandlesNode::is_weak_retainer(node) {
                Self::reset_weak_node_if_dead(this, node, should_reset_handle);
            }
            NodeIterator::inc(&raw mut begin);
        }
    }

    //  Note: The following *Young* methods are used for the Scavenger to
    //  identify and process handles in the young generation. The set of young
    //  handles is complete but the methods may encounter handles that are
    //  already in old space.

    /// Iterates over strong and dependent handles. See the note above.
    pub unsafe fn iterate_young_strong_and_dependent_roots(this: *mut Self, v: *mut RootVisitor) {
        for node in rt::values(
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::begin_mut(
                &raw mut (*this).young_nodes,
            )
            .__i,
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::end_mut(&raw mut (*this).young_nodes)
                .__i,
        ) {
            if GlobalHandlesNode::is_strong_retainer(node) {
                RootVisitor::dyn_visit_root_pointer(
                    v,
                    Root::GlobalHandles,
                    GlobalHandlesNode::label(node),
                    NodeBase::location(node as *mut NodeBase),
                );
            }
        }
    }

    /// Processes all young weak objects:
    /// - Weak objects for which `should_reset_handle()` returns true are reset;
    /// - Others are passed to `v` iff `v` is not null.
    pub unsafe fn process_weak_young_objects(
        this: *mut Self,
        v: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        for node in rt::values(
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::begin_mut(
                &raw mut (*this).young_nodes,
            )
            .__i,
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::end_mut(&raw mut (*this).young_nodes)
                .__i,
        ) {
            if GlobalHandlesNode::is_weak_retainer(node)
                && !Self::reset_weak_node_if_dead(this, node, should_reset_handle)
            {
                // Node is weak and alive, so it should be passed onto the visitor if
                // present.
                if !v.is_null() {
                    RootVisitor::dyn_visit_root_pointer(
                        v,
                        Root::GlobalHandles,
                        GlobalHandlesNode::label(node),
                        NodeBase::location(node as *mut NodeBase),
                    );
                }
            }
        }
    }

    pub unsafe fn invoke_second_pass_phantom_callbacks(this: *mut Self) {
        if vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::empty(
            &raw const (*this).second_pass_callbacks,
        ) {
            return;
        }
        // The callbacks may allocate, which in turn may lead to another GC run. If we
        // are already processing the callbacks, we do not want to start over from
        // within the inner GC. Newly added callbacks will always be run by the
        // outermost GC run only.
        rt::object!(scope = GCCallbacksScope::construct(Isolate::heap_mut(Self::isolate(this))));
        if GCCallbacksScope::check_reenter(scope) {
            Heap::call_gc_prologue_callbacks(
                Isolate::heap_mut(Self::isolate(this)),
                GC_TYPE_PROCESS_WEAK_CALLBACKS,
                NO_GC_CALLBACK_FLAGS,
                ScopeId::HEAP_EXTERNAL_PROLOGUE,
            );
            {
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer(Isolate::heap_mut((*this).isolate)),
                    ScopeId::HEAP_EXTERNAL_SECOND_PASS_CALLBACKS,
                    ThreadKind::Main,
                ));
                while !vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::empty(
                    &raw const (*this).second_pass_callbacks,
                ) {
                    let mut callback = *vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::back_mut(
                        &raw mut (*this).second_pass_callbacks,
                    );
                    vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::pop_back(
                        &raw mut (*this).second_pass_callbacks,
                    );
                    PendingPhantomCallback::invoke(&raw mut callback, Self::isolate(this), InvocationType::SecondPass);
                }
            }
            Heap::call_gc_epilogue_callbacks(
                Isolate::heap_mut(Self::isolate(this)),
                GC_TYPE_PROCESS_WEAK_CALLBACKS,
                NO_GC_CALLBACK_FLAGS,
                ScopeId::HEAP_EXTERNAL_EPILOGUE,
            );
        }
    }
}

pub unsafe fn update_list_of_young_nodes_impl(
    isolate: *mut Isolate,
    node_list: *mut vector<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>,
) {
    let mut last: usize = 0;
    for node in rt::values(
        vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::begin_mut(node_list).__i,
        vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::end_mut(node_list).__i,
    ) {
        if GlobalHandlesNode::is_in_use(node)
            && !matches!(GlobalHandlesNode::state(node), GlobalHandlesNodeState::NEAR_DEATH)
        {
            if HeapLayout::in_young_generation(NodeBase::object(node as *const NodeBase)) {
                let v = last;
                last = v.wrapping_add(1);
                *vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::index_mut(node_list, v) = node;
                Heap::increment_nodes_copied_in_new_space(Isolate::heap_mut(isolate));
            } else {
                GlobalHandlesNode::set_in_young_list(node, false);
                Heap::increment_nodes_promoted(Isolate::heap_mut(isolate));
            }
        } else {
            GlobalHandlesNode::set_in_young_list(node, false);
            Heap::increment_nodes_died_in_new_space(Isolate::heap_mut(isolate), 1);
        }
    }
    vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::resize(node_list, last);
    vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::shrink_to_fit(node_list);
}

pub unsafe fn clear_list_of_young_nodes_impl(
    isolate: *mut Isolate,
    node_list: *mut vector<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>,
) {
    for node in rt::values(
        vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::begin_mut(node_list).__i,
        vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::end_mut(node_list).__i,
    ) {
        GlobalHandlesNode::set_in_young_list(node, false);
    }
    Heap::increment_nodes_died_in_new_space(
        Isolate::heap_mut(isolate),
        vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::size(node_list) as i32,
    );
    vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::clear(node_list);
    vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::shrink_to_fit(node_list);
}

impl GlobalHandles {
    /// Updates the list of young nodes that is maintained separately.
    pub unsafe fn update_list_of_young_nodes(this: *mut Self) {
        update_list_of_young_nodes_impl((*this).isolate, &raw mut (*this).young_nodes);
    }

    /// Clears the list of young nodes, assuming that the young generation is
    /// empty.
    pub unsafe fn clear_list_of_young_nodes(this: *mut Self) {
        clear_list_of_young_nodes_impl((*this).isolate, &raw mut (*this).young_nodes);
    }

    pub unsafe fn invoke_first_pass_weak_callbacks(this: *mut Self) -> usize {
        (*this).last_gc_custom_callbacks = 0;
        if VectorGlobalHandlesNode::empty(&raw const (*this).pending_phantom_callbacks) {
            return 0;
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer(Isolate::heap_mut(Self::isolate(this))),
            ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES,
            ThreadKind::Main,
        ));
        let mut freed_nodes: usize = 0;
        rt::scoped!(VectorGlobalHandlesNode, pending_phantom_callbacks = VectorGlobalHandlesNode::new());
        VectorGlobalHandlesNode::swap(&raw mut pending_phantom_callbacks, &raw mut (*this).pending_phantom_callbacks);
        // The initial pass callbacks must simply clear the nodes.
        for pair in rt::each(
            VectorGlobalHandlesNode::begin_mut(&raw mut pending_phantom_callbacks).__i,
            VectorGlobalHandlesNode::end_mut(&raw mut pending_phantom_callbacks).__i,
        ) {
            let node = (*pair).first;
            PendingPhantomCallback::invoke(&raw mut (*pair).second, Self::isolate(this), InvocationType::FirstPass);
            // Transition to second pass. It is required that the first pass callback
            // resets the handle using |v8::PersistentBase::Reset|. Also see comments
            // on |v8::WeakCallbackInfo|.
            check_with_msg!(
                matches!(GlobalHandlesNode::state(node), GlobalHandlesNodeState::FREE),
                c"Handle not reset in first callback. See comments on |v8::WeakCallbackInfo|."
            );
            if PendingPhantomCallback::callback(&raw const (*pair).second).is_some() {
                vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::push_back_copy_6(
                    &raw mut (*this).second_pass_callbacks,
                    &raw const (*pair).second,
                );
            }
            freed_nodes = freed_nodes.wrapping_add(1);
        }
        (*this).last_gc_custom_callbacks = freed_nodes;
        0
    }
}

#[cfg(not(feature = "libv8.so"))]
impl PendingPhantomCallback {
    pub unsafe fn invoke(this: *mut Self, isolate: *mut Isolate, type_: InvocationType) {
        let mut callback_addr: *mut Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)> =
            std::ptr::null_mut::<Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>>();
        if matches!(type_, InvocationType::FirstPass) {
            callback_addr = &raw mut (*this).callback;
        }
        let data = WeakCallbackInfo::<(), rt::c_void>::new(
            isolate as *mut v8_isolate::Isolate,
            (*this).parameter,
            &raw mut (*this).embedder_fields as *mut *mut rt::c_void,
            callback_addr,
        );
        let callback = (*this).callback;
        (*this).callback = None;
        rt::known(callback)(&raw const data);
    }
}

impl GlobalHandles {
    /// Schedule or invoke second pass weak callbacks.
    pub unsafe fn post_garbage_collection_processing(this: *mut Self, gc_callback_flags: GCCallbackFlags) {
        // Process weak global handle callbacks. This must be done after the
        // GC is completely done, because the callbacks may invoke arbitrary
        // API functions.
        if vector::<PendingPhantomCallback, allocator<PendingPhantomCallback>>::empty(
            &raw const (*this).second_pass_callbacks,
        ) {
            return;
        }
        let synchronous_second_pass = Isolate::memory_saver_mode_enabled((*this).isolate)
            || V8_FLAGS.predictable.to_bool()
            || Heap::is_tearing_down(Isolate::heap_mut((*this).isolate))
            || (gc_callback_flags
                & (GC_CALLBACK_FLAG_FORCED
                    | GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE
                    | GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING))
                != 0;
        if synchronous_second_pass {
            Self::invoke_second_pass_phantom_callbacks(this);
            return;
        }
        if !(*this).second_pass_callbacks_task_posted {
            (*this).second_pass_callbacks_task_posted = true;
            {
                rt::temp!(t, shared_ptr<TaskRunner>);
                rt::temp!(t_2, function_6);
                rt::temp!(t_3, unique_ptr<CancelableTask, default_delete<CancelableTask>>);
                *t.p() = Platform::get_foreground_task_runner(
                    V8::get_current_platform(),
                    Self::isolate(this) as *mut v8_isolate::Isolate,
                );
                TaskRunner::post_task(
                    (*t.live()).arrow(),
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_cancelable_task({
                        *t_3.p() = make_cancelable_task(Self::isolate(this), {
                            function_6::construct::<PostGarbageCollectionProcessingClosure>(
                                t_2.p(),
                                PostGarbageCollectionProcessingClosure { this_: this },
                            );
                            t_2.live()
                        });
                        t_3.live()
                    }),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_19_VALUE.p() }),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostGarbageCollectionProcessingClosure {
    pub this_: *mut GlobalHandles,
}

impl PostGarbageCollectionProcessingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        (*(*this).this_).second_pass_callbacks_task_posted = false;
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(GlobalHandles::isolate((*this).this_)));
        rt::object!(
            no_js_object_modification =
                DisallowJSObjectModification::construct_with_isolate(GlobalHandles::isolate((*this).this_))
        );
        GlobalHandles::invoke_second_pass_phantom_callbacks((*this).this_);
    }
}

rt::forward!(PostGarbageCollectionProcessingClosure as Call_2: call(this: *const Self) = Self::call);

impl GlobalHandles {
    pub unsafe fn iterate_strong_roots(this: *mut Self, v: *mut RootVisitor) {
        let range = (*this).regular_nodes.deref();
        let mut begin = NodeSpace::begin(range);
        let end = NodeSpace::end(range);
        while begin.ne(end) {
            let node = NodeIterator::deref(&raw mut begin);
            if GlobalHandlesNode::is_strong_retainer(node) {
                RootVisitor::dyn_visit_root_pointer(
                    v,
                    Root::GlobalHandles,
                    GlobalHandlesNode::label(node),
                    NodeBase::location(node as *mut NodeBase),
                );
            }
            NodeIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn iterate_weak_roots(this: *mut Self, v: *mut RootVisitor) {
        let range = (*this).regular_nodes.deref();
        let mut begin = NodeSpace::begin(range);
        let end = NodeSpace::end(range);
        while begin.ne(end) {
            let node = NodeIterator::deref(&raw mut begin);
            if GlobalHandlesNode::is_weak(node) {
                RootVisitor::dyn_visit_root_pointer(
                    v,
                    Root::GlobalHandles,
                    GlobalHandlesNode::label(node),
                    NodeBase::location(node as *mut NodeBase),
                );
            }
            NodeIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn iterate_all_roots(this: *mut Self, v: *mut RootVisitor) {
        let range = (*this).regular_nodes.deref();
        let mut begin = NodeSpace::begin(range);
        let end = NodeSpace::end(range);
        while begin.ne(end) {
            let node = NodeIterator::deref(&raw mut begin);
            if GlobalHandlesNode::is_weak_or_strong_retainer(node) {
                RootVisitor::dyn_visit_root_pointer(
                    v,
                    Root::GlobalHandles,
                    GlobalHandlesNode::label(node),
                    NodeBase::location(node as *mut NodeBase),
                );
            }
            NodeIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn iterate_all_young_roots(this: *mut Self, v: *mut RootVisitor) {
        for node in rt::values(
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::begin_mut(
                &raw mut (*this).young_nodes,
            )
            .__i,
            vector::<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>::end_mut(&raw mut (*this).young_nodes)
                .__i,
        ) {
            if GlobalHandlesNode::is_weak_or_strong_retainer(node) {
                RootVisitor::dyn_visit_root_pointer(
                    v,
                    Root::GlobalHandles,
                    GlobalHandlesNode::label(node),
                    NodeBase::location(node as *mut NodeBase),
                );
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn apply_persistent_handle_visitor(
        this: *mut Self,
        visitor: *mut PersistentHandleVisitor,
        node: *mut GlobalHandlesNode,
    ) {
        let mut value = NodeBase::handle(node as *mut NodeBase).base.location();
        PersistentHandleVisitor::dyn_visit_persistent_handle(
            visitor,
            &raw mut value as *mut Persistent<Value>,
            NodeBase::wrapper_class_id(node as *const NodeBase),
        );
    }

    pub unsafe fn iterate_all_roots_for_testing(this: *mut Self, visitor: *mut PersistentHandleVisitor) {
        let range = (*this).regular_nodes.deref();
        let mut begin = NodeSpace::begin(range);
        let end = NodeSpace::end(range);
        while begin.ne(end) {
            let node = NodeIterator::deref(&raw mut begin);
            if GlobalHandlesNode::is_weak_or_strong_retainer(node) {
                Self::apply_persistent_handle_visitor(this, visitor, node);
            }
            NodeIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn record_stats(this: *mut Self, stats: *mut HeapStats) {
        (*stats).global_handle_count = 0;
        (*stats).weak_global_handle_count = 0;
        (*stats).pending_global_handle_count = 0;
        (*stats).near_death_global_handle_count = 0;
        (*stats).free_global_handle_count = 0;
        let range = (*this).regular_nodes.deref();
        let mut begin = NodeSpace::begin(range);
        let end = NodeSpace::end(range);
        while begin.ne(end) {
            let node = NodeIterator::deref(&raw mut begin);
            (*stats).global_handle_count = (*stats).global_handle_count.wrapping_add(1);
            if matches!(GlobalHandlesNode::state(node), GlobalHandlesNodeState::WEAK) {
                (*stats).weak_global_handle_count = (*stats).weak_global_handle_count.wrapping_add(1);
            } else if matches!(GlobalHandlesNode::state(node), GlobalHandlesNodeState::NEAR_DEATH) {
                (*stats).near_death_global_handle_count = (*stats).near_death_global_handle_count.wrapping_add(1);
            } else if matches!(GlobalHandlesNode::state(node), GlobalHandlesNodeState::FREE) {
                (*stats).free_global_handle_count = (*stats).free_global_handle_count.wrapping_add(1);
            }
            NodeIterator::inc(&raw mut begin);
        }
    }
}

impl EternalHandles {
    pub unsafe fn destroy(this: *mut Self) {
        for block in rt::values(
            vector::<*mut usize, allocator<*mut usize>>::begin_mut(&raw mut (*this).blocks).__i,
            vector::<*mut usize, allocator<*mut usize>>::end_mut(&raw mut (*this).blocks).__i,
        ) {
            if !block.is_null() {
                rt::operator_delete_array(block as *mut rt::c_void);
            }
        }
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).young_node_indices);
        vector::<*mut usize, allocator<*mut usize>>::destroy(&raw mut (*this).blocks);
    }

    /// Iterates over all handles.
    pub unsafe fn iterate_all_roots(this: *mut Self, visitor: *mut RootVisitor) {
        let mut limit = (*this).size;
        for block in rt::values(
            vector::<*mut usize, allocator<*mut usize>>::begin_mut(&raw mut (*this).blocks).__i,
            vector::<*mut usize, allocator<*mut usize>>::end_mut(&raw mut (*this).blocks).__i,
        ) {
            RootVisitor::visit_root_pointers(
                visitor,
                Root::EternalHandles,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr_ptr(block),
                FullObjectSlot::with_ptr_ptr(block.offset(limit.min(Self::SIZE) as isize)),
            );
            limit = limit.wrapping_sub(Self::SIZE);
        }
    }

    /// Iterates over all handles which might be in the young generation.
    pub unsafe fn iterate_young_roots(this: *mut Self, visitor: *mut RootVisitor) {
        for index in rt::values(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut (*this).young_node_indices).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut (*this).young_node_indices).__i,
        ) {
            RootVisitor::dyn_visit_root_pointer(
                visitor,
                Root::EternalHandles,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr_ptr(Self::get_location(this, index)),
            );
        }
    }

    /// Rebuilds new space list.
    pub unsafe fn post_garbage_collection_processing(this: *mut Self) {
        let mut last: usize = 0;
        for index in rt::values(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut (*this).young_node_indices).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut (*this).young_node_indices).__i,
        ) {
            if HeapLayout::in_young_generation(TaggedObject::with_o(*Self::get_location(this, index))) {
                let v = last;
                last = v.wrapping_add(1);
                *vector::<i32, allocator<i32>>::index_mut(&raw mut (*this).young_node_indices, v) = index;
            }
        }
        vector::<i32, allocator<i32>>::resize(&raw mut (*this).young_node_indices, last);
    }

    pub unsafe fn create(this: *mut Self, isolate: *mut Isolate, object: TaggedObject, index: *mut i32) {
        if object.base.eq(TaggedObject::new().base) {
            return;
        }
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base);
        let block = (*this).size >> Self::SHIFT;
        let offset = (*this).size & Self::MASK;
        // Need to resize.
        if offset == 0 {
            let next_block = rt::operator_new_array(Self::SIZE as usize * size_of::<usize>()) as *mut usize;
            memset_pointer(FullObjectSlot::with_ptr_ptr(next_block), the_hole, Self::SIZE as usize);
            vector::<*mut usize, allocator<*mut usize>>::push_back_copy(&raw mut (*this).blocks, next_block);
        }
        *(*vector::<*mut usize, allocator<*mut usize>>::index_mut(&raw mut (*this).blocks, block as usize))
            .offset(offset as isize) = object.base.ptr();
        if HeapLayout::in_young_generation(object) {
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).young_node_indices, (*this).size);
        }
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        *index = v;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/handles/global_handles.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
