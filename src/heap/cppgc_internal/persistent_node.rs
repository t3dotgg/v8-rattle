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
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_array_PersistentNode_256;
use crate::lib::__vector::vector::vector_c341;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::source_location::{__Cr_source_location___impl_value_238e8, source_location};
use crate::lib::string::basic_string;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_6f48;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_array_PersistentNode_256_0;
use crate::src::heap::cppgc_internal::heap_base::HeapBase_vtable;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::process_heap::ProcessGlobalLock;

impl PersistentRegionBase {
    pub unsafe fn ctor(this: *mut Self, oom_handler: *const FatalOutOfMemoryHandler) {
        (*this).nodes_ = vector_c341::new();
        (*this).free_list_head_ = std::ptr::null_mut::<PersistentNode>();
        (*this).nodes_in_use_ = 0;
        (*this).oom_handler_ = oom_handler;
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    pub unsafe fn dtor(this: *mut Self) {
        Self::ClearAllUsedNodes(this);
        vector_c341::__Cr_dtor_35863(&raw mut (*this).nodes_);
    }

    pub unsafe fn ClearAllUsedNodes_CrossThreadPersistentBase(this: *mut Self) {
        for slots in
            rt::each(vector_c341::begin(&raw mut (*this).nodes_).__i_, vector_c341::end(&raw mut (*this).nodes_).__i_)
        {
            let range_2 = (*slots).op_deref();
            for node in rt::each(
                __Cr_array_b7f31::<PersistentNode, 256>::begin(range_2).__i_,
                __Cr_array_b7f31::<PersistentNode, 256>::end(range_2).__i_,
            ) {
                if !PersistentNode::IsUsed(node) {
                    continue;
                }
                CrossThreadPersistentBase::ClearFromGC(PersistentNode::owner(node) as *const CrossThreadPersistentBase);
                // Add nodes back to the free list to allow reusing for subsequent
                // creation calls.
                PersistentNode::InitializeAsFreeNode(node, (*this).free_list_head_);
                (*this).free_list_head_ = node;
                (*this).nodes_in_use_ = (*this).nodes_in_use_.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn ClearAllUsedNodes_PersistentBase(this: *mut Self) {
        for slots in
            rt::each(vector_c341::begin(&raw mut (*this).nodes_).__i_, vector_c341::end(&raw mut (*this).nodes_).__i_)
        {
            let range_2 = (*slots).op_deref();
            for node in rt::each(
                __Cr_array_b7f31::<PersistentNode, 256>::begin(range_2).__i_,
                __Cr_array_b7f31::<PersistentNode, 256>::end(range_2).__i_,
            ) {
                if !PersistentNode::IsUsed(node) {
                    continue;
                }
                PersistentBase::ClearFromGC(PersistentNode::owner(node) as *const PersistentBase);
                // Add nodes back to the free list to allow reusing for subsequent
                // creation calls.
                PersistentNode::InitializeAsFreeNode(node, (*this).free_list_head_);
                (*this).free_list_head_ = node;
                (*this).nodes_in_use_ = (*this).nodes_in_use_.wrapping_sub(1);
            }
        }
    }

    pub unsafe fn ClearAllUsedNodes(this: *mut Self) { Self::ClearAllUsedNodes_PersistentBase(this); }

    pub unsafe fn NodesInUse(this: *const Self) -> usize { (*this).nodes_in_use_ }

    pub unsafe fn RefillFreeList(this: *mut Self) {
        let mut node_slots = make_unique_array_PersistentNode_256_0();
        let _node_slots = rt::guard(&raw mut node_slots);
        if node_slots.get().is_null() {
            {
                rt::temp!(t_1, basic_string<i8>);
                FatalOutOfMemoryHandler::call(
                    (*this).oom_handler_,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Oilpan: PersistentRegionBase::RefillFreeList()".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_238e8.p() }),
                )
            }
        }
        vector_c341::__Cr_push_back_T_73067(&raw mut (*this).nodes_, &raw mut node_slots);
        let range_1 = (*vector_c341::back(&raw mut (*this).nodes_)).op_deref();
        for node in rt::each(
            __Cr_array_b7f31::<PersistentNode, 256>::begin(range_1).__i_,
            __Cr_array_b7f31::<PersistentNode, 256>::end(range_1).__i_,
        ) {
            PersistentNode::InitializeAsFreeNode(node, (*this).free_list_head_);
            (*this).free_list_head_ = node;
        }
    }

    pub unsafe fn RefillFreeListAndAllocateNode(
        this: *mut Self,
        owner: *mut rt::c_void,
        trace: Option<unsafe fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> *mut PersistentNode {
        Self::RefillFreeList(this);
        let node = Self::TryAllocateNodeFromFreeList(this, owner, trace);
        node
    }

    pub unsafe fn Iterate(this: *mut Self, root_visitor: *mut RootVisitor) {
        (*this).free_list_head_ = std::ptr::null_mut::<PersistentNode>();
        for slots in
            rt::each(vector_c341::begin(&raw mut (*this).nodes_).__i_, vector_c341::end(&raw mut (*this).nodes_).__i_)
        {
            let mut is_empty = true;
            let range_2 = (*slots).op_deref();
            for node in rt::each(
                __Cr_array_b7f31::<PersistentNode, 256>::begin(range_2).__i_,
                __Cr_array_b7f31::<PersistentNode, 256>::end(range_2).__i_,
            ) {
                if PersistentNode::IsUsed(node) {
                    PersistentNode::Trace(node, root_visitor);
                    is_empty = false;
                } else {
                    PersistentNode::InitializeAsFreeNode(node, (*this).free_list_head_);
                    (*this).free_list_head_ = node;
                }
            }
            if is_empty {
                let first_next = PersistentNode::FreeListNext(__Cr_array_b7f31::<PersistentNode, 256>::op_index(
                    (*slots).op_deref(),
                    0,
                ));
                // First next was processed first in the loop above, guaranteeing that it
                // either points to null or into a different node block.
                (*this).free_list_head_ = first_next;
                unique_ptr_array_PersistentNode_256::__Cr_reset_T_3fbf5(
                    slots,
                    std::ptr::null_mut::<__Cr_array_b7f31<PersistentNode, 256>>(),
                );
            }
        }
        vector_c341::erase___wrap_iter_9b81(
            &raw mut (*this).nodes_,
            __wrap_iter::<*const unique_ptr_array_PersistentNode_256>::new_T_56(remove_if_6f48(
                vector_c341::begin(&raw mut (*this).nodes_),
                vector_c341::end(&raw mut (*this).nodes_),
                PersistentRegionBase_Iterate_Lambda { _empty: 0 },
            )),
            __wrap_iter::<*const unique_ptr_array_PersistentNode_256>::new_T_56(vector_c341::end(
                &raw mut (*this).nodes_,
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionBase_Iterate_Lambda {
    pub _empty: u8,
}

impl PersistentRegionBase_Iterate_Lambda {
    #[inline]
    pub unsafe fn call_4139(this: *const Self, ptr: unique_ptr_array_PersistentNode_256) -> bool { !ptr.to_bool() }
}

impl PersistentRegion {
    pub unsafe fn IsCreationThread(this: *mut Self) -> bool {
        ((**((*this).heap_ as *const *const HeapBase_vtable)).CurrentThreadIsHeapThread)((*this).heap_)
    }
}

impl PersistentRegionLock {
    pub unsafe fn ctor(this: *mut Self) { ProcessGlobalLock::Lock(); }

    pub unsafe fn dtor(this: *mut Self) { ProcessGlobalLock::Unlock(); }

    pub unsafe fn AssertLocked() { ProcessGlobalLock::AssertHeld(); }
}

impl CrossThreadPersistentRegion {
    pub unsafe fn ctor(this: *mut Self, oom_handler: *const FatalOutOfMemoryHandler) {
        PersistentRegionBase::ctor(this as *mut PersistentRegionBase, oom_handler);
    }

    /// Clears Persistent fields to avoid stale pointers after heap teardown.
    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            PersistentRegionBase::ClearAllUsedNodes_CrossThreadPersistentBase(this as *mut PersistentRegionBase);
            vector_c341::__Cr_clear_daa23(&raw mut (*this).base.nodes_);
            // PersistentRegionBase destructor will be a noop.
        }
        PersistentRegionBase::dtor(this as *mut PersistentRegionBase);
    }

    pub unsafe fn Iterate(this: *mut Self, root_visitor: *mut RootVisitor) {
        PersistentRegionLock::AssertLocked();
        PersistentRegionBase::Iterate(this as *mut PersistentRegionBase, root_visitor);
    }

    pub unsafe fn NodesInUse(this: *const Self) -> usize {
        // This method does not require a lock.
        PersistentRegionBase::NodesInUse(this as *const PersistentRegionBase)
    }

    pub unsafe fn ClearAllUsedNodes(this: *mut Self) {
        PersistentRegionLock::AssertLocked();
        PersistentRegionBase::ClearAllUsedNodes_CrossThreadPersistentBase(this as *mut PersistentRegionBase);
    }
}
