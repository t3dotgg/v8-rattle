// Copyright 2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h, src/handles/global-handles.cc, src/handles/global-handles.h

use crate::include::v8_callbacks::{
    GCCallbackFlags, kGCCallbackFlagCollectAllAvailableGarbage, kGCCallbackFlagForced,
    kGCCallbackFlagSynchronousPhantomCallbackProcessing, kGCTypeProcessWeakCallbacks, kNoGCCallbackFlags,
};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_persistent_handle::{Persistent, PersistentHandleVisitor, PersistentHandleVisitor_vtable};
use crate::include::v8_platform::{Platform, TaskRunner};
use crate::include::v8_profiler::HeapProfiler;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{
    WeakCallbackInfo, WeakCallbackType, kEmbedderFieldsInWeakCallback, weak_callback_type,
};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_release;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_CancelableTask, unique_ptr_NodeSpace_Node,
};
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_01d95;
use crate::lib::__vector::vector::{
    __Cr_vector_Node_ptr_44cc6, __Cr_vector_e8887, vector_4606, vector_PendingPhantomCallback, vector_i32,
    vector_usize_ptr,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_17471, source_location};
use crate::src::base::bit_field::{
    BitField_State_0_2_u8, BitField_WeaknessType_3_2_u8, BitField_bool_2_1_u8, base_kShift_26d4c, base_kShift_e82a8,
};
use crate::src::base::growing_circular_queue::base_GrowingCircularQueue_a8fd5;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::common::assert_scope::{DisallowJSObjectModification, DisallowJavascriptExecution};
use crate::src::common::globals::{kGlobalHandleZapValue, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::heap::gc_tracer::GCTracer_Scope;
use crate::src::heap::heap::{GCCallbacksScope, Heap, HeapStats, StrongRootAllocator_usize};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_77a4d,
};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{HeapObject, IsJSObject};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullObjectSlot, MemsetPointer};
use crate::src::objects::tagged::{
    ReadOnly, Tagged_HeapObject, Tagged_Object, Tagged_ReadOnly_FixedArray, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::tasks::task_utils::MakeCancelableTask;

impl GlobalHandles {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn internal_Create_T_19_50ebd<T: Copy>(
        this: *mut Self,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        internal_Cast_T_SourceLocation_520_d4b93::<Object, T>(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_Create_T_19_d469b<T: Copy>(
        this: *mut Self,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        internal_TrustedCast_T_SourceLocation_390_77a4d::<Object, T>(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_Create_T_19_f8bbd<T: Copy>(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        // The compiler should only pick this method if T is not Object.
        internal_Cast_T_SourceLocation_520_d4b93::<Object, T>(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_ReadOnly_FixedArray(
        this: *mut Self,
        value: Tagged_ReadOnly_FixedArray,
    ) -> Handle<ReadOnly<FixedArray>> {
        // The compiler should only pick this method if T is not Object.
        internal_Cast_T_SourceLocation_520_d4b93::<Object, ReadOnly<FixedArray>>(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl GlobalHandleVector<HeapObject> {
    /// Handles into the GlobalHandleVector become invalid when they are removed,
    /// so "pop" returns a raw object rather than a handle.
    #[inline]
    pub unsafe fn Pop(this: *mut Self) -> Tagged_HeapObject {
        let obj = Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(*__Cr_vector_e8887::<usize, StrongRootAllocator_usize>::back(
                &raw mut (*this).locations_,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::pop_back(&raw mut (*this).locations_);
        obj
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::empty(&raw const (*this).locations_)
    }

    #[inline]
    pub unsafe fn Push_Tagged_HeapObject(this: *mut Self, val: Tagged_HeapObject) {
        __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::push_back_usize_ref(
            &raw mut (*this).locations_,
            &mut val.base.ptr(),
        );
    }
}

impl<T: Copy> GlobalHandleVector<T> {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            locations_: __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::new(
                StrongRootAllocator_usize::new_Heap(heap),
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::__Cr_dtor_4674e(&raw mut (*this).locations_);
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, val: internal_Tagged_c3d49<T, Tagged_HeapObject>) {
        __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::push_back_usize_ref(
            &raw mut (*this).locations_,
            &mut val.base.base.ptr(),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> GlobalHandleVector_Iterator_<T> {
        GlobalHandleVector_Iterator_::<T>::new(__Cr_vector_e8887::<usize, StrongRootAllocator_usize>::begin(
            &raw mut (*this).locations_,
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> GlobalHandleVector_Iterator_<T> {
        GlobalHandleVector_Iterator_::<T>::new(__Cr_vector_e8887::<usize, StrongRootAllocator_usize>::end(
            &raw mut (*this).locations_,
        ))
    }
}

impl GlobalHandleCircularQueue_HeapObject {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> Tagged_HeapObject {
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(base_GrowingCircularQueue_a8fd5::<usize, StrongRootAllocator_usize>::Dequeue(
                &raw mut (*this).locations_,
            )),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            locations_: base_GrowingCircularQueue_a8fd5::<usize, StrongRootAllocator_usize>::new(
                StrongRootAllocator_usize::new_Heap(heap),
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        base_GrowingCircularQueue_a8fd5::<usize, StrongRootAllocator_usize>::base_dtor_d939c(
            &raw mut (*this).locations_,
        );
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        base_GrowingCircularQueue_a8fd5::<usize, StrongRootAllocator_usize>::empty(&raw const (*this).locations_)
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, val: Tagged_HeapObject) {
        base_GrowingCircularQueue_a8fd5::<usize, StrongRootAllocator_usize>::Enqueue_usize(
            &raw mut (*this).locations_,
            val.base.ptr(),
        );
    }
}

pub const kBlockSize: usize = 256;

/// Various internal weakness types for Persistent and Global handles.
pub type WeaknessType = i32;
pub mod weakness_type {
    /// Weakness with custom callback and an embedder-provided parameter.
    pub const kCallback: i32 = 0;
    /// Weakness with custom callback and an embedder-provided parameter. In
    /// addition the first two embedder fields are passed along. Note that the
    /// internal fields must contain aligned non-V8 pointers. Getting pointers to
    /// V8 objects through this interface would be GC unsafe so in that case the
    /// embedder gets a null pointer instead.
    pub const kCallbackWithTwoEmbedderFields: i32 = 1;
    /// Weakness where the handle is automatically reset in the garbage collector
    /// when the object is no longer reachable.
    pub const kNoCallback: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles_NodeBlock_Node {
    pub nodes_: [GlobalHandles_Node; kBlockSize],
    pub next_: *mut GlobalHandles_NodeBlock_Node,
    pub global_handles_: *mut GlobalHandles,
    pub space_: *mut GlobalHandles_NodeSpace_Node,
    pub next_used_: *mut GlobalHandles_NodeBlock_Node,
    pub prev_used_: *mut GlobalHandles_NodeBlock_Node,
    pub used_nodes_: u32,
}

impl GlobalHandles_NodeBlock_Node {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        global_handles: *mut GlobalHandles,
        space: *mut GlobalHandles_NodeSpace_Node,
        next: *mut Self,
    ) {
        rt::construct_array(
            &raw mut (*this).nodes_ as *mut GlobalHandles_Node,
            rt::len(&raw const (*this).nodes_),
            |e_1| *e_1 = GlobalHandles_Node::new(),
        );
        (*this).next_ = next;
        (*this).global_handles_ = global_handles;
        (*this).space_ = space;
        (*this).next_used_ = std::ptr::null_mut::<Self>();
        (*this).prev_used_ = std::ptr::null_mut::<Self>();
        (*this).used_nodes_ = 0;
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut GlobalHandles_Node {
        (&raw mut (*this).nodes_ as *mut GlobalHandles_Node).add(index)
    }

    #[inline]
    pub unsafe fn space(this: *const Self) -> *mut GlobalHandles_NodeSpace_Node { (*this).space_ }

    #[inline]
    pub unsafe fn global_handles(this: *const Self) -> *mut GlobalHandles { (*this).global_handles_ }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn next_used(this: *const Self) -> *mut Self { (*this).next_used_ }

    #[inline(always)]
    pub unsafe fn From(node: *mut GlobalHandles_Node) -> *mut Self {
        let firstNode = node.offset((NodeBase_Node::index(node as *const NodeBase_Node) as isize).wrapping_neg());
        let block = firstNode as *mut Self;
        block
    }

    #[inline(always)]
    pub unsafe fn IncreaseUsage(this: *mut Self) -> bool {
        let v_1 = (*this).used_nodes_;
        (*this).used_nodes_ = v_1.wrapping_add(1);
        v_1 == 0
    }

    #[inline(always)]
    pub unsafe fn ListAdd(this: *mut Self, top: *mut *mut Self) {
        let old_top = *top;
        *top = this;
        (*this).next_used_ = old_top;
        (*this).prev_used_ = std::ptr::null_mut::<Self>();
        if !old_top.is_null() {
            (*old_top).prev_used_ = this;
        }
    }

    #[inline(always)]
    pub unsafe fn DecreaseUsage(this: *mut Self) -> bool {
        (*this).used_nodes_ = (*this).used_nodes_.wrapping_sub(1);
        (*this).used_nodes_ == 0
    }

    #[inline(always)]
    pub unsafe fn ListRemove(this: *mut Self, top: *mut *mut Self) {
        if !(*this).next_used_.is_null() {
            (*(*this).next_used_).prev_used_ = (*this).prev_used_;
        }
        if !(*this).prev_used_.is_null() {
            (*(*this).prev_used_).next_used_ = (*this).next_used_;
        }
        if this == *top {
            *top = (*this).next_used_;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles_NodeIterator_NodeBlock_Node {
    pub block_: *mut GlobalHandles_NodeBlock_Node,
    pub index_: usize,
}

impl GlobalHandles_NodeIterator_NodeBlock_Node {
    #[inline]
    pub unsafe fn new(block: *mut GlobalHandles_NodeBlock_Node) -> Self { Self { block_: block, index_: 0 } }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.block_ != other.block_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        if (*this).index_ < kBlockSize {
            return this;
        }
        (*this).index_ = 0;
        (*this).block_ = GlobalHandles_NodeBlock_Node::next_used((*this).block_);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut GlobalHandles_Node {
        GlobalHandles_NodeBlock_Node::at((*this).block_, (*this).index_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles_NodeSpace_Node {
    pub global_handles_: *mut GlobalHandles,
    pub first_block_: *mut GlobalHandles_NodeBlock_Node,
    pub first_used_block_: *mut GlobalHandles_NodeBlock_Node,
    pub first_free_: *mut GlobalHandles_Node,
    pub blocks_: usize,
    pub handles_count_: usize,
}

impl GlobalHandles_NodeSpace_Node {
    #[inline]
    pub unsafe fn new(global_handles: *mut GlobalHandles) -> Self {
        Self {
            global_handles_: global_handles,
            first_block_: std::ptr::null_mut::<GlobalHandles_NodeBlock_Node>(),
            first_used_block_: std::ptr::null_mut::<GlobalHandles_NodeBlock_Node>(),
            first_free_: std::ptr::null_mut::<GlobalHandles_Node>(),
            blocks_: 0,
            handles_count_: 0,
        }
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> GlobalHandles_NodeIterator_NodeBlock_Node {
        GlobalHandles_NodeIterator_NodeBlock_Node::new((*this).first_used_block_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> GlobalHandles_NodeIterator_NodeBlock_Node {
        GlobalHandles_NodeIterator_NodeBlock_Node::new(std::ptr::null_mut::<GlobalHandles_NodeBlock_Node>())
    }

    #[inline]
    pub unsafe fn TotalSize(this: *const Self) -> usize {
        (*this).blocks_.wrapping_mul(size_of::<GlobalHandles_Node>()).wrapping_mul(kBlockSize)
    }

    #[inline]
    pub unsafe fn handles_count(this: *const Self) -> usize { (*this).handles_count_ }

    pub unsafe fn dtor(this: *mut Self) {
        let mut block = (*this).first_block_;
        while !block.is_null() {
            let tmp = GlobalHandles_NodeBlock_Node::next(block);
            if !block.is_null() {
                rt::operator_delete(block as *mut rt::c_void);
            }
            block = tmp;
        }
    }

    #[inline(always)]
    pub unsafe fn Allocate(this: *mut Self) -> *mut GlobalHandles_Node {
        if (*this).first_free_.is_null() {
            let p_1 = rt::operator_new(size_of::<GlobalHandles_NodeBlock_Node>()) as *mut GlobalHandles_NodeBlock_Node;
            GlobalHandles_NodeBlock_Node::ctor(p_1, (*this).global_handles_, this, (*this).first_block_);
            (*this).first_block_ = p_1;
            (*this).blocks_ = (*this).blocks_.wrapping_add(1);
            Self::PutNodesOnFreeList(this, (*this).first_block_);
        }
        let node = (*this).first_free_;
        (*this).first_free_ = GlobalHandles_Node::next_free((*this).first_free_);
        let block = GlobalHandles_NodeBlock_Node::From(node);
        if GlobalHandles_NodeBlock_Node::IncreaseUsage(block) {
            GlobalHandles_NodeBlock_Node::ListAdd(block, &raw mut (*this).first_used_block_);
        }
        StatsCounter::Increment(
            Counters::global_handles(Isolate::counters(GlobalHandles::isolate((*this).global_handles_))),
            1,
        );
        (*this).handles_count_ = (*this).handles_count_.wrapping_add(1);
        node
    }

    pub unsafe fn PutNodesOnFreeList(this: *mut Self, block: *mut GlobalHandles_NodeBlock_Node) {
        let mut i = (kBlockSize - 1) as i32;
        while i >= 0 {
            let node = GlobalHandles_NodeBlock_Node::at(block, i as usize);
            let index = i as u8;
            NodeBase_Node::set_index(node as *mut NodeBase_Node, index);
            NodeBase_Node::Free(node as *mut NodeBase_Node, (*this).first_free_);
            (*this).first_free_ = node;
            i = i.wrapping_sub(1);
        }
    }

    pub unsafe fn Release(node: *mut GlobalHandles_Node) {
        let block = GlobalHandles_NodeBlock_Node::From(node);
        Self::Free(GlobalHandles_NodeBlock_Node::space(block), node);
    }

    #[inline(always)]
    pub unsafe fn Free(this: *mut Self, node: *mut GlobalHandles_Node) {
        rt::check!(GlobalHandles_Node::IsInUse(node), V8_Fatal, c"node->IsInUse()");
        NodeBase_Node::Release(node as *mut NodeBase_Node, (*this).first_free_);
        (*this).first_free_ = node;
        let block = GlobalHandles_NodeBlock_Node::From(node);
        if GlobalHandles_NodeBlock_Node::DecreaseUsage(block) {
            GlobalHandles_NodeBlock_Node::ListRemove(block, &raw mut (*this).first_used_block_);
        }
        StatsCounter::Decrement(
            Counters::global_handles(Isolate::counters(GlobalHandles::isolate((*this).global_handles_))),
            1,
        );
        (*this).handles_count_ = (*this).handles_count_.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeBase_Node {
    /// Storage for object pointer.
    ///
    /// Placed first to avoid offset computation. The stored data is equivalent to
    /// an Object. It is stored as a plain Address for convenience (smallest number
    /// of casts), and because it is a private implementation detail: the public
    /// interface provides type safety.
    pub object_: usize,
    /// Class id set by the embedder.
    pub class_id_: u16,
    /// Index in the containing handle block.
    pub index_: u8,
    pub flags_: u8,
    /// The meaning of this field depends on node state:
    /// - Node in free list: Stores next free node pointer.
    /// - Otherwise, specific to the node implementation.
    pub data_: NodeBase_Node_Union,
}

impl NodeBase_Node {
    #[inline]
    pub unsafe fn FromLocation(location: *mut usize) -> *mut GlobalHandles_Node { location as *mut GlobalHandles_Node }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { object_: kNullAddress, class_id_: 0, index_: 0, flags_: 0, data_: NodeBase_Node_Union::new() }
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, free_list: *mut GlobalHandles_Node) {
        Self::ClearFields(this);
        GlobalHandles_Node::MarkAsFree(Self::AsChild(this));
        (*this).data_.next_free = free_list;
    }

    /// Publishes all internal state to be consumed by other threads.
    #[inline]
    pub unsafe fn Publish(this: *mut Self, object: Tagged_Object) -> Handle<Object> {
        *(*this).data_.parameter() = std::ptr::null_mut::<rt::c_void>();
        GlobalHandles_Node::MarkAsUsed(Self::AsChild(this));
        __atomic_base_usize_0::store(
            &raw mut (*(&raw mut (*this).object_ as *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>))
                .base
                .base,
            object.base.ptr(),
            memory_order_release,
        );
        Self::handle(this)
    }

    #[inline]
    pub unsafe fn Release(this: *mut Self, free_list: *mut GlobalHandles_Node) { Self::Free(this, free_list); }

    #[inline]
    pub unsafe fn object(this: *const Self) -> Tagged_Object { Tagged_Object::new_usize((*this).object_) }

    #[inline]
    pub unsafe fn location(this: *mut Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(&raw const (*this).object_)
    }

    #[inline]
    pub unsafe fn handle(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(&raw mut (*this).object_)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> u8 { (*this).index_ }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: u8) { (*this).index_ = value; }

    #[inline]
    pub unsafe fn wrapper_class_id(this: *const Self) -> u16 { (*this).class_id_ }

    #[inline]
    pub unsafe fn set_parameter(this: *mut Self, parameter: *mut rt::c_void) { *(*this).data_.parameter() = parameter; }

    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *mut rt::c_void { *(*this).data_.parameter() }

    #[inline]
    pub unsafe fn AsChild(this: *mut Self) -> *mut GlobalHandles_Node { this as *mut GlobalHandles_Node }

    #[inline]
    pub unsafe fn ClearFields(this: *mut Self) {
        // Zap the values for eager trapping.
        (*this).object_ = kGlobalHandleZapValue;
        (*this).class_id_ = HeapProfiler::kPersistentHandleNoClassId;
        GlobalHandles_Node::ClearImplFields(Self::AsChild(this));
    }
}

/// The meaning of this field depends on node state:
/// - Node in free list: Stores next free node pointer.
/// - Otherwise, specific to the node implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeBase_Node_Union {
    pub next_free: *mut GlobalHandles_Node,
}

impl NodeBase_Node_Union {
    #[inline(always)]
    pub unsafe fn parameter(&self) -> *mut *mut rt::c_void { &raw const *self as *mut *mut rt::c_void }
}

impl NodeBase_Node_Union {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_free: std::ptr::null_mut::<GlobalHandles_Node>() } }
}

pub unsafe fn ExtractInternalFields(
    jsobject: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    embedder_fields: *mut *mut rt::c_void,
    len: i32,
) {
    let field_count = JSObject::GetEmbedderFieldCount(jsobject.op_arrow());
    for i in 0..len {
        if field_count == i {
            break;
        }
        let mut pointer = std::ptr::null_mut::<rt::c_void>();
        if EmbedderDataSlot::new(jsobject, i)
            .DeprecatedToAlignedPointer(IsolateForPointerCompression::new_Isolate(Isolate::Current()), &raw mut pointer)
        {
            *embedder_fields.offset(i as isize) = pointer;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles_Node {
    pub base: NodeBase_Node,
    /// Handle specific callback - might be a weak reference in disguise.
    pub weak_callback_: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
}

/// State transition diagram:
/// FREE -> NORMAL <-> WEAK -> {NEAR_DEATH, FREE} -> FREE
pub type GlobalHandles_Node_State = u32;
impl GlobalHandles_Node {
    pub const FREE: GlobalHandles_Node_State = 0;
    /// Strong global handle.
    pub const NORMAL: GlobalHandles_Node_State = 1;
    /// Flagged as weak and still considered as live.
    pub const WEAK: GlobalHandles_Node_State = 2;
    /// Temporary state used in GC to sanity check that handles are reset in
    /// their first pass callback.
    pub const NEAR_DEATH: GlobalHandles_Node_State = 3;

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NodeBase_Node::new(), weak_callback_: None };
        Self::set_in_young_list(&raw mut this, false);
        this
    }

    #[inline]
    pub unsafe fn label(this: *const Self) -> *const i8 {
        if Self::state(this) == Self::NORMAL {
            *(*this).base.data_.parameter() as *mut i8
        } else {
            std::ptr::null_mut::<i8>()
        }
    }

    // State and flag accessors.

    #[inline]
    pub unsafe fn state(this: *const Self) -> GlobalHandles_Node_State {
        BitField_State_0_2_u8::base_decode_u8_ce2d7::<{ BitField_State_0_2_u8::base_kMask_45a45 }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: GlobalHandles_Node_State) {
        (*this).base.flags_ = BitField_State_0_2_u8::update_State((*this).base.flags_, state);
    }

    #[inline]
    pub unsafe fn is_in_young_list(this: *const Self) -> bool {
        BitField_bool_2_1_u8::base_decode_u8_9a98b::<{ BitField_bool_2_1_u8::base_kMask_4746c }>((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_in_young_list(this: *mut Self, v: bool) {
        (*this).base.flags_ = BitField_bool_2_1_u8::update_bool::<
            { BitField_bool_2_1_u8::base_kMask_4746c },
            { base_kShift_e82a8 },
        >((*this).base.flags_, v);
    }

    #[inline]
    pub unsafe fn weakness_type(this: *const Self) -> WeaknessType {
        BitField_WeaknessType_3_2_u8::base_decode_u8_e2b2f::<
            { BitField_WeaknessType_3_2_u8::base_kMask_8f495 },
            { base_kShift_26d4c },
        >((*this).base.flags_)
    }

    #[inline]
    pub unsafe fn set_weakness_type(this: *mut Self, weakness_type: WeaknessType) {
        (*this).base.flags_ = BitField_WeaknessType_3_2_u8::base_update_u8_T_053c3::<
            { BitField_WeaknessType_3_2_u8::base_kMask_8f495 },
            { base_kShift_26d4c },
        >((*this).base.flags_, weakness_type);
    }

    #[inline]
    pub unsafe fn IsWeak(this: *const Self) -> bool { Self::state(this) == Self::WEAK }

    #[inline]
    pub unsafe fn IsInUse(this: *const Self) -> bool { Self::state(this) != Self::FREE }

    #[inline]
    pub unsafe fn IsPhantomResetHandle(this: *const Self) -> bool {
        Self::weakness_type(this) == weakness_type::kNoCallback
    }

    #[inline]
    pub unsafe fn IsWeakOrStrongRetainer(this: *const Self) -> bool {
        Self::state(this) == Self::NORMAL || Self::state(this) == Self::WEAK
    }

    #[inline]
    pub unsafe fn IsStrongRetainer(this: *const Self) -> bool { Self::state(this) == Self::NORMAL }

    #[inline]
    pub unsafe fn IsWeakRetainer(this: *const Self) -> bool { Self::state(this) == Self::WEAK }

    /// Accessors for next free node in the free list.
    #[inline]
    pub unsafe fn next_free(this: *mut Self) -> *mut Self { (*this).base.data_.next_free }

    #[inline]
    pub unsafe fn MakeWeak_void_ptr(
        this: *mut Self,
        parameter: *mut rt::c_void,
        phantom_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        let _cmp = CmpNEImpl_usize_usize((*this).base.object_, kGlobalHandleZapValue);
        rt::check!(_cmp, V8_Fatal, c"object_ != kGlobalHandleZapValue");
        Self::set_state(this, Self::WEAK);
        match type_ {
            weak_callback_type::kParameter => {
                Self::set_weakness_type(this, weakness_type::kCallback);
            }
            weak_callback_type::kInternalFields => {
                Self::set_weakness_type(this, weakness_type::kCallbackWithTwoEmbedderFields);
            }
            _ => {}
        }
        NodeBase_Node::set_parameter(this as *mut NodeBase_Node, parameter);
        (*this).weak_callback_ = phantom_callback;
    }

    #[inline]
    pub unsafe fn MakeWeak(this: *mut Self, location_addr: *mut *mut usize) {
        let _cmp = CmpNEImpl_usize_usize((*this).base.object_, kGlobalHandleZapValue);
        rt::check!(_cmp, V8_Fatal, c"object_ != kGlobalHandleZapValue");
        Self::set_state(this, Self::WEAK);
        Self::set_weakness_type(this, weakness_type::kNoCallback);
        NodeBase_Node::set_parameter(this as *mut NodeBase_Node, location_addr as *mut rt::c_void);
        (*this).weak_callback_ = None;
    }

    #[inline]
    pub unsafe fn ClearWeakness(this: *mut Self) -> *mut rt::c_void {
        let p = NodeBase_Node::parameter(this as *const NodeBase_Node);
        Self::set_state(this, Self::NORMAL);
        NodeBase_Node::set_parameter(this as *mut NodeBase_Node, std::ptr::null_mut::<rt::c_void>());
        p
    }

    #[inline]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        *(*this).base.data_.parameter() = label as *mut rt::c_void;
    }

    #[inline]
    pub unsafe fn CollectPhantomCallbackData(this: *mut Self, pending_phantom_callbacks: *mut vector_4606) {
        let mut embedder_fields: [*mut rt::c_void; kEmbedderFieldsInWeakCallback as usize] =
            [std::ptr::null_mut::<rt::c_void>(), std::ptr::null_mut::<rt::c_void>()];
        if Self::weakness_type(this) == weakness_type::kCallbackWithTwoEmbedderFields
            && IsJSObject(NodeBase_Node::object(this as *const NodeBase_Node))
        {
            ExtractInternalFields(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                    NodeBase_Node::object(this as *const NodeBase_Node),
                    SourceLocation::CurrentIfDebug(),
                ),
                &raw mut embedder_fields as *mut *mut rt::c_void,
                kEmbedderFieldsInWeakCallback,
            );
        }
        // Zap with something dangerous.
        NodeBase_Node::location(this as *mut NodeBase_Node).store(Tagged_Object::new_usize(0xCA11));
        vector_4606::__Cr_push_back_T_6da8b(
            pending_phantom_callbacks,
            &mut __Cr_make_pair_T_T_525_01d95::<*mut Self, GlobalHandles_PendingPhantomCallback>(
                this,
                &mut GlobalHandles_PendingPhantomCallback::new(
                    (*this).weak_callback_,
                    NodeBase_Node::parameter(this as *const NodeBase_Node),
                    &raw mut embedder_fields as *mut *mut rt::c_void,
                ),
            ),
        );
        Self::set_state(this, Self::NEAR_DEATH);
    }

    #[inline]
    pub unsafe fn ResetPhantomHandle(this: *mut Self) {
        let handle = NodeBase_Node::parameter(this as *const NodeBase_Node) as *mut *mut usize;
        *handle = std::ptr::null_mut::<usize>();
        GlobalHandles_NodeSpace_Node::Release(this);
    }

    #[inline]
    pub unsafe fn MarkAsFree(this: *mut Self) { Self::set_state(this, Self::FREE); }

    #[inline]
    pub unsafe fn MarkAsUsed(this: *mut Self) { Self::set_state(this, Self::NORMAL); }

    #[inline]
    pub unsafe fn global_handles(this: *mut Self) -> *mut GlobalHandles {
        GlobalHandles_NodeBlock_Node::global_handles(GlobalHandles_NodeBlock_Node::From(this))
    }

    /// Fields that are not used for managing node memory.
    #[inline]
    pub unsafe fn ClearImplFields(this: *mut Self) { (*this).weak_callback_ = None; }
}

impl GlobalHandles {
    pub unsafe fn TotalSize(this: *const Self) -> usize {
        GlobalHandles_NodeSpace_Node::TotalSize((*this).regular_nodes_.op_arrow())
    }

    pub unsafe fn UsedSize(this: *const Self) -> usize {
        GlobalHandles_NodeSpace_Node::handles_count((*this).regular_nodes_.op_arrow())
            .wrapping_mul(size_of::<GlobalHandles_Node>())
    }

    /// Number of global handles.
    pub unsafe fn handles_count(this: *const Self) -> usize {
        GlobalHandles_NodeSpace_Node::handles_count((*this).regular_nodes_.op_arrow())
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).regular_nodes_ =
            make_unique_T_712::<GlobalHandles_NodeSpace_Node>(GlobalHandles_NodeSpace_Node::new(this));
        (*this).young_nodes_ = __Cr_vector_Node_ptr_44cc6::new();
        (*this).pending_phantom_callbacks_ = vector_4606::new();
        (*this).second_pass_callbacks_ = vector_PendingPhantomCallback::new();
        (*this).second_pass_callbacks_task_posted_ = false;
        (*this).last_gc_custom_callbacks_ = 0;
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_PendingPhantomCallback::__Cr_dtor_6810b(&raw mut (*this).second_pass_callbacks_);
        vector_4606::__Cr_dtor_6810b(&raw mut (*this).pending_phantom_callbacks_);
        __Cr_vector_Node_ptr_44cc6::__Cr_dtor_6810b(&raw mut (*this).young_nodes_);
        unique_ptr_NodeSpace_Node::__Cr_dtor_fd4d2(&raw mut (*this).regular_nodes_);
    }
}

pub unsafe fn NeedsTrackingInYoungNodes_Node(value: Tagged_Object, node: *mut GlobalHandles_Node) -> bool {
    HeapLayout::InYoungGeneration(value) && !GlobalHandles_Node::is_in_young_list(node)
}

impl GlobalHandles {
    /// Creates a new global handle that is alive until Destroy is called.
    pub unsafe fn Create_Tagged_Object(this: *mut Self, value: Tagged_Object) -> Handle<Object> {
        let node = GlobalHandles_NodeSpace_Node::Allocate((*this).regular_nodes_.op_arrow());
        if NeedsTrackingInYoungNodes_Node(value, node) {
            __Cr_vector_Node_ptr_44cc6::__Cr_push_back_T_7444b(&raw mut (*this).young_nodes_, node);
            GlobalHandles_Node::set_in_young_list(node, true);
        }
        NodeBase_Node::Publish(node as *mut NodeBase_Node, value)
    }

    pub unsafe fn Create(this: *mut Self, value: usize) -> Handle<Object> {
        Self::Create_Tagged_Object(this, Tagged_Object::new_usize(value))
    }

    pub unsafe fn CopyGlobal(location: *mut usize) -> Handle<Object> {
        let global_handles = GlobalHandles_Node::global_handles(NodeBase_Node::FromLocation(location));
        Self::Create(global_handles, *location)
    }

    //
    // API for regular handles.
    //

    pub unsafe fn MoveGlobal(from: *mut *mut usize, to: *mut *mut usize) {
        let node = NodeBase_Node::FromLocation(*from);
        if GlobalHandles_Node::IsWeak(node) && GlobalHandles_Node::IsPhantomResetHandle(node) {
            NodeBase_Node::set_parameter(node as *mut NodeBase_Node, to as *mut rt::c_void);
        }
        // Strong handles do not require fixups.
    }

    pub unsafe fn Destroy(location: *mut usize) {
        if !location.is_null() {
            GlobalHandles_NodeSpace_Node::Release(NodeBase_Node::FromLocation(location));
        }
    }

    /// Make the global handle weak and set the callback parameter for the
    /// handle.  When the garbage collector recognizes that only weak global
    /// handles point to an object the callback function is invoked (for each
    /// handle) with the handle and corresponding parameter as arguments.  By
    /// default the handle still contains a pointer to the object that is being
    /// collected.  For this reason the object is not collected until the next
    /// GC.  For a phantom weak handle the handle is cleared (set to a Smi)
    /// before the callback is invoked, but the handle can still be identified
    /// in the callback by using the location() of the handle.
    pub unsafe fn MakeWeak_usize_ptr(
        location: *mut usize,
        parameter: *mut rt::c_void,
        phantom_callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        GlobalHandles_Node::MakeWeak_void_ptr(
            NodeBase_Node::FromLocation(location),
            parameter,
            phantom_callback,
            type_,
        );
    }

    pub unsafe fn MakeWeak(location_addr: *mut *mut usize) {
        GlobalHandles_Node::MakeWeak(NodeBase_Node::FromLocation(*location_addr), location_addr);
    }

    /// Clear the weakness of a global handle.
    pub unsafe fn ClearWeakness(location: *mut usize) -> *mut rt::c_void {
        GlobalHandles_Node::ClearWeakness(NodeBase_Node::FromLocation(location))
    }

    pub unsafe fn AnnotateStrongRetainer(location: *mut usize, label: *const i8) {
        GlobalHandles_Node::AnnotateStrongRetainer(NodeBase_Node::FromLocation(location), label);
    }

    /// Tells whether global handle is weak.
    pub unsafe fn IsWeak(location: *mut usize) -> bool {
        GlobalHandles_Node::IsWeak(NodeBase_Node::FromLocation(location))
    }

    /// Clears a weak `node` for which `should_reset_node()` returns true.
    ///
    /// Returns false if a node is weak and alive which requires further
    /// processing, and true in all other cases (e.g. also strong nodes).
    #[inline(always)]
    pub unsafe fn ResetWeakNodeIfDead(
        this: *mut Self,
        node: *mut GlobalHandles_Node,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) -> bool {
        if !rt::known(should_reset_handle)(
            Isolate::heap(Self::isolate(this)),
            rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
        ) {
            return false;
        }
        match GlobalHandles_Node::weakness_type(node) {
            weakness_type::kNoCallback => {
                GlobalHandles_Node::ResetPhantomHandle(node);
            }
            weakness_type::kCallback | weakness_type::kCallbackWithTwoEmbedderFields => {
                GlobalHandles_Node::CollectPhantomCallbackData(node, &raw mut (*this).pending_phantom_callbacks_);
            }
            _ => {}
        }
        true
    }

    /// Marks handles that are phantom or have callbacks based on the predicate
    /// |should_reset_handle| as pending.
    pub unsafe fn IterateWeakRootsForPhantomHandles(
        this: *mut Self,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        let range_1 = (*this).regular_nodes_.op_deref();
        let mut begin_1 = GlobalHandles_NodeSpace_Node::begin(range_1);
        let end_1 = GlobalHandles_NodeSpace_Node::end(range_1);
        while begin_1.op_ne(end_1) {
            let node = GlobalHandles_NodeIterator_NodeBlock_Node::op_deref(&raw mut begin_1);
            if GlobalHandles_Node::IsWeakRetainer(node) {
                Self::ResetWeakNodeIfDead(this, node, should_reset_handle);
            }
            GlobalHandles_NodeIterator_NodeBlock_Node::op_inc(&raw mut begin_1);
        }
    }

    //  Note: The following *Young* methods are used for the Scavenger to
    //  identify and process handles in the young generation. The set of young
    //  handles is complete but the methods may encounter handles that are
    //  already in old space.

    /// Iterates over strong and dependent handles. See the note above.
    pub unsafe fn IterateYoungStrongAndDependentRoots(this: *mut Self, v: *mut RootVisitor) {
        for node in rt::values(
            __Cr_vector_Node_ptr_44cc6::begin(&raw mut (*this).young_nodes_).__i_,
            __Cr_vector_Node_ptr_44cc6::end(&raw mut (*this).young_nodes_).__i_,
        ) {
            if GlobalHandles_Node::IsStrongRetainer(node) {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    v,
                    root::kGlobalHandles,
                    GlobalHandles_Node::label(node),
                    rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
                );
            }
        }
    }

    /// Processes all young weak objects:
    /// - Weak objects for which `should_reset_handle()` returns true are reset;
    /// - Others are passed to `v` iff `v` is not null.
    pub unsafe fn ProcessWeakYoungObjects(
        this: *mut Self,
        v: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        for node in rt::values(
            __Cr_vector_Node_ptr_44cc6::begin(&raw mut (*this).young_nodes_).__i_,
            __Cr_vector_Node_ptr_44cc6::end(&raw mut (*this).young_nodes_).__i_,
        ) {
            if GlobalHandles_Node::IsWeakRetainer(node) && !Self::ResetWeakNodeIfDead(this, node, should_reset_handle) {
                // Node is weak and alive, so it should be passed onto the visitor if
                // present.
                if !v.is_null() {
                    ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                        v,
                        root::kGlobalHandles,
                        GlobalHandles_Node::label(node),
                        rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
                    );
                }
            }
        }
    }

    pub unsafe fn InvokeSecondPassPhantomCallbacks(this: *mut Self) {
        if vector_PendingPhantomCallback::empty(&raw const (*this).second_pass_callbacks_) {
            return;
        }
        // The callbacks may allocate, which in turn may lead to another GC run. If we
        // are already processing the callbacks, we do not want to start over from
        // within the inner GC. Newly added callbacks will always be run by the
        // outermost GC run only.
        rt::local!(scope, GCCallbacksScope);
        GCCallbacksScope::ctor(scope, Isolate::heap(Self::isolate(this)));
        let _scope = rt::guard(scope);
        if GCCallbacksScope::CheckReenter(scope) {
            Heap::CallGCPrologueCallbacks(
                Isolate::heap(Self::isolate(this)),
                kGCTypeProcessWeakCallbacks,
                kNoGCCallbackFlags,
                GCTracer_Scope::HEAP_EXTERNAL_PROLOGUE,
            );
            {
                let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer(Isolate::heap((*this).isolate_)),
                    GCTracer_Scope::HEAP_EXTERNAL_SECOND_PASS_CALLBACKS,
                    thread_kind::kMain,
                ));
                while !vector_PendingPhantomCallback::empty(&raw const (*this).second_pass_callbacks_) {
                    let mut callback = *vector_PendingPhantomCallback::back(&raw mut (*this).second_pass_callbacks_);
                    vector_PendingPhantomCallback::__Cr_pop_back_a6347(&raw mut (*this).second_pass_callbacks_);
                    GlobalHandles_PendingPhantomCallback::Invoke(
                        &raw mut callback,
                        Self::isolate(this),
                        GlobalHandles_PendingPhantomCallback::kSecondPass,
                    );
                }
            }
            Heap::CallGCEpilogueCallbacks(
                Isolate::heap(Self::isolate(this)),
                kGCTypeProcessWeakCallbacks,
                kNoGCCallbackFlags,
                GCTracer_Scope::HEAP_EXTERNAL_EPILOGUE,
            );
        }
    }
}

pub unsafe fn UpdateListOfYoungNodesImpl_Node(isolate: *mut Isolate, node_list: *mut __Cr_vector_Node_ptr_44cc6) {
    let mut last: usize = 0;
    for node in
        rt::values(__Cr_vector_Node_ptr_44cc6::begin(node_list).__i_, __Cr_vector_Node_ptr_44cc6::end(node_list).__i_)
    {
        if GlobalHandles_Node::IsInUse(node) && GlobalHandles_Node::state(node) != GlobalHandles_Node::NEAR_DEATH {
            if HeapLayout::InYoungGeneration(NodeBase_Node::object(node as *const NodeBase_Node)) {
                let v_1 = last;
                last = v_1.wrapping_add(1);
                *__Cr_vector_Node_ptr_44cc6::op_index(node_list, v_1) = node;
                Heap::IncrementNodesCopiedInNewSpace(Isolate::heap(isolate));
            } else {
                GlobalHandles_Node::set_in_young_list(node, false);
                Heap::IncrementNodesPromoted(Isolate::heap(isolate));
            }
        } else {
            GlobalHandles_Node::set_in_young_list(node, false);
            Heap::IncrementNodesDiedInNewSpace(Isolate::heap(isolate), 1);
        }
    }
    __Cr_vector_Node_ptr_44cc6::__Cr_resize_usize_7584b(node_list, last);
    __Cr_vector_Node_ptr_44cc6::shrink_to_fit(node_list);
}

pub unsafe fn ClearListOfYoungNodesImpl_Node(isolate: *mut Isolate, node_list: *mut __Cr_vector_Node_ptr_44cc6) {
    for node in
        rt::values(__Cr_vector_Node_ptr_44cc6::begin(node_list).__i_, __Cr_vector_Node_ptr_44cc6::end(node_list).__i_)
    {
        GlobalHandles_Node::set_in_young_list(node, false);
    }
    Heap::IncrementNodesDiedInNewSpace(Isolate::heap(isolate), __Cr_vector_Node_ptr_44cc6::size(node_list) as i32);
    __Cr_vector_Node_ptr_44cc6::__Cr_clear_b473f(node_list);
    __Cr_vector_Node_ptr_44cc6::shrink_to_fit(node_list);
}

impl GlobalHandles {
    /// Updates the list of young nodes that is maintained separately.
    pub unsafe fn UpdateListOfYoungNodes(this: *mut Self) {
        UpdateListOfYoungNodesImpl_Node((*this).isolate_, &raw mut (*this).young_nodes_);
    }

    /// Clears the list of young nodes, assuming that the young generation is
    /// empty.
    pub unsafe fn ClearListOfYoungNodes(this: *mut Self) {
        ClearListOfYoungNodesImpl_Node((*this).isolate_, &raw mut (*this).young_nodes_);
    }

    pub unsafe fn InvokeFirstPassWeakCallbacks(this: *mut Self) -> usize {
        (*this).last_gc_custom_callbacks_ = 0;
        if vector_4606::empty(&raw const (*this).pending_phantom_callbacks_) {
            return 0;
        }
        let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer(Isolate::heap(Self::isolate(this))),
            GCTracer_Scope::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES,
            thread_kind::kMain,
        ));
        let mut freed_nodes: usize = 0;
        let mut pending_phantom_callbacks = vector_4606::new();
        let _pending_phantom_callbacks = rt::guard(&raw mut pending_phantom_callbacks);
        vector_4606::swap(&raw mut pending_phantom_callbacks, &raw mut (*this).pending_phantom_callbacks_);
        // The initial pass callbacks must simply clear the nodes.
        for pair in rt::each(
            vector_4606::begin(&raw mut pending_phantom_callbacks).__i_,
            vector_4606::end(&raw mut pending_phantom_callbacks).__i_,
        ) {
            let node = (*pair).first;
            GlobalHandles_PendingPhantomCallback::Invoke(
                &raw mut (*pair).second,
                Self::isolate(this),
                GlobalHandles_PendingPhantomCallback::kFirstPass,
            );
            // Transition to second pass. It is required that the first pass callback
            // resets the handle using |v8::PersistentBase::Reset|. Also see comments
            // on |v8::WeakCallbackInfo|.
            rt::check!(
                GlobalHandles_Node::FREE == GlobalHandles_Node::state(node),
                V8_Fatal,
                c"Handle not reset in first callback. See comments on |v8::WeakCallbackInfo|."
            );
            if GlobalHandles_PendingPhantomCallback::callback(&raw const (*pair).second).is_some() {
                vector_PendingPhantomCallback::__Cr_push_back_T_e0fab(
                    &raw mut (*this).second_pass_callbacks_,
                    &raw const (*pair).second,
                );
            }
            freed_nodes = freed_nodes.wrapping_add(1);
        }
        (*this).last_gc_custom_callbacks_ = freed_nodes;
        0
    }
}

impl GlobalHandles_PendingPhantomCallback {
    pub unsafe fn Invoke(
        this: *mut Self,
        isolate: *mut Isolate,
        type_: GlobalHandles_PendingPhantomCallback_InvocationType,
    ) {
        let mut callback_addr: *mut Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)> =
            std::ptr::null_mut::<Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>>();
        if type_ == Self::kFirstPass {
            callback_addr = &raw mut (*this).callback_;
        }
        let data = WeakCallbackInfo::<(), rt::c_void>::new(
            isolate as *mut crate::include::v8_isolate::Isolate,
            (*this).parameter_,
            &raw mut (*this).embedder_fields_ as *mut *mut rt::c_void,
            callback_addr,
        );
        let callback = (*this).callback_;
        (*this).callback_ = None;
        rt::known(callback)(&raw const data);
    }
}

impl GlobalHandles {
    /// Schedule or invoke second pass weak callbacks.
    pub unsafe fn PostGarbageCollectionProcessing(this: *mut Self, gc_callback_flags: GCCallbackFlags) {
        // Process weak global handle callbacks. This must be done after the
        // GC is completely done, because the callbacks may invoke arbitrary
        // API functions.
        if vector_PendingPhantomCallback::empty(&raw const (*this).second_pass_callbacks_) {
            return;
        }
        let synchronous_second_pass = Isolate::MemorySaverModeEnabled((*this).isolate_)
            || (*v8_flags.p()).predictable.to_bool()
            || Heap::IsTearingDown(Isolate::heap((*this).isolate_))
            || (gc_callback_flags
                & (kGCCallbackFlagForced
                    | kGCCallbackFlagCollectAllAvailableGarbage
                    | kGCCallbackFlagSynchronousPhantomCallbackProcessing))
                != 0;
        if synchronous_second_pass {
            Self::InvokeSecondPassPhantomCallbacks(this);
            return;
        }
        if !(*this).second_pass_callbacks_task_posted_ {
            (*this).second_pass_callbacks_task_posted_ = true;
            {
                rt::temp!(t_2, shared_ptr<TaskRunner, *mut TaskRunner>);
                rt::temp!(t_1, __Cr_function_fn_d0930);
                rt::temp!(t_3, unique_ptr_CancelableTask);
                *t_2.p() = Platform::GetForegroundTaskRunner(
                    V8::GetCurrentPlatform(),
                    Self::isolate(this) as *mut crate::include::v8_isolate::Isolate,
                );
                TaskRunner::PostTask(
                    (*t_2.live()).op_arrow(),
                    __Cr_unique_ptr_Task_abff1::new_CancelableTask_9def({
                        *t_3.p() = MakeCancelableTask(Self::isolate(this), {
                            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_1adce(
                                t_1.p(),
                                GlobalHandles_PostGarbageCollectionProcessing_Lambda { this_: this },
                            );
                            t_1.live()
                        });
                        t_3.live()
                    }),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17471.p() }),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles_PostGarbageCollectionProcessing_Lambda {
    pub this_: *mut GlobalHandles,
}

impl GlobalHandles_PostGarbageCollectionProcessing_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        (*(*this).this_).second_pass_callbacks_task_posted_ = false;
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, GlobalHandles::isolate((*this).this_));
        let _no_js = rt::guard(no_js);
        rt::local!(no_js_object_modification, DisallowJSObjectModification);
        DisallowJSObjectModification::ctor_Isolate_ptr(
            no_js_object_modification,
            GlobalHandles::isolate((*this).this_),
        );
        let _no_js_object_modification = rt::guard(no_js_object_modification);
        GlobalHandles::InvokeSecondPassPhantomCallbacks((*this).this_);
    }
}

impl GlobalHandles {
    pub unsafe fn IterateStrongRoots(this: *mut Self, v: *mut RootVisitor) {
        let range_1 = (*this).regular_nodes_.op_deref();
        let mut begin_1 = GlobalHandles_NodeSpace_Node::begin(range_1);
        let end_1 = GlobalHandles_NodeSpace_Node::end(range_1);
        while begin_1.op_ne(end_1) {
            let node = GlobalHandles_NodeIterator_NodeBlock_Node::op_deref(&raw mut begin_1);
            if GlobalHandles_Node::IsStrongRetainer(node) {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    v,
                    root::kGlobalHandles,
                    GlobalHandles_Node::label(node),
                    rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
                );
            }
            GlobalHandles_NodeIterator_NodeBlock_Node::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateWeakRoots(this: *mut Self, v: *mut RootVisitor) {
        let range_1 = (*this).regular_nodes_.op_deref();
        let mut begin_1 = GlobalHandles_NodeSpace_Node::begin(range_1);
        let end_1 = GlobalHandles_NodeSpace_Node::end(range_1);
        while begin_1.op_ne(end_1) {
            let node = GlobalHandles_NodeIterator_NodeBlock_Node::op_deref(&raw mut begin_1);
            if GlobalHandles_Node::IsWeak(node) {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    v,
                    root::kGlobalHandles,
                    GlobalHandles_Node::label(node),
                    rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
                );
            }
            GlobalHandles_NodeIterator_NodeBlock_Node::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateAllRoots(this: *mut Self, v: *mut RootVisitor) {
        let range_1 = (*this).regular_nodes_.op_deref();
        let mut begin_1 = GlobalHandles_NodeSpace_Node::begin(range_1);
        let end_1 = GlobalHandles_NodeSpace_Node::end(range_1);
        while begin_1.op_ne(end_1) {
            let node = GlobalHandles_NodeIterator_NodeBlock_Node::op_deref(&raw mut begin_1);
            if GlobalHandles_Node::IsWeakOrStrongRetainer(node) {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    v,
                    root::kGlobalHandles,
                    GlobalHandles_Node::label(node),
                    rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
                );
            }
            GlobalHandles_NodeIterator_NodeBlock_Node::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn IterateAllYoungRoots(this: *mut Self, v: *mut RootVisitor) {
        for node in rt::values(
            __Cr_vector_Node_ptr_44cc6::begin(&raw mut (*this).young_nodes_).__i_,
            __Cr_vector_Node_ptr_44cc6::end(&raw mut (*this).young_nodes_).__i_,
        ) {
            if GlobalHandles_Node::IsWeakOrStrongRetainer(node) {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    v,
                    root::kGlobalHandles,
                    GlobalHandles_Node::label(node),
                    rt::same_bytes(NodeBase_Node::location(node as *mut NodeBase_Node)),
                );
            }
        }
    }

    pub unsafe fn ApplyPersistentHandleVisitor(
        this: *mut Self,
        visitor: *mut PersistentHandleVisitor,
        node: *mut GlobalHandles_Node,
    ) {
        let mut value = NodeBase_Node::handle(node as *mut NodeBase_Node).base.location();
        ((**(visitor as *const *const PersistentHandleVisitor_vtable)).VisitPersistentHandle)(
            visitor,
            &raw mut value as *mut Persistent<Value>,
            NodeBase_Node::wrapper_class_id(node as *const NodeBase_Node),
        );
    }

    pub unsafe fn IterateAllRootsForTesting(this: *mut Self, visitor: *mut PersistentHandleVisitor) {
        let range_1 = (*this).regular_nodes_.op_deref();
        let mut begin_1 = GlobalHandles_NodeSpace_Node::begin(range_1);
        let end_1 = GlobalHandles_NodeSpace_Node::end(range_1);
        while begin_1.op_ne(end_1) {
            let node = GlobalHandles_NodeIterator_NodeBlock_Node::op_deref(&raw mut begin_1);
            if GlobalHandles_Node::IsWeakOrStrongRetainer(node) {
                Self::ApplyPersistentHandleVisitor(this, visitor, node);
            }
            GlobalHandles_NodeIterator_NodeBlock_Node::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn RecordStats(this: *mut Self, stats: *mut HeapStats) {
        (*stats).global_handle_count = 0;
        (*stats).weak_global_handle_count = 0;
        (*stats).pending_global_handle_count = 0;
        (*stats).near_death_global_handle_count = 0;
        (*stats).free_global_handle_count = 0;
        let range_1 = (*this).regular_nodes_.op_deref();
        let mut begin_1 = GlobalHandles_NodeSpace_Node::begin(range_1);
        let end_1 = GlobalHandles_NodeSpace_Node::end(range_1);
        while begin_1.op_ne(end_1) {
            let node = GlobalHandles_NodeIterator_NodeBlock_Node::op_deref(&raw mut begin_1);
            (*stats).global_handle_count = (*stats).global_handle_count.wrapping_add(1);
            if GlobalHandles_Node::state(node) == GlobalHandles_Node::WEAK {
                (*stats).weak_global_handle_count = (*stats).weak_global_handle_count.wrapping_add(1);
            } else if GlobalHandles_Node::state(node) == GlobalHandles_Node::NEAR_DEATH {
                (*stats).near_death_global_handle_count = (*stats).near_death_global_handle_count.wrapping_add(1);
            } else if GlobalHandles_Node::state(node) == GlobalHandles_Node::FREE {
                (*stats).free_global_handle_count = (*stats).free_global_handle_count.wrapping_add(1);
            }
            GlobalHandles_NodeIterator_NodeBlock_Node::op_inc(&raw mut begin_1);
        }
    }
}

impl EternalHandles {
    pub unsafe fn dtor(this: *mut Self) {
        for block in rt::values(
            vector_usize_ptr::begin(&raw mut (*this).blocks_).__i_,
            vector_usize_ptr::end(&raw mut (*this).blocks_).__i_,
        ) {
            if !block.is_null() {
                rt::operator_delete(block as *mut rt::c_void);
            }
        }
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).young_node_indices_);
        vector_usize_ptr::__Cr_dtor_6810b(&raw mut (*this).blocks_);
    }

    /// Iterates over all handles.
    pub unsafe fn IterateAllRoots(this: *mut Self, visitor: *mut RootVisitor) {
        let mut limit = (*this).size_;
        for block in rt::values(
            vector_usize_ptr::begin(&raw mut (*this).blocks_).__i_,
            vector_usize_ptr::end(&raw mut (*this).blocks_).__i_,
        ) {
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kEternalHandles,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block.offset(limit.min(Self::kSize) as isize))),
            );
            limit = limit.wrapping_sub(Self::kSize);
        }
    }

    /// Iterates over all handles which might be in the young generation.
    pub unsafe fn IterateYoungRoots(this: *mut Self, visitor: *mut RootVisitor) {
        for index in rt::values(
            vector_i32::begin(&raw mut (*this).young_node_indices_).__i_,
            vector_i32::end(&raw mut (*this).young_node_indices_).__i_,
        ) {
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(
                visitor,
                root::kEternalHandles,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(Self::GetLocation(this, index))),
            );
        }
    }

    /// Rebuilds new space list.
    pub unsafe fn PostGarbageCollectionProcessing(this: *mut Self) {
        let mut last: usize = 0;
        for index in rt::values(
            vector_i32::begin(&raw mut (*this).young_node_indices_).__i_,
            vector_i32::end(&raw mut (*this).young_node_indices_).__i_,
        ) {
            if HeapLayout::InYoungGeneration(Tagged_Object::new_usize(*Self::GetLocation(this, index))) {
                let v_1 = last;
                last = v_1.wrapping_add(1);
                *vector_i32::op_index(&raw mut (*this).young_node_indices_, v_1) = index;
            }
        }
        vector_i32::__Cr_resize_usize_f75e0(&raw mut (*this).young_node_indices_, last);
    }

    pub unsafe fn Create(this: *mut Self, isolate: *mut Isolate, object: Tagged_Object, index: *mut i32) {
        if object.base.op_eq::<1>(Tagged_Object::new().base) {
            return;
        }
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        let block = (*this).size_.wrapping_shr(Self::kShift as u32);
        let offset = (*this).size_ & Self::kMask;
        // Need to resize.
        if offset == 0 {
            let next_block = rt::operator_new(size_of::<[usize; 256]>()) as *mut usize;
            MemsetPointer(FullObjectSlot::new_usize_ptr(next_block), the_hole, Self::kSize as usize);
            vector_usize_ptr::__Cr_push_back_T_7444b(&raw mut (*this).blocks_, next_block);
        }
        *(*vector_usize_ptr::op_index(&raw mut (*this).blocks_, block as usize)).offset(offset as isize) =
            object.base.ptr();
        if HeapLayout::InYoungGeneration(object) {
            vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).young_node_indices_, (*this).size_);
        }
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        *index = v_2;
    }
}

/// Global handles hold handles that are independent of stack-state and can have
/// callbacks and finalizers attached to them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles {
    pub isolate_: *mut Isolate,
    pub regular_nodes_: unique_ptr_NodeSpace_Node,
    /// Contains all nodes holding young objects. Note: when the list
    /// is accessed, some of the objects may have been promoted already.
    pub young_nodes_: __Cr_vector_Node_ptr_44cc6,
    pub pending_phantom_callbacks_: vector_4606,
    pub second_pass_callbacks_: vector_PendingPhantomCallback,
    pub second_pass_callbacks_task_posted_: bool,
    pub last_gc_custom_callbacks_: usize,
}

impl GlobalHandles {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn HasYoung(this: *const Self) -> bool {
        !__Cr_vector_Node_ptr_44cc6::empty(&raw const (*this).young_nodes_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandles_PendingPhantomCallback {
    pub callback_: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
    pub parameter_: *mut rt::c_void,
    pub embedder_fields_: [*mut rt::c_void; kEmbedderFieldsInWeakCallback as usize],
}

pub type GlobalHandles_PendingPhantomCallback_InvocationType = u32;
impl GlobalHandles_PendingPhantomCallback {
    pub const kFirstPass: GlobalHandles_PendingPhantomCallback_InvocationType = 0;
    pub const kSecondPass: GlobalHandles_PendingPhantomCallback_InvocationType = 1;

    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        parameter: *mut rt::c_void,
        embedder_fields: *mut *mut rt::c_void,
    ) -> Self {
        let mut this =
            Self { callback_: callback, parameter_: parameter, embedder_fields_: rt::room!([*mut rt::c_void; 2]) };
        for i in 0..kEmbedderFieldsInWeakCallback {
            *(&raw mut this.embedder_fields_ as *mut *mut rt::c_void).offset(i as isize) =
                *embedder_fields.offset(i as isize);
        }
        this
    }

    #[inline]
    pub unsafe fn callback(this: *const Self) -> Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)> {
        (*this).callback_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EternalHandles {
    pub size_: i32,
    pub blocks_: vector_usize_ptr,
    pub young_node_indices_: vector_i32,
}

impl EternalHandles {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { size_: 0, blocks_: vector_usize_ptr::new(), young_node_indices_: vector_i32::new() }
    }

    /// Grab the handle for an existing EternalHandle.
    #[inline]
    pub unsafe fn Get(this: *mut Self, index: i32) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(Self::GetLocation(this, index))
    }

    #[inline]
    pub unsafe fn handles_count(this: *const Self) -> usize { (*this).size_ as usize }

    pub const kShift: i32 = 8;

    pub const kSize: i32 = 1 << Self::kShift;

    pub const kMask: i32 = 0xff;

    /// Gets the slot for an index. This returns an Address* rather than an
    /// ObjectSlot in order to avoid #including slots.h in this header file.
    #[inline]
    pub unsafe fn GetLocation(this: *mut Self, index: i32) -> *mut usize {
        (*vector_usize_ptr::op_index(&raw mut (*this).blocks_, index.wrapping_shr(Self::kShift as u32) as usize))
            .offset((index & Self::kMask) as isize)
    }
}

/// A vector of global Handles which automatically manages the backing of those
/// Handles as a vector of strong-rooted addresses. Handles returned by the
/// vector are valid as long as they are present in the vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleVector<T> {
    pub locations_: __Cr_vector_e8887<usize, StrongRootAllocator_usize>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleVector_Iterator_<T> {
    pub it_: __wrap_iter<*mut usize>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GlobalHandleVector_Iterator_<T> {
    #[inline]
    pub unsafe fn new(it: __wrap_iter<*mut usize>) -> Self { Self { it_: it, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut (*this).it_);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Handle<T> { Handle::<T>::new_usize_ptr((*this).it_.op_deref()) }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, that: Self) -> bool { !__Cr_op_eq_T_T_bc68b::<usize>((*this).it_, that.it_) }
}

/// A circular queue of global Handles which automatically manages the backing of
/// those Handles as a queue of strong-rooted addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandleCircularQueue_HeapObject {
    pub locations_: base_GrowingCircularQueue_a8fd5<usize, StrongRootAllocator_usize>,
}
