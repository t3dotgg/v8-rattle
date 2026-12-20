// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.cc, src/heap/cppgc-internal/marking-worklists.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::utility::swap_mut_4;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::base::worklist::Worklist;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetHeapObjectHeader_2, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set_2};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists {
    pub marking_worklist: Worklist<TraceDescriptor, 512>,
    pub not_fully_constructed_worklist: ExternalMarkingWorklist,
    pub previously_not_fully_constructed_worklist: Worklist<*mut HeapObjectHeader, 16>,
    pub write_barrier_worklist: Worklist<*mut HeapObjectHeader, 64>,
    /// Hold weak callbacks for weak containers (e.g. containers with WeakMembers).
    pub weak_container_callback_worklist: Worklist<WeakCallbackItem, 64>,
    /// Hold weak custom callbacks (e.g. for containers with UntracedMembers).
    pub weak_custom_callback_worklist: Worklist<WeakCallbackItem, 16>,
    /// Hold weak callbacks which can invoke on main or worker thread (used for
    /// regular WeakMember).
    pub parallel_weak_callback_worklist: Worklist<WeakCallbackItem, 64>,
    pub concurrent_marking_bailout_worklist: Worklist<ConcurrentMarkingBailoutItem, 64>,
    pub discovered_ephemeron_pairs_worklist: Worklist<EphemeronPairItem, 64>,
    pub ephemeron_pairs_for_processing_worklist: Worklist<EphemeronPairItem, 64>,
    pub weak_containers_worklist: ExternalMarkingWorklist,
    pub retrace_marked_objects_worklist: Worklist<*mut HeapObjectHeader, 16>,
}

impl MarkingWorklists {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Worklist::<TraceDescriptor, 512>::construct(&raw mut (*this).marking_worklist);
        ExternalMarkingWorklist::construct(&raw mut (*this).not_fully_constructed_worklist);
        Worklist::<*mut HeapObjectHeader, 16>::construct(&raw mut (*this).previously_not_fully_constructed_worklist);
        Worklist::<*mut HeapObjectHeader, 64>::construct(&raw mut (*this).write_barrier_worklist);
        Worklist::<WeakCallbackItem, 64>::construct(&raw mut (*this).weak_container_callback_worklist);
        Worklist::<WeakCallbackItem, 16>::construct(&raw mut (*this).weak_custom_callback_worklist);
        Worklist::<WeakCallbackItem, 64>::construct(&raw mut (*this).parallel_weak_callback_worklist);
        Worklist::<ConcurrentMarkingBailoutItem, 64>::construct(&raw mut (*this).concurrent_marking_bailout_worklist);
        Worklist::<EphemeronPairItem, 64>::construct(&raw mut (*this).discovered_ephemeron_pairs_worklist);
        Worklist::<EphemeronPairItem, 64>::construct(&raw mut (*this).ephemeron_pairs_for_processing_worklist);
        ExternalMarkingWorklist::construct(&raw mut (*this).weak_containers_worklist);
        Worklist::<*mut HeapObjectHeader, 16>::construct(&raw mut (*this).retrace_marked_objects_worklist);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Worklist::<*mut HeapObjectHeader, 16>::destroy(&raw mut (*this).retrace_marked_objects_worklist);
        ExternalMarkingWorklist::destroy(&raw mut (*this).weak_containers_worklist);
        Worklist::<EphemeronPairItem, 64>::destroy(&raw mut (*this).ephemeron_pairs_for_processing_worklist);
        Worklist::<EphemeronPairItem, 64>::destroy(&raw mut (*this).discovered_ephemeron_pairs_worklist);
        Worklist::<ConcurrentMarkingBailoutItem, 64>::destroy(&raw mut (*this).concurrent_marking_bailout_worklist);
        Worklist::<WeakCallbackItem, 64>::destroy(&raw mut (*this).parallel_weak_callback_worklist);
        Worklist::<WeakCallbackItem, 16>::destroy(&raw mut (*this).weak_custom_callback_worklist);
        Worklist::<WeakCallbackItem, 64>::destroy(&raw mut (*this).weak_container_callback_worklist);
        Worklist::<*mut HeapObjectHeader, 64>::destroy(&raw mut (*this).write_barrier_worklist);
        Worklist::<*mut HeapObjectHeader, 16>::destroy(&raw mut (*this).previously_not_fully_constructed_worklist);
        ExternalMarkingWorklist::destroy(&raw mut (*this).not_fully_constructed_worklist);
        Worklist::<TraceDescriptor, 512>::destroy(&raw mut (*this).marking_worklist);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMarkingWorklist {
    pub lock: Mutex,
    pub objects: FlatHashSetHeapObjectHeader_2,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackItem {
    pub callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
    pub parameter: *const rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingBailoutItem {
    pub parameter: *const rt::c_void,
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    pub bailedout_size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairItem {
    pub key: *const rt::c_void,
    pub value: *const rt::c_void,
    pub value_desc: TraceDescriptor,
}

impl ExternalMarkingWorklist {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).lock);
        (*this).objects = FlatHashSetHeapObjectHeader_2::new();
    }
}

impl MarkingWorklists {
    pub const MUTATOR_THREAD_ID: i32 = 0;

