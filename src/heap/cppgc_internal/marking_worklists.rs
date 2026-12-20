// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.cc, src/heap/cppgc-internal/marking-worklists.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::copies::lib::__utility::swap::swap_1038;
use crate::src::heap::base::worklist::Worklist;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_c5c4};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
};

impl MarkingWorklists {
    pub unsafe fn ClearForTesting(this: *mut Self) {
        Worklist::<TraceDescriptor, 512>::Clear(&raw mut (*this).marking_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::Clear_0(&raw mut (*this).not_fully_constructed_worklist_);
        Worklist::<*mut HeapObjectHeader, 16>::Clear(&raw mut (*this).previously_not_fully_constructed_worklist_);
        Worklist::<*mut HeapObjectHeader, 64>::Clear(&raw mut (*this).write_barrier_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 64>::Clear(&raw mut (*this).weak_container_callback_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 64>::Clear(&raw mut (*this).parallel_weak_callback_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 16>::Clear(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::Clear(
            &raw mut (*this).concurrent_marking_bailout_worklist_,
        );
        Worklist::<MarkingWorklists_EphemeronPairItem, 64>::Clear(
            &raw mut (*this).discovered_ephemeron_pairs_worklist_,
        );
        Worklist::<MarkingWorklists_EphemeronPairItem, 64>::Clear(
            &raw mut (*this).ephemeron_pairs_for_processing_worklist_,
        );
        Worklist::<*mut HeapObjectHeader, 16>::Clear(&raw mut (*this).retrace_marked_objects_worklist_);
    }
}

impl MarkingWorklists_ExternalMarkingWorklist {
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_set_c5c4::absl_dtor_9d6e1(&raw mut (*this).objects_);
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists {
    pub marking_worklist_: Worklist<TraceDescriptor, 512>,
    pub not_fully_constructed_worklist_: MarkingWorklists_ExternalMarkingWorklist,
    pub previously_not_fully_constructed_worklist_: Worklist<*mut HeapObjectHeader, 16>,
    pub write_barrier_worklist_: Worklist<*mut HeapObjectHeader, 64>,
    /// Hold weak callbacks for weak containers (e.g. containers with WeakMembers).
    pub weak_container_callback_worklist_: Worklist<MarkingWorklists_WeakCallbackItem, 64>,
    /// Hold weak custom callbacks (e.g. for containers with UntracedMembers).
    pub weak_custom_callback_worklist_: Worklist<MarkingWorklists_WeakCallbackItem, 16>,
    /// Hold weak callbacks which can invoke on main or worker thread (used for
    /// regular WeakMember).
    pub parallel_weak_callback_worklist_: Worklist<MarkingWorklists_WeakCallbackItem, 64>,
    pub concurrent_marking_bailout_worklist_: Worklist<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>,
    pub discovered_ephemeron_pairs_worklist_: Worklist<MarkingWorklists_EphemeronPairItem, 64>,
    pub ephemeron_pairs_for_processing_worklist_: Worklist<MarkingWorklists_EphemeronPairItem, 64>,
    pub weak_containers_worklist_: MarkingWorklists_ExternalMarkingWorklist,
    pub retrace_marked_objects_worklist_: Worklist<*mut HeapObjectHeader, 16>,
}

impl MarkingWorklists {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Worklist::<TraceDescriptor, 512>::ctor(&raw mut (*this).marking_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::ctor(&raw mut (*this).not_fully_constructed_worklist_);
        Worklist::<*mut HeapObjectHeader, 16>::ctor(&raw mut (*this).previously_not_fully_constructed_worklist_);
        Worklist::<*mut HeapObjectHeader, 64>::ctor(&raw mut (*this).write_barrier_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 64>::ctor(&raw mut (*this).weak_container_callback_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 16>::ctor(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 64>::ctor(&raw mut (*this).parallel_weak_callback_worklist_);
        Worklist::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::ctor(
            &raw mut (*this).concurrent_marking_bailout_worklist_,
        );
        Worklist::<MarkingWorklists_EphemeronPairItem, 64>::ctor(&raw mut (*this).discovered_ephemeron_pairs_worklist_);
        Worklist::<MarkingWorklists_EphemeronPairItem, 64>::ctor(
            &raw mut (*this).ephemeron_pairs_for_processing_worklist_,
        );
        MarkingWorklists_ExternalMarkingWorklist::ctor(&raw mut (*this).weak_containers_worklist_);
        Worklist::<*mut HeapObjectHeader, 16>::ctor(&raw mut (*this).retrace_marked_objects_worklist_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Worklist::<*mut HeapObjectHeader, 16>::dtor(&raw mut (*this).retrace_marked_objects_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::dtor(&raw mut (*this).weak_containers_worklist_);
        Worklist::<MarkingWorklists_EphemeronPairItem, 64>::dtor(
            &raw mut (*this).ephemeron_pairs_for_processing_worklist_,
        );
        Worklist::<MarkingWorklists_EphemeronPairItem, 64>::dtor(&raw mut (*this).discovered_ephemeron_pairs_worklist_);
        Worklist::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::dtor(
            &raw mut (*this).concurrent_marking_bailout_worklist_,
        );
        Worklist::<MarkingWorklists_WeakCallbackItem, 64>::dtor(&raw mut (*this).parallel_weak_callback_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 16>::dtor(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist::<MarkingWorklists_WeakCallbackItem, 64>::dtor(&raw mut (*this).weak_container_callback_worklist_);
        Worklist::<*mut HeapObjectHeader, 64>::dtor(&raw mut (*this).write_barrier_worklist_);
        Worklist::<*mut HeapObjectHeader, 16>::dtor(&raw mut (*this).previously_not_fully_constructed_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::dtor(&raw mut (*this).not_fully_constructed_worklist_);
        Worklist::<TraceDescriptor, 512>::dtor(&raw mut (*this).marking_worklist_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_ExternalMarkingWorklist {
    pub lock_: Mutex,
    pub objects_: flat_hash_set_c5c4,
}

impl MarkingWorklists_ExternalMarkingWorklist {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).objects_ = flat_hash_set_c5c4::absl_new_5aaa5();
    }
}

impl MarkingWorklists {
    pub const kMutatorThreadId: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_WeakCallbackItem {
    pub callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
    pub parameter: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_ConcurrentMarkingBailoutItem {
    pub parameter: *const rt::c_void,
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    pub bailedout_size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_EphemeronPairItem {
    pub key: *const rt::c_void,
    pub value: *const rt::c_void,
    pub value_desc: TraceDescriptor,
}

impl MarkingWorklists {
    #[inline]
    pub unsafe fn marking_worklist(this: *mut Self) -> *mut Worklist<TraceDescriptor, 512> {
        &raw mut (*this).marking_worklist_
    }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(this: *mut Self) -> *mut MarkingWorklists_ExternalMarkingWorklist {
        &raw mut (*this).not_fully_constructed_worklist_
    }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(
        this: *mut Self,
    ) -> *mut Worklist<*mut HeapObjectHeader, 16> {
        &raw mut (*this).previously_not_fully_constructed_worklist_
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(this: *mut Self) -> *mut Worklist<*mut HeapObjectHeader, 64> {
        &raw mut (*this).write_barrier_worklist_
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(
        this: *mut Self,
    ) -> *mut Worklist<MarkingWorklists_WeakCallbackItem, 64> {
        &raw mut (*this).weak_container_callback_worklist_
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(
        this: *mut Self,
    ) -> *mut Worklist<MarkingWorklists_WeakCallbackItem, 64> {
        &raw mut (*this).parallel_weak_callback_worklist_
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(
        this: *mut Self,
    ) -> *mut Worklist<MarkingWorklists_WeakCallbackItem, 16> {
        &raw mut (*this).weak_custom_callback_worklist_
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(
        this: *mut Self,
    ) -> *mut Worklist<MarkingWorklists_ConcurrentMarkingBailoutItem, 64> {
        &raw mut (*this).concurrent_marking_bailout_worklist_
    }

    #[inline]
    pub unsafe fn discovered_ephemeron_pairs_worklist(
        this: *mut Self,
    ) -> *mut Worklist<MarkingWorklists_EphemeronPairItem, 64> {
        &raw mut (*this).discovered_ephemeron_pairs_worklist_
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(
        this: *mut Self,
    ) -> *mut Worklist<MarkingWorklists_EphemeronPairItem, 64> {
        &raw mut (*this).ephemeron_pairs_for_processing_worklist_
    }

    #[inline]
    pub unsafe fn weak_containers_worklist(this: *mut Self) -> *mut MarkingWorklists_ExternalMarkingWorklist {
        &raw mut (*this).weak_containers_worklist_
    }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(this: *mut Self) -> *mut Worklist<*mut HeapObjectHeader, 16> {
        &raw mut (*this).retrace_marked_objects_worklist_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1 {
    pub guard_: LockGuard<Mutex>,
}

impl rt::Destroy for MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1) {
        MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::dtor(this)
    }
}

impl MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).guard_); }

    #[inline]
    pub unsafe fn new(lock: *mut Mutex) -> Self { Self { guard_: LockGuard::<Mutex>::new(lock) } }
}

impl MarkingWorklists_ExternalMarkingWorklist {
    pub unsafe fn Push_1(this: *mut Self, object: *mut HeapObjectHeader) {
        let _guard =
            rt::scoped(MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::new(&raw mut (*this).lock_));
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_insert_HeapObjectHeader_ptr_3141_5a020(&raw mut (*this).objects_.base, object);
    }

    pub unsafe fn Contains_1(this: *mut Self, object: *mut HeapObjectHeader) -> bool {
        let _guard =
            rt::scoped(MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::new(&raw mut (*this).lock_));
        container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(&container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_find_T_3509_8cf2b(&raw mut (*this).objects_.base, &raw const object), &container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<*mut HeapObjectHeader>(&raw mut (*this).objects_.base))
    }

    pub unsafe fn Extract_1(ret: *mut flat_hash_set_c5c4, this: *mut Self) {
        let _guard =
            rt::scoped(MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::new(&raw mut (*this).lock_));
        *ret = flat_hash_set_c5c4::absl_new_5aaa5();
        let _extracted = rt::guard(ret);
        swap_1038(ret, &raw mut (*this).objects_);
        core::mem::forget(_extracted);
    }

    pub unsafe fn Clear_0(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_clear_c62d9(&raw mut (*this).objects_.base);
    }

    pub unsafe fn IsEmpty_0(this: *mut Self) -> bool {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::empty(
            &raw const (*this).objects_.base,
        )
    }
}
