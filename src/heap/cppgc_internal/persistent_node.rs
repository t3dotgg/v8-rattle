// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/persistent-node.cc

use crate::include::cppgc::cross_thread_persistent::{ClearFromGc, CrossThreadPersistentBase};
use crate::include::cppgc::internal::persistent_node::{
    CrossThreadPersistentRegion, PersistentNode, PersistentRegion, PersistentRegionBase, PersistentRegionLock,
};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrPersistentNode, allocator, make_unique_3};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_129_VALUE, source_location};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorPersistentNode;
use crate::src::base::container_utils::Call;
use crate::src::copies::lib::algorithm::remove_if_persistent_node;
use crate::src::heap::cppgc_internal::heap_base::HeapBaseVtable;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::process_heap::ProcessGlobalLock;

impl PersistentRegionBase {
    pub unsafe fn construct(this: *mut Self, oom_handler: *const FatalOutOfMemoryHandler) {
        (*this).nodes = VectorPersistentNode::new();
        (*this).free_list_head = std::ptr::null_mut::<PersistentNode>();
        (*this).nodes_in_use = 0;
        (*this).oom_handler = oom_handler;
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear_all_used_nodes_2(this);
        VectorPersistentNode::destroy_13(&raw mut (*this).nodes);
    }

    pub unsafe fn clear_all_used_nodes<PersistentBaseClass: Copy>(this: *mut Self)
    where
        PersistentBaseClass: ClearFromGc,
    {
        for slots in rt::each(
            VectorPersistentNode::begin(&raw mut (*this).nodes).__i,
            VectorPersistentNode::end(&raw mut (*this).nodes).__i,
        ) {
            let range = (*slots).deref();
            for node in
                rt::each(array::<PersistentNode, 256>::begin(range).__i, array::<PersistentNode, 256>::end(range).__i)
            {
                if !PersistentNode::is_used(node) {
                    continue;
                }
                <PersistentBaseClass as ClearFromGc>::clear_from_gc(
                    PersistentNode::owner(node) as *const PersistentBaseClass
                );
                // Add nodes back to the free list to allow reusing for subsequent
                // creation calls.
                PersistentNode::initialize_as_free_node(node, (*this).free_list_head);
                (*this).free_list_head = node;
                (*this).nodes_in_use = (*this).nodes_in_use.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn clear_all_used_nodes_2(this: *mut Self) { Self::clear_all_used_nodes::<PersistentBase>(this); }

    pub unsafe fn nodes_in_use(this: *const Self) -> usize { (*this).nodes_in_use }

    pub unsafe fn refill_free_list(this: *mut Self) {
        rt::scoped!(UniquePtrPersistentNode, node_slots = make_unique_3::<array<PersistentNode, 256>>());
        if node_slots.get().is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                FatalOutOfMemoryHandler::call(
                    (*this).oom_handler,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Oilpan: PersistentRegionBase::RefillFreeList()".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_129_VALUE.p() }),
                )
            }
        }
        VectorPersistentNode::push_back_move(&raw mut (*this).nodes, &raw mut node_slots);
        let range = (*VectorPersistentNode::back(&raw mut (*this).nodes)).deref();
        for node in
            rt::each(array::<PersistentNode, 256>::begin(range).__i, array::<PersistentNode, 256>::end(range).__i)
        {
            PersistentNode::initialize_as_free_node(node, (*this).free_list_head);
            (*this).free_list_head = node;
        }
    }

    pub unsafe fn refill_free_list_and_allocate_node(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        Self::refill_free_list(this);
        let node = Self::try_allocate_node_from_free_list(this, owner, trace);
        node
    }

    pub unsafe fn iterate(this: *mut Self, root_visitor: *mut RootVisitor) {
        (*this).free_list_head = std::ptr::null_mut::<PersistentNode>();
        for slots in rt::each(
            VectorPersistentNode::begin(&raw mut (*this).nodes).__i,
            VectorPersistentNode::end(&raw mut (*this).nodes).__i,
        ) {
            let mut is_empty = true;
            let range = (*slots).deref();
            for node in
                rt::each(array::<PersistentNode, 256>::begin(range).__i, array::<PersistentNode, 256>::end(range).__i)
            {
                if PersistentNode::is_used(node) {
                    PersistentNode::trace(node, root_visitor);
                    is_empty = false;
                } else {
                    PersistentNode::initialize_as_free_node(node, (*this).free_list_head);
                    (*this).free_list_head = node;
                }
            }
            if is_empty {
                let first_next =
                    PersistentNode::free_list_next(array::<PersistentNode, 256>::index((*slots).deref(), 0));
                // First next was processed first in the loop above, guaranteeing that it
                // either points to null or into a different node block.
                (*this).free_list_head = first_next;
                UniquePtrPersistentNode::reset_ptr(slots, std::ptr::null_mut::<array<PersistentNode, 256>>());
            }
        }
        VectorPersistentNode::erase_wrap_iter_persistent_node(
            &raw mut (*this).nodes,
            __wrap_iter::<*const UniquePtrPersistentNode>::from_ptr(remove_if_persistent_node(
                VectorPersistentNode::begin(&raw mut (*this).nodes),
                VectorPersistentNode::end(&raw mut (*this).nodes),
                PersistentRegionBaseIterateClosure { _empty: 0 },
            )),
            __wrap_iter::<*const UniquePtrPersistentNode>::from_ptr(VectorPersistentNode::end(&raw mut (*this).nodes)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionBaseIterateClosure {
    pub _empty: u8,
}

impl PersistentRegionBaseIterateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: UniquePtrPersistentNode) -> bool { !ptr.to_bool() }
}

impl Call<UniquePtrPersistentNode, bool, UniquePtrPersistentNode, 0, 0, 0> for PersistentRegionBaseIterateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ptr: UniquePtrPersistentNode) -> bool {
        PersistentRegionBaseIterateClosure::call(this, ptr)
    }
}

impl PersistentRegion {
    pub unsafe fn is_creation_thread(this: *mut Self) -> bool {
        ((**((*this).heap as *const *const HeapBaseVtable)).current_thread_is_heap_thread)((*this).heap)
    }
}

impl PersistentRegionLock {
    pub unsafe fn construct(this: *mut Self) { ProcessGlobalLock::lock(); }

