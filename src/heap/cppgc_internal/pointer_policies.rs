// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/pointer-policies.cc

use crate::include::cppgc::cross_thread_persistent;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{
    SameThreadEnabledCheckingPolicyBase, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
    WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::persistent::GetPersistentRegion;
use crate::src::base::logging::check;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_MASK, AccessMode};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;
#[cfg(feature = "dchecks")]
use crate::{include::cppgc::internal::caged_heap::CagedHeapBase};

impl SameThreadEnabledCheckingPolicyBase {
    pub unsafe fn check_pointer_impl(
        this: *mut Self,
        ptr: *const rt::c_void,
        points_to_payload: bool,
        check_off_heap_assignments: bool,
    ) {
        // `ptr` must not reside on stack.
        // DCHECK(!is_on_stack(ptr));
        // `ptr` must reside in the cage.
        rt::dcheck!(CagedHeapBase::is_within_cage(ptr));
        // Check for the most commonly used wrong sentinel value (-1).
        rt::dcheck!(usize::MAX as *mut rt::c_void as *const rt::c_void != ptr);
        let base_page = BasePage::from_payload(ptr);
        // Large objects do not support mixins. This also means that `base_page` is
        // valid for large objects.
        rt::dcheck!(!BasePage::is_large(base_page) || points_to_payload);
        // References cannot change their heap association which means that state is
        // immutable once it is set.
        let mut is_on_heap = true;
        if (*this).heap.is_null() {
            (*this).heap = BasePage::heap(base_page);
            if PageBackend::lookup(HeapBase::page_backend((*this).heap), this as *const u8).is_null() {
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
        rt::dcheck!((*this).heap == BasePage::heap(base_page) as *const HeapBase);
        rt::dcheck!(HeapBase::dyn_current_thread_is_heap_thread((*this).heap));
        // Header checks.
        let header: *const HeapObjectHeader = if points_to_payload {
            // Unmask the alignment bits for the tagged pointer.
            let untagged = (ptr as usize & !ALLOCATION_MASK) as *const rt::c_void;
            HeapObjectHeader::from_object(untagged)
        // DCHECK_EQ(header, &base_page->object_header_from_inner_address<AccessMode::Atomic>(ptr));
        } else {
            // Mixin case. Access the ObjectStartBitmap atomically since sweeping can be
            // in progress.
            // DCHECK_LE(header->object_start(), ptr);
            // DCHECK_GT(header->ObjectEnd<AccessMode::Atomic>(), ptr);
            // DCHECK(!header->is_free());
            BasePage::object_header_from_inner_address::<{ AccessMode::Atomic as u8 }>(base_page, ptr)
        };
        if !header.is_null() {}
    }
}

impl StrongPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion {
        HeapBase::get_strong_persistent_region(BasePage::heap(BasePage::from_payload(object)))
    }
}

rt::forward!(StrongPersistentPolicy as GetPersistentRegion: get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion = Self::get_persistent_region);

impl WeakPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion {
        HeapBase::get_weak_persistent_region(BasePage::heap(BasePage::from_payload(object)))
    }
}

rt::forward!(WeakPersistentPolicy as GetPersistentRegion: get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion = Self::get_persistent_region);

impl StrongCrossThreadPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        HeapBase::get_strong_cross_thread_persistent_region(BasePage::heap(BasePage::from_payload(object)))
    }
}

rt::forward!(StrongCrossThreadPersistentPolicy as cross_thread_persistent::GetPersistentRegion: get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion = Self::get_persistent_region);

impl WeakCrossThreadPersistentPolicy {
    pub unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion {
        HeapBase::get_weak_cross_thread_persistent_region(BasePage::heap(BasePage::from_payload(object)))
    }
}

rt::forward!(WeakCrossThreadPersistentPolicy as cross_thread_persistent::GetPersistentRegion: get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion = Self::get_persistent_region);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/pointer_policies.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
