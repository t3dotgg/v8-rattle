// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::MakeGarbageCollectedTraitInternal;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::internal::gc_info::{
    GCInfoTrait_GCedWithMixin, GCInfoTrait_Holder, GCInfoTrait_LargeObject, GCInfoTrait_TinyObject,
    GCInfoTrait_TreeNode,
};
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_TreeNode_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeObject_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_TinyObject_void_8_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_TreeNode_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_TreeNode::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_GCedWithMixin::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Holder::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LargeObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_TinyObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_TinyObject::Index())
    }
}

// *
// Base trait that provides utilities for advancers users that have custom
// allocation needs (e.g., overriding size). It's expected that users override
// MakeGarbageCollectedTrait (see below) and inherit from
// MakeGarbageCollectedTraitBase and make use of the low-level primitives
// offered to allocate and construct an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_TreeNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Holder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_TinyObject {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_TreeNode {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_TreeNode_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMixin {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Holder {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_TinyObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_TinyObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_TreeNode {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMixin {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Holder {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LargeObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_TinyObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

// *
// Default trait class that specifies how to construct an object of type T.
// Advanced users may override how an object is constructed using the utilities
// that are provided through MakeGarbageCollectedTraitBase.
//
// Any trait overriding construction must
// - allocate through `MakeGarbageCollectedTraitBase<T>::Allocate`;
// - mark the object as fully constructed using
//  `MakeGarbageCollectedTraitBase<T>::MarkObjectAsFullyConstructed`;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_TreeNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Holder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_TinyObject {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_TreeNode {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut TreeNode {
        let memory = MakeGarbageCollectedTraitBase_TreeNode::Allocate(handle, size_of::<TreeNode>());
        let object: *mut TreeNode = rt::new_at(memory as *mut TreeNode, TreeNode::new());
        MakeGarbageCollectedTraitBase_TreeNode::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithMixin {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase_GCedWithMixin::Allocate(handle, size_of::<GCedWithMixin>());
        let object: *mut GCedWithMixin = rt::new_at(memory as *mut GCedWithMixin, GCedWithMixin::new());
        MakeGarbageCollectedTraitBase_GCedWithMixin::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Holder {
    #[inline]
    pub unsafe fn Call_GCedWithMixin_ptr(handle: *mut AllocationHandle, args: *mut *mut GCedWithMixin) -> *mut Holder {
        let memory = MakeGarbageCollectedTraitBase_Holder::Allocate(handle, size_of::<Holder>());
        let object: *mut Holder = memory as *mut Holder;
        Holder::ctor(object, *args);
        MakeGarbageCollectedTraitBase_Holder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_LargeObject {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut LargeObject {
        let memory = MakeGarbageCollectedTraitBase_LargeObject::Allocate(handle, size_of::<LargeObject>());
        let object: *mut LargeObject = rt::new_at(memory as *mut LargeObject, rt::zeroed!(LargeObject));
        MakeGarbageCollectedTraitBase_LargeObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_TinyObject {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut TinyObject {
        let memory = MakeGarbageCollectedTraitBase_TinyObject::Allocate(handle, size_of::<TinyObject>());
        let object = memory as *mut TinyObject;
        MakeGarbageCollectedTraitBase_TinyObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

// *
// Constructs a managed object of type T where T transitively inherits from
// GarbageCollected.
//
// \param args List of arguments with which an instance of T will be
//  constructed.
// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_TreeNode(handle: *mut AllocationHandle) -> *mut TreeNode {
    let object = MakeGarbageCollectedTrait_TreeNode::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMixin(handle: *mut AllocationHandle) -> *mut GCedWithMixin {
    let object = MakeGarbageCollectedTrait_GCedWithMixin::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Holder_GCedWithMixin_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
) -> *mut Holder {
    let object = MakeGarbageCollectedTrait_Holder::Call_GCedWithMixin_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeObject(handle: *mut AllocationHandle) -> *mut LargeObject {
    let object = MakeGarbageCollectedTrait_LargeObject::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TinyObject(handle: *mut AllocationHandle) -> *mut TinyObject {
    let object = MakeGarbageCollectedTrait_TinyObject::Call(handle);
    object
}