    pub unsafe fn destroy(this: *mut Self) { ProcessGlobalLock::unlock(); }

    pub unsafe fn assert_locked() { ProcessGlobalLock::assert_held(); }
}

impl CrossThreadPersistentRegion {
    pub unsafe fn construct(this: *mut Self, oom_handler: *const FatalOutOfMemoryHandler) {
        PersistentRegionBase::construct(this as *mut PersistentRegionBase, oom_handler);
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::object!(guard = PersistentRegionLock::construct());
            PersistentRegionBase::clear_all_used_nodes::<CrossThreadPersistentBase>(this as *mut PersistentRegionBase);
            VectorPersistentNode::clear_12(&raw mut (*this).base.nodes);
            // PersistentRegionBase destructor will be a noop.
        }
        PersistentRegionBase::destroy(this as *mut PersistentRegionBase);
    }

    pub unsafe fn iterate(this: *mut Self, root_visitor: *mut RootVisitor) {
        PersistentRegionLock::assert_locked();
        PersistentRegionBase::iterate(this as *mut PersistentRegionBase, root_visitor);
    }

    pub unsafe fn nodes_in_use(this: *const Self) -> usize {
        // This method does not require a lock.
        PersistentRegionBase::nodes_in_use(this as *const PersistentRegionBase)
    }

    pub unsafe fn clear_all_used_nodes(this: *mut Self) {
        PersistentRegionLock::assert_locked();
        PersistentRegionBase::clear_all_used_nodes::<CrossThreadPersistentBase>(this as *mut PersistentRegionBase);
    }
}
