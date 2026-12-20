// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/pointer-policies.cc

use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{
    SameThreadEnabledCheckingPolicyBase, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
    WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::cppgc_internal::globals::kAllocationMask;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;

impl SameThreadEnabledCheckingPolicyBase {
    pub unsafe fn CheckPointerImpl(
        this: *mut Self,
        ptr: *const rt::c_void,
        points_to_payload: bool,
        check_off_heap_assignments: bool,
    ) {
        // `ptr` must not reside on stack.
        // `ptr` must reside in the cage.
        // Check for the most commonly used wrong sentinel value (-1).
        let base_page = BasePage::internal_FromPayload_void_ptr_aee38(ptr);
        // Large objects do not support mixins. This also means that `base_page` is
        // valid for large objects.
        // References cannot change their heap association which means that state is
        // immutable once it is set.
        let mut is_on_heap = true;
        if (*this).heap_.is_null() {
            (*this).heap_ = BasePage::heap(base_page);
            if PageBackend::Lookup(HeapBase::page_backend_const((*this).heap_), this as *const u8).is_null() {
                // If `this` is not contained within the heap of `ptr`, we must deal with
                // an on-stack or off-heap reference. For both cases there should be no
                // heap registered.
                is_on_heap = false;
                rt::check!(
                    HeapRegistry::TryFromManagedPointer(this as *const rt::c_void).is_null(),
                    V8_Fatal,
                    c"!HeapRegistry::TryFromManagedPointer(this)"
                );
            }
        }
        // Member references should never mix heaps.
        // Header checks.
        let header: *const HeapObjectHeader = if points_to_payload {
            // Unmask the alignment bits for the tagged pointer.
            let untagged = (ptr as usize & !kAllocationMask) as *const rt::c_void;
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(untagged)
        } else {
            // Mixin case. Access the ObjectStartBitmap atomically since sweeping can be
            // in progress.
            BasePage::ObjectHeaderFromInnerAddress_342::<1>(base_page, ptr)
        };
        if !header.is_null() {}
    }
}

impl StrongPersistentPolicy {
    pub unsafe fn GetPersistentRegion(object: *const rt::c_void) -> *mut PersistentRegion {
        HeapBase::GetStrongPersistentRegion(BasePage::heap(BasePage::internal_FromPayload_void_ptr_aee38(object)))
    }
}

impl WeakPersistentPolicy {
    pub unsafe fn GetPersistentRegion(object: *const rt::c_void) -> *mut PersistentRegion {
        HeapBase::GetWeakPersistentRegion(BasePage::heap(BasePage::internal_FromPayload_void_ptr_aee38(object)))
    }
}

impl StrongCrossThreadPersistentPolicy {
    pub unsafe fn GetPersistentRegion(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        HeapBase::GetStrongCrossThreadPersistentRegion(BasePage::heap(BasePage::internal_FromPayload_void_ptr_aee38(
            object,
        )))
    }
}

impl WeakCrossThreadPersistentPolicy {
    pub unsafe fn GetPersistentRegion(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        HeapBase::GetWeakCrossThreadPersistentRegion(BasePage::heap(BasePage::internal_FromPayload_void_ptr_aee38(
            object,
        )))
    }
}
