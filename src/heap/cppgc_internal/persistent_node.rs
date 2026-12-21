// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/persistent-node.cc

use crate::include::cppgc::cross_thread_persistent::CrossThreadPersistentBase;
use crate::include::cppgc::internal::persistent_node::{
    CrossThreadPersistentRegion, PersistentNode, PersistentRegion, PersistentRegionBase, PersistentRegionLock,
};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrPersistentNode, allocator};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_258_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::copies::lib::algorithm::remove_if_iterate_closure;
use crate::src::copies::lib::memory::make_unique_persistent_node;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::process_heap::ProcessGlobalLock;
use rt::{Place as _, Ptr, Text as _};

impl PersistentRegionBase {
    pub unsafe fn construct(&self, oom_handler: Ptr<FatalOutOfMemoryHandler>) {
        self.m().nodes = vector::<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>>::new();
        self.m().free_list_head = Ptr::null();
        self.m().nodes_in_use = 0;
        self.m().oom_handler = oom_handler;
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    pub unsafe fn destroy(&self) {
        self.clear_all_used_nodes();
        self.nodes.destroy_5();
    }

    pub unsafe fn clear_all_used_nodes_as_cross_thread_persistent_base(&self) {
        for slots in rt::each(self.nodes.begin_mut().__i, self.nodes.end_mut().__i) {
            let range = (*slots).deref();
            for node in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if !node.is_used() {
                    continue;
                }
                node.owner().cast::<CrossThreadPersistentBase>().clear_from_gc();
                // Add nodes back to the free list to allow reusing for subsequent
                // creation calls.
                node.initialize_as_free_node(self.free_list_head);
                self.m().free_list_head = node;
                self.m().nodes_in_use = self.nodes_in_use.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn clear_all_used_nodes_as_persistent_base(&self) {
        for slots in rt::each(self.nodes.begin_mut().__i, self.nodes.end_mut().__i) {
            let range = (*slots).deref();
            for node in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if !node.is_used() {
                    continue;
                }
                node.owner().cast::<PersistentBase>().clear_from_gc();
                // Add nodes back to the free list to allow reusing for subsequent
                // creation calls.
                node.initialize_as_free_node(self.free_list_head);
                self.m().free_list_head = node;
                self.m().nodes_in_use = self.nodes_in_use.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn clear_all_used_nodes(&self) { self.clear_all_used_nodes_as_persistent_base(); }

    pub unsafe fn nodes_in_use(&self) -> usize { self.nodes_in_use }

    pub unsafe fn refill_free_list(&self) {
        rt::scoped!(UniquePtrPersistentNode, node_slots = make_unique_persistent_node());
        if node_slots.get().is_null() {
            self.oom_handler.call(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Oilpan: PersistentRegionBase::RefillFreeList()".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_258_VALUE.p() }),
            );
        }
        self.nodes.push_back(node_slots.p());
        let range = (*self.nodes.back_mut()).deref();
        for node in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            node.initialize_as_free_node(self.free_list_head);
            self.m().free_list_head = node;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn refill_free_list_and_allocate_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> Ptr<PersistentNode> {
        self.refill_free_list();
        let node = self.try_allocate_node_from_free_list(owner, trace);
        node
    }

    pub unsafe fn iterate(&self, root_visitor: Ptr<RootVisitor>) {
        self.m().free_list_head = Ptr::null();
        for slots in rt::each(self.nodes.begin_mut().__i, self.nodes.end_mut().__i) {
            let mut is_empty = true;
            let range = (*slots).deref();
            for node in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if node.is_used() {
                    node.trace(root_visitor);
                    is_empty = false;
                } else {
                    node.initialize_as_free_node(self.free_list_head);
                    self.m().free_list_head = node;
                }
            }
            if is_empty {
                let first_next = (*slots).deref().index_mut(0).free_list_next();
                // First next was processed first in the loop above, guaranteeing that it
                // either points to null or into a different node block.
                self.m().free_list_head = first_next;
                slots.reset_ptr(Ptr::null());
            }
        }
        self.nodes.erase_wrap_iter_persistent_node(
            __wrap_iter::from_ptr(remove_if_iterate_closure(
                self.nodes.begin_mut(),
                self.nodes.end_mut(),
                IterateClosure { _empty: 0 },
            )),
            __wrap_iter::from_ptr(self.nodes.end_mut()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterateClosure {
    pub _empty: u8,
}

impl IterateClosure {
    #[inline]
    pub unsafe fn call(&self, ptr: UniquePtrPersistentNode) -> bool { !ptr.to_bool() }
}

impl PersistentRegion {
    pub unsafe fn is_creation_thread(&self) -> bool { self.heap.dyn_current_thread_is_heap_thread() }
}

impl PersistentRegionLock {
    pub unsafe fn construct(&self) { ProcessGlobalLock::lock(); }

    pub unsafe fn destroy(&self) { ProcessGlobalLock::unlock(); }

    pub unsafe fn assert_locked() { ProcessGlobalLock::assert_held(); }
}

impl CrossThreadPersistentRegion {
    pub unsafe fn construct(&self, oom_handler: Ptr<FatalOutOfMemoryHandler>) {
        PersistentRegionBase::construct(self, oom_handler);
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    pub unsafe fn destroy(&self) {
        {
            rt::object!(guard = PersistentRegionLock::construct());
            PersistentRegionBase::clear_all_used_nodes_as_cross_thread_persistent_base(self);
            self.nodes.clear_4();
            // PersistentRegionBase destructor will be a noop.
        }
        PersistentRegionBase::destroy(self);
    }

    pub unsafe fn iterate(&self, root_visitor: Ptr<RootVisitor>) {
        PersistentRegionLock::assert_locked();
        PersistentRegionBase::iterate(self, root_visitor);
    }

    pub unsafe fn nodes_in_use(&self) -> usize {
        // This method does not require a lock.
        PersistentRegionBase::nodes_in_use(self)
    }

    pub unsafe fn clear_all_used_nodes(&self) {
        PersistentRegionLock::assert_locked();
        PersistentRegionBase::clear_all_used_nodes_as_cross_thread_persistent_base(self);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/persistent_node.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
