// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/persistent-node.h

use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_maybe::New;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrPersistentNode, allocator};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_414_VALUE, source_location};
use crate::lib::vector::vector;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::logging::fatal_impl;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
/// PersistentNode represents a variant of two states:
/// 1) traceable node with a back pointer to the Persistent object;
/// 2) freelist entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentNode {
    pub owner: Ptr<rt::c_void>,
    pub trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
}

impl PersistentNode {
    #[inline(always)]
    pub unsafe fn next(&self) -> Ptr<Ptr<PersistentNode>> {
        Ptr::new(&raw const self.owner as *mut Ptr<PersistentNode>)
    }
}

impl PersistentNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { owner: Ptr::null(), trace: None } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn initialize_as_used_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) {
        self.m().owner = owner;
        self.m().trace = trace;
    }

    #[inline]
    pub unsafe fn initialize_as_free_node(&self, next: Ptr<Self>) {
        *self.next().m() = next;
        self.m().trace = None;
    }

    #[inline]
    pub unsafe fn update_owner(&self, owner: Ptr<rt::c_void>) { self.m().owner = owner; }

    #[inline]
    pub unsafe fn free_list_next(&self) -> Ptr<Self> { *self.next() }

    #[inline]
    pub unsafe fn trace(&self, root_visitor: Ptr<RootVisitor>) {
        rt::known(self.trace)(root_visitor.raw(), self.owner.raw());
    }

    #[inline]
    pub unsafe fn is_used(&self) -> bool { self.trace.is_some() }

    #[inline]
    pub unsafe fn owner(&self) -> Ptr<rt::c_void> { self.owner }
}

rt::forward!(PersistentNode as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionBase {
    pub nodes: vector<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>>,
    pub free_list_head: Ptr<PersistentNode>,
    pub nodes_in_use: usize,
    pub oom_handler: Ptr<FatalOutOfMemoryHandler>,
}

impl PersistentRegionBase {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_allocate_node_from_free_list(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> Ptr<PersistentNode> {
        let mut node: Ptr<PersistentNode> = Ptr::null();
        if !self.free_list_head.is_null() {
            node = self.free_list_head;
            self.m().free_list_head = self.free_list_head.free_list_next();
            node.initialize_as_used_node(owner, trace);
            self.m().nodes_in_use = self.nodes_in_use.wrapping_add(1);
        }
        node
    }

    #[inline]
    pub unsafe fn free_node(&self, node: Ptr<PersistentNode>) {
        node.initialize_as_free_node(self.free_list_head);
        self.m().free_list_head = node;
        self.m().nodes_in_use = self.nodes_in_use.wrapping_sub(1);
    }
}

/// Variant of PersistentRegionBase that checks whether the allocation and
/// freeing happens only on the thread that created the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegion {
    pub base: PersistentRegionBase,
    pub heap: Ptr<HeapBase>,
}

rt::derives!(PersistentRegion, base: PersistentRegionBase);

impl PersistentRegion {
    #[inline(always)]
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, oom_handler: Ptr<FatalOutOfMemoryHandler>) {
        PersistentRegionBase::construct(self, oom_handler);
        self.m().heap = heap;
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    #[inline]
    pub unsafe fn destroy(&self) { PersistentRegionBase::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn allocate_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> Ptr<PersistentNode> {
        let node = self.try_allocate_node_from_free_list(owner, trace);
        if !node.is_null() {
            return node;
        }
        // Slow path allocation allows for checking thread correspondence.
        if !self.is_creation_thread() {
            fatal_impl(
                c"IsCreationThread()".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_414_VALUE.p() }),
            );
        }
        self.refill_free_list_and_allocate_node(owner, trace)
    }

    #[inline(always)]
    pub unsafe fn free_node(&self, node: Ptr<PersistentNode>) { PersistentRegionBase::free_node(self, node); }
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
    unsafe fn destroy(this: *mut PersistentRegionLock) { PersistentRegionLock::destroy(&*this) }
}

/// Variant of PersistentRegionBase that checks whether the PersistentRegionLock
/// is locked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentRegion {
    pub base: PersistentRegionBase,
}

rt::derives!(CrossThreadPersistentRegion, base: PersistentRegionBase);

impl CrossThreadPersistentRegion {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn allocate_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> Ptr<PersistentNode> {
        PersistentRegionLock::assert_locked();
        let node = self.try_allocate_node_from_free_list(owner, trace);
        if !node.is_null() {
            return node;
        }
        self.refill_free_list_and_allocate_node(owner, trace)
    }

    #[inline(always)]
    pub unsafe fn free_node(&self, node: Ptr<PersistentNode>) {
        PersistentRegionLock::assert_locked();
        PersistentRegionBase::free_node(self, node);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/include/cppgc/internal/persistent_node.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