    #[inline]
    pub unsafe fn marking_worklist(this: *mut Self) -> *mut Worklist<TraceDescriptor, 512> {
        &raw mut (*this).marking_worklist
    }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(this: *mut Self) -> *mut ExternalMarkingWorklist {
        &raw mut (*this).not_fully_constructed_worklist
    }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(
        this: *mut Self,
    ) -> *mut Worklist<*mut HeapObjectHeader, 16> {
        &raw mut (*this).previously_not_fully_constructed_worklist
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(this: *mut Self) -> *mut Worklist<*mut HeapObjectHeader, 64> {
        &raw mut (*this).write_barrier_worklist
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(this: *mut Self) -> *mut Worklist<WeakCallbackItem, 64> {
        &raw mut (*this).weak_container_callback_worklist
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(this: *mut Self) -> *mut Worklist<WeakCallbackItem, 64> {
        &raw mut (*this).parallel_weak_callback_worklist
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(this: *mut Self) -> *mut Worklist<WeakCallbackItem, 16> {
        &raw mut (*this).weak_custom_callback_worklist
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(
        this: *mut Self,
    ) -> *mut Worklist<ConcurrentMarkingBailoutItem, 64> {
        &raw mut (*this).concurrent_marking_bailout_worklist
    }

    #[inline]
    pub unsafe fn discovered_ephemeron_pairs_worklist(this: *mut Self) -> *mut Worklist<EphemeronPairItem, 64> {
        &raw mut (*this).discovered_ephemeron_pairs_worklist
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(this: *mut Self) -> *mut Worklist<EphemeronPairItem, 64> {
        &raw mut (*this).ephemeron_pairs_for_processing_worklist
    }

    #[inline]
    pub unsafe fn weak_containers_worklist(this: *mut Self) -> *mut ExternalMarkingWorklist {
        &raw mut (*this).weak_containers_worklist
    }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(this: *mut Self) -> *mut Worklist<*mut HeapObjectHeader, 16> {
        &raw mut (*this).retrace_marked_objects_worklist
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalMutexGuard {
    pub guard: MutexGuard,
}

impl ConditionalMutexGuard {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MutexGuard::destroy(&raw mut (*this).guard); }

    #[inline]
    pub unsafe fn new(lock: *mut Mutex) -> Self { Self { guard: MutexGuard::new(lock) } }
}

impl rt::Destroy for ConditionalMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalMutexGuard) { ConditionalMutexGuard::destroy(this) }
}

impl ExternalMarkingWorklist {
    pub unsafe fn push(this: *mut Self, object: *mut HeapObjectHeader) {
        let _guard = rt::scoped(ConditionalMutexGuard::new(&raw mut (*this).lock));
        raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::insert(&raw mut (*this).objects.base, object);
    }

    pub unsafe fn contains_atomic(this: *mut Self, object: *mut HeapObjectHeader) -> bool {
        let _guard = rt::scoped(ConditionalMutexGuard::new(&raw mut (*this).lock));
        ne::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(
            &raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::find_mut::<
                *mut HeapObjectHeader,
                *mut HeapObjectHeader,
                (),
                (),
                HashEqHash<*mut HeapObjectHeader>,
            >(&raw mut (*this).objects.base, &raw const object),
            &raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end_mut::<*mut HeapObjectHeader>(
                &raw mut (*this).objects.base,
            ),
        )
    }

    pub unsafe fn extract(ret: *mut FlatHashSetHeapObjectHeader_2, this: *mut Self) {
        let _guard = rt::scoped(ConditionalMutexGuard::new(&raw mut (*this).lock));
        *ret = FlatHashSetHeapObjectHeader_2::new();
        let _extracted = rt::guard(ret);
        swap_mut_4::<
            FlatHashSetHeapObjectHeader_2,
            *mut HeapObjectHeader,
            true,
            HashEqHash<*mut HeapObjectHeader>,
            HashEqEq<*mut HeapObjectHeader>,
        >(ret, &raw mut (*this).objects);
        core::mem::forget(_extracted);
    }

    pub unsafe fn clear(this: *mut Self) {
        raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::clear::<true, 8>(&raw mut (*this).objects.base);
    }

    pub unsafe fn is_empty(this: *mut Self) -> bool {
        raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::empty(&raw const (*this).objects.base)
    }
}

impl MarkingWorklists {
    pub unsafe fn clear_for_testing(this: *mut Self) {
        Worklist::<TraceDescriptor, 512>::clear(&raw mut (*this).marking_worklist);
        ExternalMarkingWorklist::clear(&raw mut (*this).not_fully_constructed_worklist);
        Worklist::<*mut HeapObjectHeader, 16>::clear(&raw mut (*this).previously_not_fully_constructed_worklist);
        Worklist::<*mut HeapObjectHeader, 64>::clear(&raw mut (*this).write_barrier_worklist);
        Worklist::<WeakCallbackItem, 64>::clear(&raw mut (*this).weak_container_callback_worklist);
        Worklist::<WeakCallbackItem, 64>::clear(&raw mut (*this).parallel_weak_callback_worklist);
        Worklist::<WeakCallbackItem, 16>::clear(&raw mut (*this).weak_custom_callback_worklist);
        Worklist::<ConcurrentMarkingBailoutItem, 64>::clear(&raw mut (*this).concurrent_marking_bailout_worklist);
        Worklist::<EphemeronPairItem, 64>::clear(&raw mut (*this).discovered_ephemeron_pairs_worklist);
        Worklist::<EphemeronPairItem, 64>::clear(&raw mut (*this).ephemeron_pairs_for_processing_worklist);
        Worklist::<*mut HeapObjectHeader, 16>::clear(&raw mut (*this).retrace_marked_objects_worklist);
    }
}

impl ExternalMarkingWorklist {
    pub unsafe fn destroy(this: *mut Self) {
        FlatHashSetHeapObjectHeader_2::destroy(&raw mut (*this).objects);
        Mutex::destroy(&raw mut (*this).lock);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marking_worklists.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
