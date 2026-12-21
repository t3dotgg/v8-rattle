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
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::cppgc::internal::caged_heap::CagedHeapBase};

impl SameThreadEnabledCheckingPolicyBase {
    pub unsafe fn check_pointer_impl(
        &self,
        ptr: Ptr<rt::c_void>,
        points_to_payload: bool,
        check_off_heap_assignments: bool,
    ) {
        // `ptr` must not reside on stack.
        // DCHECK(!is_on_stack(ptr));
        // `ptr` must reside in the cage.
        rt::dcheck!(CagedHeapBase::is_within_cage(ptr));
        // Check for the most commonly used wrong sentinel value (-1).
        rt::dcheck!(Ptr::new(usize::MAX as *mut rt::c_void) != ptr);
        let base_page = BasePage::from_payload(ptr);
        // Large objects do not support mixins. This also means that `base_page` is
        // valid for large objects.
        rt::dcheck!(!base_page.is_large() || points_to_payload);
        // References cannot change their heap association which means that state is
        // immutable once it is set.
        let mut is_on_heap = true;
        if self.heap.is_null() {
            self.m().heap = base_page.heap();
            if self.heap.page_backend().lookup(self.p().cast()).is_null() {
                // If `this` is not contained within the heap of `ptr`, we must deal with
                // an on-stack or off-heap reference. For both cases there should be no
                // heap registered.
                is_on_heap = false;
                check!(
                    HeapRegistry::try_from_managed_pointer(self.p().cast()).is_null(),
                    c"!HeapRegistry::TryFromManagedPointer(this)"
                );
            }
        }
        // Member references should never mix heaps.
        rt::dcheck!(self.heap == base_page.heap());
        rt::dcheck!(self.heap.dyn_current_thread_is_heap_thread());
        // Header checks.
        let header: Ptr<HeapObjectHeader> = if points_to_payload {
            // Unmask the alignment bits for the tagged pointer.
            let untagged = Ptr::new((ptr.raw() as usize & !ALLOCATION_MASK) as *mut rt::c_void);
            HeapObjectHeader::from_object(untagged)
        // DCHECK_EQ(header, &base_page->object_header_from_inner_address<AccessMode::Atomic>(ptr));
        } else {
            // Mixin case. Access the ObjectStartBitmap atomically since sweeping can be
            // in progress.
            // DCHECK_LE(header->object_start(), ptr);
            // DCHECK_GT(header->ObjectEnd<AccessMode::Atomic>(), ptr);
            // DCHECK(!header->is_free());
            base_page.object_header_from_inner_address::<{ AccessMode::Atomic as u8 }>(ptr)
        };
        if !header.is_null() {}
    }
}

impl StrongPersistentPolicy {
    pub unsafe fn get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<PersistentRegion> {
        BasePage::from_payload(object).heap().get_strong_persistent_region()
    }
}

rt::forward!(StrongPersistentPolicy as GetPersistentRegion: get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<PersistentRegion> = Self::get_persistent_region);

impl WeakPersistentPolicy {
    pub unsafe fn get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<PersistentRegion> {
        BasePage::from_payload(object).heap().get_weak_persistent_region()
    }
}

rt::forward!(WeakPersistentPolicy as GetPersistentRegion: get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<PersistentRegion> = Self::get_persistent_region);

impl StrongCrossThreadPersistentPolicy {
    pub unsafe fn get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<CrossThreadPersistentRegion> {
        BasePage::from_payload(object).heap().get_strong_cross_thread_persistent_region()
    }
}

rt::forward!(StrongCrossThreadPersistentPolicy as cross_thread_persistent::GetPersistentRegion: get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<CrossThreadPersistentRegion> = Self::get_persistent_region);

impl WeakCrossThreadPersistentPolicy {
    pub unsafe fn get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<CrossThreadPersistentRegion> {
        BasePage::from_payload(object).heap().get_weak_cross_thread_persistent_region()
    }
}

rt::forward!(WeakCrossThreadPersistentPolicy as cross_thread_persistent::GetPersistentRegion: get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<CrossThreadPersistentRegion> = Self::get_persistent_region);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/pointer_policies.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
