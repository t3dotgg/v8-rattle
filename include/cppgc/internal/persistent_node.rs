// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/persistent-node.h

use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::vector_c341;
use crate::lib::source_location::{__Cr_source_location___impl_value_ddb70, source_location};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::logging::FatalImpl;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;

/// PersistentNode represents a variant of two states:
/// 1) traceable node with a back pointer to the Persistent object;
/// 2) freelist entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentNode {
    pub owner_: *mut rt::c_void,
    pub trace_: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
}

impl PersistentNode {
    #[inline(always)]
    pub unsafe fn next_(&self) -> *mut *mut PersistentNode { &raw const self.owner_ as *mut *mut PersistentNode }
}

impl PersistentNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { owner_: std::ptr::null_mut::<rt::c_void>(), trace_: None } }

    #[inline]
    pub unsafe fn InitializeAsUsedNode(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) {
        (*this).owner_ = owner;
        (*this).trace_ = trace;
    }

    #[inline]
    pub unsafe fn InitializeAsFreeNode(this: *mut Self, next: *mut Self) {
        *(*this).next_() = next;
        (*this).trace_ = None;
    }

    #[inline]
    pub unsafe fn UpdateOwner(this: *mut Self, owner: *mut rt::c_void) { (*this).owner_ = owner; }

    #[inline]
    pub unsafe fn FreeListNext(this: *const Self) -> *mut Self { *(*this).next_() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, root_visitor: *mut RootVisitor) {
        rt::known((*this).trace_)(root_visitor, (*this).owner_);
    }

    #[inline]
    pub unsafe fn IsUsed(this: *const Self) -> bool { (*this).trace_.is_some() }

    #[inline]
    pub unsafe fn owner(this: *const Self) -> *mut rt::c_void { (*this).owner_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionBase {
    pub nodes_: vector_c341,
    pub free_list_head_: *mut PersistentNode,
    pub nodes_in_use_: usize,
    pub oom_handler_: *const FatalOutOfMemoryHandler,
}

impl PersistentRegionBase {
    #[inline]
    pub unsafe fn TryAllocateNodeFromFreeList(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        let mut node: *mut PersistentNode = std::ptr::null_mut::<PersistentNode>();
        if !(*this).free_list_head_.is_null() {
            node = (*this).free_list_head_;
            (*this).free_list_head_ = PersistentNode::FreeListNext((*this).free_list_head_);
            PersistentNode::InitializeAsUsedNode(node, owner, trace);
            (*this).nodes_in_use_ = (*this).nodes_in_use_.wrapping_add(1);
        }
        node
    }

    #[inline]
    pub unsafe fn FreeNode(this: *mut Self, node: *mut PersistentNode) {
        PersistentNode::InitializeAsFreeNode(node, (*this).free_list_head_);
        (*this).free_list_head_ = node;
        (*this).nodes_in_use_ = (*this).nodes_in_use_.wrapping_sub(1);
    }
}

/// Variant of PersistentRegionBase that checks whether the allocation and
/// freeing happens only on the thread that created the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegion {
    pub base: PersistentRegionBase,
    pub heap_: *const HeapBase,
}

impl PersistentRegion {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, heap: *const HeapBase, oom_handler: *const FatalOutOfMemoryHandler) {
        PersistentRegionBase::ctor(this as *mut PersistentRegionBase, oom_handler);
        (*this).heap_ = heap;
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PersistentRegionBase::dtor(this as *mut PersistentRegionBase); }

    #[inline(always)]
    pub unsafe fn AllocateNode(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        let node = PersistentRegionBase::TryAllocateNodeFromFreeList(this as *mut PersistentRegionBase, owner, trace);
        if !node.is_null() {
            return node;
        }
        // Slow path allocation allows for checking thread correspondence.
        if !Self::IsCreationThread(this) {
            FatalImpl(
                c"IsCreationThread()".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ddb70.p() }),
            );
        }
        PersistentRegionBase::RefillFreeListAndAllocateNode(this as *mut PersistentRegionBase, owner, trace)
    }

    #[inline(always)]
    pub unsafe fn FreeNode(this: *mut Self, node: *mut PersistentNode) {
        PersistentRegionBase::FreeNode(this as *mut PersistentRegionBase, node);
    }
}

/// CrossThreadPersistent uses PersistentRegionBase but protects it using this
/// lock when needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionLock {
    pub _empty: u8,
}

impl rt::Destroy for PersistentRegionLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentRegionLock) { PersistentRegionLock::dtor(this) }
}

/// Variant of PersistentRegionBase that checks whether the PersistentRegionLock
/// is locked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentRegion {
    pub base: PersistentRegionBase,
}

impl CrossThreadPersistentRegion {
    #[inline(always)]
    pub unsafe fn AllocateNode(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        PersistentRegionLock::AssertLocked();
        let node = PersistentRegionBase::TryAllocateNodeFromFreeList(this as *mut PersistentRegionBase, owner, trace);
        if !node.is_null() {
            return node;
        }
        PersistentRegionBase::RefillFreeListAndAllocateNode(this as *mut PersistentRegionBase, owner, trace)
    }

    #[inline(always)]
    pub unsafe fn FreeNode(this: *mut Self, node: *mut PersistentNode) {
        PersistentRegionLock::AssertLocked();
        PersistentRegionBase::FreeNode(this as *mut PersistentRegionBase, node);
    }
}
