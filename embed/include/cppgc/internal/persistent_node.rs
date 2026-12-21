// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/persistent-node.h
// What libv8.so has in another form than include/cppgc/internal/persistent_node.rs, or alone.

use super::*;

/// PersistentNode represents a variant of two states:
/// 1) traceable node with a back pointer to the Persistent object;
/// 2) freelist entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentNode {
    pub owner: Ptr<rt::c_void>,
    pub trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
}

impl PersistentNode {
    #[inline]
    pub unsafe fn initialize_as_used_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
    ) {
        self.m().owner = owner;
        self.m().trace = trace;
    }
}

impl PersistentRegionBase {
    #[inline]
    pub unsafe fn try_allocate_node_from_free_list(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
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
}

impl PersistentRegion {
    #[inline(always)]
    pub unsafe fn allocate_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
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
}

impl CrossThreadPersistentRegion {
    #[inline(always)]
    pub unsafe fn allocate_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> Ptr<PersistentNode> {
        PersistentRegionLock::assert_locked();
        let node = self.try_allocate_node_from_free_list(owner, trace);
        if !node.is_null() {
            return node;
        }
        self.refill_free_list_and_allocate_node(owner, trace)
    }
}
