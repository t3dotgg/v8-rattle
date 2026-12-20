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
    pub owner: *mut rt::c_void,
    pub trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
}

impl PersistentNode {
    #[inline]
    pub unsafe fn initialize_as_used_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
    ) {
        (*this).owner = owner;
        (*this).trace = trace;
    }
}

impl PersistentRegionBase {
    #[inline]
    pub unsafe fn try_allocate_node_from_free_list(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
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
}

impl PersistentRegion {
    #[inline(always)]
    pub unsafe fn allocate_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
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
}

impl CrossThreadPersistentRegion {
    #[inline(always)]
    pub unsafe fn allocate_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        PersistentRegionLock::assert_locked();
        let node =
            PersistentRegionBase::try_allocate_node_from_free_list(this as *mut PersistentRegionBase, owner, trace);
        if !node.is_null() {
            return node;
        }
        PersistentRegionBase::refill_free_list_and_allocate_node(this as *mut PersistentRegionBase, owner, trace)
    }
}
