// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.cc, src/heap/cppgc-internal/marking-worklists.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__utility::swap::swap_1038;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_5efe7, raw_hash_set_b627,
};
use crate::src::heap::base::worklist::{
    Worklist_ConcurrentMarkingBailoutItem_64, Worklist_EphemeronPairItem_64, Worklist_HeapObjectHeader_ptr_16,
    Worklist_HeapObjectHeader_ptr_64, Worklist_TraceDescriptor_512, Worklist_WeakCallbackItem_16,
    Worklist_WeakCallbackItem_64,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_c5c4;

impl MarkingWorklists {
    pub unsafe fn ClearForTesting(this: *mut Self) {
        Worklist_TraceDescriptor_512::Clear(&raw mut (*this).marking_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::Clear_0(&raw mut (*this).not_fully_constructed_worklist_);
        Worklist_HeapObjectHeader_ptr_16::Clear(&raw mut (*this).previously_not_fully_constructed_worklist_);
        Worklist_HeapObjectHeader_ptr_64::Clear(&raw mut (*this).write_barrier_worklist_);
        Worklist_WeakCallbackItem_64::Clear(&raw mut (*this).weak_container_callback_worklist_);
        Worklist_WeakCallbackItem_64::Clear(&raw mut (*this).parallel_weak_callback_worklist_);
        Worklist_WeakCallbackItem_16::Clear(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist_ConcurrentMarkingBailoutItem_64::Clear(&raw mut (*this).concurrent_marking_bailout_worklist_);
        Worklist_EphemeronPairItem_64::Clear(&raw mut (*this).discovered_ephemeron_pairs_worklist_);
        Worklist_EphemeronPairItem_64::Clear(&raw mut (*this).ephemeron_pairs_for_processing_worklist_);
        Worklist_HeapObjectHeader_ptr_16::Clear(&raw mut (*this).retrace_marked_objects_worklist_);
    }
}

impl MarkingWorklists_ExternalMarkingWorklist {
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_set_c5c4::dtor(&raw mut (*this).objects_);
        Mutex::dtor(&raw mut (*this).lock_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists {
    pub marking_worklist_: Worklist_TraceDescriptor_512,
    pub not_fully_constructed_worklist_: MarkingWorklists_ExternalMarkingWorklist,
    pub previously_not_fully_constructed_worklist_: Worklist_HeapObjectHeader_ptr_16,
    pub write_barrier_worklist_: Worklist_HeapObjectHeader_ptr_64,
    // Hold weak callbacks for weak containers (e.g. containers with WeakMembers).
    pub weak_container_callback_worklist_: Worklist_WeakCallbackItem_64,
    // Hold weak custom callbacks (e.g. for containers with UntracedMembers).
    pub weak_custom_callback_worklist_: Worklist_WeakCallbackItem_16,
    // Hold weak callbacks which can invoke on main or worker thread (used for
    // regular WeakMember).
    pub parallel_weak_callback_worklist_: Worklist_WeakCallbackItem_64,
    pub concurrent_marking_bailout_worklist_: Worklist_ConcurrentMarkingBailoutItem_64,
    pub discovered_ephemeron_pairs_worklist_: Worklist_EphemeronPairItem_64,
    pub ephemeron_pairs_for_processing_worklist_: Worklist_EphemeronPairItem_64,
    pub weak_containers_worklist_: MarkingWorklists_ExternalMarkingWorklist,
    pub retrace_marked_objects_worklist_: Worklist_HeapObjectHeader_ptr_16,
}

impl MarkingWorklists {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Worklist_TraceDescriptor_512::ctor(&raw mut (*this).marking_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::ctor(&raw mut (*this).not_fully_constructed_worklist_);
        Worklist_HeapObjectHeader_ptr_16::ctor(&raw mut (*this).previously_not_fully_constructed_worklist_);
        Worklist_HeapObjectHeader_ptr_64::ctor(&raw mut (*this).write_barrier_worklist_);
        Worklist_WeakCallbackItem_64::ctor(&raw mut (*this).weak_container_callback_worklist_);
        Worklist_WeakCallbackItem_16::ctor(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist_WeakCallbackItem_64::ctor(&raw mut (*this).parallel_weak_callback_worklist_);
        Worklist_ConcurrentMarkingBailoutItem_64::ctor(&raw mut (*this).concurrent_marking_bailout_worklist_);
        Worklist_EphemeronPairItem_64::ctor(&raw mut (*this).discovered_ephemeron_pairs_worklist_);
        Worklist_EphemeronPairItem_64::ctor(&raw mut (*this).ephemeron_pairs_for_processing_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::ctor(&raw mut (*this).weak_containers_worklist_);
        Worklist_HeapObjectHeader_ptr_16::ctor(&raw mut (*this).retrace_marked_objects_worklist_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Worklist_HeapObjectHeader_ptr_16::dtor(&raw mut (*this).retrace_marked_objects_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::dtor(&raw mut (*this).weak_containers_worklist_);
        Worklist_EphemeronPairItem_64::dtor(&raw mut (*this).ephemeron_pairs_for_processing_worklist_);
        Worklist_EphemeronPairItem_64::dtor(&raw mut (*this).discovered_ephemeron_pairs_worklist_);
        Worklist_ConcurrentMarkingBailoutItem_64::dtor(&raw mut (*this).concurrent_marking_bailout_worklist_);
        Worklist_WeakCallbackItem_64::dtor(&raw mut (*this).parallel_weak_callback_worklist_);
        Worklist_WeakCallbackItem_16::dtor(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist_WeakCallbackItem_64::dtor(&raw mut (*this).weak_container_callback_worklist_);
        Worklist_HeapObjectHeader_ptr_64::dtor(&raw mut (*this).write_barrier_worklist_);
        Worklist_HeapObjectHeader_ptr_16::dtor(&raw mut (*this).previously_not_fully_constructed_worklist_);
        MarkingWorklists_ExternalMarkingWorklist::dtor(&raw mut (*this).not_fully_constructed_worklist_);
        Worklist_TraceDescriptor_512::dtor(&raw mut (*this).marking_worklist_);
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
        (*this).objects_ = flat_hash_set_c5c4::new();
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
    pub unsafe fn marking_worklist(this: *mut Self) -> *mut Worklist_TraceDescriptor_512 {
        &raw mut (*this).marking_worklist_
    }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(this: *mut Self) -> *mut MarkingWorklists_ExternalMarkingWorklist {
        &raw mut (*this).not_fully_constructed_worklist_
    }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_16 {
        &raw mut (*this).previously_not_fully_constructed_worklist_
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_64 {
        &raw mut (*this).write_barrier_worklist_
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(this: *mut Self) -> *mut Worklist_WeakCallbackItem_64 {
        &raw mut (*this).weak_container_callback_worklist_
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(this: *mut Self) -> *mut Worklist_WeakCallbackItem_64 {
        &raw mut (*this).parallel_weak_callback_worklist_
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(this: *mut Self) -> *mut Worklist_WeakCallbackItem_16 {
        &raw mut (*this).weak_custom_callback_worklist_
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(
        this: *mut Self,
    ) -> *mut Worklist_ConcurrentMarkingBailoutItem_64 {
        &raw mut (*this).concurrent_marking_bailout_worklist_
    }

    #[inline]
    pub unsafe fn discovered_ephemeron_pairs_worklist(this: *mut Self) -> *mut Worklist_EphemeronPairItem_64 {
        &raw mut (*this).discovered_ephemeron_pairs_worklist_
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(this: *mut Self) -> *mut Worklist_EphemeronPairItem_64 {
        &raw mut (*this).ephemeron_pairs_for_processing_worklist_
    }

    #[inline]
    pub unsafe fn weak_containers_worklist(this: *mut Self) -> *mut MarkingWorklists_ExternalMarkingWorklist {
        &raw mut (*this).weak_containers_worklist_
    }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(this: *mut Self) -> *mut Worklist_HeapObjectHeader_ptr_16 {
        &raw mut (*this).retrace_marked_objects_worklist_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1 {
    pub guard_: MutexGuard,
}

impl rt::Destroy for MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1) {
        MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::dtor(this)
    }
}

impl MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutexGuard::dtor(&raw mut (*this).guard_); }

    #[inline]
    pub unsafe fn new(lock: *mut Mutex) -> Self { Self { guard_: MutexGuard::new(lock) } }
}

impl MarkingWorklists_ExternalMarkingWorklist {
    pub unsafe fn Push_1(this: *mut Self, object: *mut HeapObjectHeader) {
        let _guard =
            rt::scoped(MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::new(&raw mut (*this).lock_));
        raw_hash_set_b627::insert(&raw mut (*this).objects_.base, object);
    }

    pub unsafe fn Contains_1(this: *mut Self, object: *mut HeapObjectHeader) -> bool {
        let _guard =
            rt::scoped(MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::new(&raw mut (*this).lock_));
        container_internal_op_ne_iterator_ref_iterator_ref_5efe7(
            &raw_hash_set_b627::find_HeapObjectHeader_ptr(&raw mut (*this).objects_.base, &raw const object),
            &raw_hash_set_b627::end(&raw mut (*this).objects_.base),
        )
    }

    pub unsafe fn Extract_1(ret: *mut flat_hash_set_c5c4, this: *mut Self) {
        let _guard =
            rt::scoped(MarkingWorklists_ExternalMarkingWorklist_ConditionalMutexGuard_1::new(&raw mut (*this).lock_));
        *ret = flat_hash_set_c5c4::new();
        let _extracted = rt::guard(ret);
        swap_1038(ret, &raw mut (*this).objects_);
        _extracted.forget();
    }

    pub unsafe fn Clear_0(this: *mut Self) { raw_hash_set_b627::clear(&raw mut (*this).objects_.base); }

    pub unsafe fn IsEmpty_0(this: *mut Self) -> bool { raw_hash_set_b627::empty(&raw const (*this).objects_.base) }
}
