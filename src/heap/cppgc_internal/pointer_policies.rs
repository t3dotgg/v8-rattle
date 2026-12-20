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
use crate::src::base::logging::check;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_MASK, AccessMode};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;

impl SameThreadEnabledCheckingPolicyBase {
    pub unsafe fn check_pointer_impl(
        this: *mut Self,
        ptr: *const rt::c_void,
        points_to_payload: bool,
        check_off_heap_assignments: bool,
    ) {
        // `ptr` must not reside on stack.
        // `ptr` must reside in the cage.
        // Check for the most commonly used wrong sentinel value (-1).
        let base_page = BasePage::from_payload_2(ptr);
        // Large objects do not support mixins. This also means that `base_page` is
        // valid for large objects.
        // References cannot change their heap association which means that state is
        // immutable once it is set.
        let mut is_on_heap = true;
        if (*this).heap.is_null() {
            (*this).heap = BasePage::heap(base_page);
            if PageBackend::lookup(HeapBase::page_backend_const((*this).heap), this as *const u8).is_null() {
                // If `this` is not contained within the heap of `ptr`, we must deal with
                // an on-stack or off-heap reference. For both cases there should be no
                // heap registered.
                is_on_heap = false;
                check!(
                    HeapRegistry::try_from_managed_pointer(this as *const rt::c_void).is_null(),
                    c"!HeapRegistry::TryFromManagedPointer(this)"
                );
            }
        }
        // Member references should never mix heaps.
        // Header checks.
        let header: *const HeapObjectHeader = if points_to_payload {
            // Unmask the alignment bits for the tagged pointer.
            let untagged = (ptr as usize & !ALLOCATION_MASK) as *const rt::c_void;
            HeapObjectHeader::from_object_2(untagged)
        } else {
            // Mixin case. Access the ObjectStartBitmap atomically since sweeping can be
            // in progress.
            BasePage::object_header_from_inner_address_2::<{ AccessMode::Atomic as u8 }>(base_page, ptr)
        };
        if !header.is_null() {}
    }
}

pub trait GetPersistentRegion: Sized {
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion;
}

impl StrongPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion {
        HeapBase::get_strong_persistent_region(BasePage::heap(BasePage::from_payload_2(object)))
    }
}

impl GetPersistentRegion for StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion {
        StrongPersistentPolicy::get_persistent_region(object)
    }
}

impl WeakPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion {
        HeapBase::get_weak_persistent_region(BasePage::heap(BasePage::from_payload_2(object)))
    }
}

impl GetPersistentRegion for WeakPersistentPolicy {
    #[inline(always)]
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion {
        WeakPersistentPolicy::get_persistent_region(object)
    }
}

pub trait GetPersistentRegion_2: Sized {
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion;
}

impl StrongCrossThreadPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        HeapBase::get_strong_cross_thread_persistent_region(BasePage::heap(BasePage::from_payload_2(object)))
    }
}

impl GetPersistentRegion_2 for StrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        StrongCrossThreadPersistentPolicy::get_persistent_region(object)
    }
}

impl WeakCrossThreadPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        HeapBase::get_weak_cross_thread_persistent_region(BasePage::heap(BasePage::from_payload_2(object)))
    }
}

impl GetPersistentRegion_2 for WeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        WeakCrossThreadPersistentPolicy::get_persistent_region(object)
    }
}
