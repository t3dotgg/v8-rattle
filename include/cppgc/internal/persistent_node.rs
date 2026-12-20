// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/persistent-node.h

use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_maybe::New;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrPersistentNode, allocator};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_714_VALUE, source_location};
use crate::lib::vector::vector;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::logging::fatal_impl;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;

#[cfg(not(feature = "libv8.so"))]
/// PersistentNode represents a variant of two states:
/// 1) traceable node with a back pointer to the Persistent object;
/// 2) freelist entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentNode {
    pub owner: *mut rt::c_void,
    pub trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
}

impl PersistentNode {
    #[inline(always)]
    pub unsafe fn next(&self) -> *mut *mut PersistentNode { &raw const self.owner as *mut *mut PersistentNode }
}

impl PersistentNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { owner: std::ptr::null_mut::<rt::c_void>(), trace: None } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn initialize_as_used_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) {
        (*this).owner = owner;
        (*this).trace = trace;
    }

    #[inline]
    pub unsafe fn initialize_as_free_node(this: *mut Self, next: *mut Self) {
        *(*this).next() = next;
        (*this).trace = None;
    }

    #[inline]
    pub unsafe fn update_owner(this: *mut Self, owner: *mut rt::c_void) { (*this).owner = owner; }

    #[inline]
    pub unsafe fn free_list_next(this: *const Self) -> *mut Self { *(*this).next() }

    #[inline]
    pub unsafe fn trace(this: *const Self, root_visitor: *mut RootVisitor) {
        rt::known((*this).trace)(root_visitor, (*this).owner);
    }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { (*this).trace.is_some() }

    #[inline]
    pub unsafe fn owner(this: *const Self) -> *mut rt::c_void { (*this).owner }
}

rt::forward!(PersistentNode as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionBase {
    pub nodes: vector<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>>,
    pub free_list_head: *mut PersistentNode,
    pub nodes_in_use: usize,
    pub oom_handler: *const FatalOutOfMemoryHandler,
}

impl PersistentRegionBase {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_allocate_node_from_free_list(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        let mut node: *mut PersistentNode = std::ptr::null_mut::<PersistentNode>();
        if !(*this).free_list_head.is_null() {
            node = (*this).free_list_head;
            (*this).free_list_head = PersistentNode::free_list_next((*this).free_list_head);
            PersistentNode::initialize_as_used_node(node, owner, trace);
            (*this).nodes_in_use = (*this).nodes_in_use.wrapping_add(1);
        }
        node
    }

    #[inline]
    pub unsafe fn free_node(this: *mut Self, node: *mut PersistentNode) {
        PersistentNode::initialize_as_free_node(node, (*this).free_list_head);
        (*this).free_list_head = node;
        (*this).nodes_in_use = (*this).nodes_in_use.wrapping_sub(1);
    }
}

/// Variant of PersistentRegionBase that checks whether the allocation and
/// freeing happens only on the thread that created the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegion {
    pub base: PersistentRegionBase,
    pub heap: *const HeapBase,
}

impl PersistentRegion {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, heap: *const HeapBase, oom_handler: *const FatalOutOfMemoryHandler) {
        PersistentRegionBase::construct(this as *mut PersistentRegionBase, oom_handler);
        (*this).heap = heap;
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PersistentRegionBase::destroy(this as *mut PersistentRegionBase); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn allocate_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        let node =
            PersistentRegionBase::try_allocate_node_from_free_list(this as *mut PersistentRegionBase, owner, trace);
        if !node.is_null() {
            return node;
        }
        // Slow path allocation allows for checking thread correspondence.
        if !Self::is_creation_thread(this) {
            fatal_impl(
                c"IsCreationThread()".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_714_VALUE.p() }),
            );
        }
        PersistentRegionBase::refill_free_list_and_allocate_node(this as *mut PersistentRegionBase, owner, trace)
    }

    #[inline(always)]
    pub unsafe fn free_node(this: *mut Self, node: *mut PersistentNode) {
        PersistentRegionBase::free_node(this as *mut PersistentRegionBase, node);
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
    unsafe fn destroy(this: *mut PersistentRegionLock) { PersistentRegionLock::destroy(this) }
}

/// Variant of PersistentRegionBase that checks whether the PersistentRegionLock
/// is locked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentRegion {
    pub base: PersistentRegionBase,
}

impl CrossThreadPersistentRegion {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn allocate_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        PersistentRegionLock::assert_locked();
        let node =
            PersistentRegionBase::try_allocate_node_from_free_list(this as *mut PersistentRegionBase, owner, trace);
        if !node.is_null() {
            return node;
        }
        PersistentRegionBase::refill_free_list_and_allocate_node(this as *mut PersistentRegionBase, owner, trace)
    }

    #[inline(always)]
    pub unsafe fn free_node(this: *mut Self, node: *mut PersistentNode) {
        PersistentRegionLock::assert_locked();
        PersistentRegionBase::free_node(this as *mut PersistentRegionBase, node);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/include/cppgc/internal/persistent_node.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
