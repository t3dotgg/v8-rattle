// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.cc, src/heap/cppgc-internal/marking-worklists.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::utility::swap_mut_heap_object_header;
use crate::src::heap::base::worklist::Worklist;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetHeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne_2;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists {
    pub marking_worklist: Worklist<TraceDescriptor, 512>,
    pub not_fully_constructed_worklist: ExternalMarkingWorklist,
    pub previously_not_fully_constructed_worklist: Worklist<Ptr<HeapObjectHeader>, 16>,
    pub write_barrier_worklist: Worklist<Ptr<HeapObjectHeader>, 64>,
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
    pub retrace_marked_objects_worklist: Worklist<Ptr<HeapObjectHeader>, 16>,
}

impl MarkingWorklists {
    #[inline]
    pub unsafe fn construct(&self) {
        self.marking_worklist.construct();
        self.not_fully_constructed_worklist.construct();
        self.previously_not_fully_constructed_worklist.construct();
        self.write_barrier_worklist.construct();
        self.weak_container_callback_worklist.construct();
        self.weak_custom_callback_worklist.construct();
        self.parallel_weak_callback_worklist.construct();
        self.concurrent_marking_bailout_worklist.construct();
        self.discovered_ephemeron_pairs_worklist.construct();
        self.ephemeron_pairs_for_processing_worklist.construct();
        self.weak_containers_worklist.construct();
        self.retrace_marked_objects_worklist.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.retrace_marked_objects_worklist.destroy();
        self.weak_containers_worklist.destroy();
        self.ephemeron_pairs_for_processing_worklist.destroy();
        self.discovered_ephemeron_pairs_worklist.destroy();
        self.concurrent_marking_bailout_worklist.destroy();
        self.parallel_weak_callback_worklist.destroy();
        self.weak_custom_callback_worklist.destroy();
        self.weak_container_callback_worklist.destroy();
        self.write_barrier_worklist.destroy();
        self.previously_not_fully_constructed_worklist.destroy();
        self.not_fully_constructed_worklist.destroy();
        self.marking_worklist.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMarkingWorklist {
    pub lock: Mutex,
    pub objects: FlatHashSetHeapObjectHeader,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackItem {
    pub callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
    pub parameter: Ptr<rt::c_void>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingBailoutItem {
    pub parameter: Ptr<rt::c_void>,
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    pub bailedout_size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairItem {
    pub key: Ptr<rt::c_void>,
    pub value: Ptr<rt::c_void>,
    pub value_desc: TraceDescriptor,
}

impl ExternalMarkingWorklist {
    #[inline]
    pub unsafe fn construct(&self) {
        self.lock.construct();
        self.m().objects = FlatHashSetHeapObjectHeader::new();
    }
}

impl MarkingWorklists {
    pub const MUTATOR_THREAD_ID: i32 = 0;

    #[inline]
    pub unsafe fn marking_worklist(&self) -> Ptr<Worklist<TraceDescriptor, 512>> { self.marking_worklist.p() }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(&self) -> Ptr<ExternalMarkingWorklist> {
        self.not_fully_constructed_worklist.p()
    }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(&self) -> Ptr<Worklist<Ptr<HeapObjectHeader>, 16>> {
        self.previously_not_fully_constructed_worklist.p()
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(&self) -> Ptr<Worklist<Ptr<HeapObjectHeader>, 64>> {
        self.write_barrier_worklist.p()
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(&self) -> Ptr<Worklist<WeakCallbackItem, 64>> {
        self.weak_container_callback_worklist.p()
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(&self) -> Ptr<Worklist<WeakCallbackItem, 64>> {
        self.parallel_weak_callback_worklist.p()
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(&self) -> Ptr<Worklist<WeakCallbackItem, 16>> {
        self.weak_custom_callback_worklist.p()
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(&self) -> Ptr<Worklist<ConcurrentMarkingBailoutItem, 64>> {
        self.concurrent_marking_bailout_worklist.p()
    }

    #[inline]
    pub unsafe fn discovered_ephemeron_pairs_worklist(&self) -> Ptr<Worklist<EphemeronPairItem, 64>> {
        self.discovered_ephemeron_pairs_worklist.p()
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(&self) -> Ptr<Worklist<EphemeronPairItem, 64>> {
        self.ephemeron_pairs_for_processing_worklist.p()
    }

    #[inline]
    pub unsafe fn weak_containers_worklist(&self) -> Ptr<ExternalMarkingWorklist> { self.weak_containers_worklist.p() }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(&self) -> Ptr<Worklist<Ptr<HeapObjectHeader>, 16>> {
        self.retrace_marked_objects_worklist.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalMutexGuard {
    pub guard: MutexGuard,
}

impl ConditionalMutexGuard {
    #[inline]
    pub unsafe fn destroy(&self) { self.guard.destroy(); }

    #[inline]
    pub unsafe fn new(lock: Ptr<Mutex>) -> Self { Self { guard: MutexGuard::new(lock) } }
}

impl rt::Destroy for ConditionalMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalMutexGuard) { ConditionalMutexGuard::destroy(&*this) }
}

impl ExternalMarkingWorklist {
    pub unsafe fn push(&self, object: Ptr<HeapObjectHeader>) {
        // DCHECK_NOT_NULL(object);
        let _guard = rt::scoped(ConditionalMutexGuard::new(self.lock.p()));
        self.objects.insert_heap_object_header(object);
    }

    pub unsafe fn contains_atomic(&self, object: Ptr<HeapObjectHeader>) -> bool {
        let _guard = rt::scoped(ConditionalMutexGuard::new(self.lock.p()));
        ne_2(
            Ptr::to(
                &mut self
                    .objects
                    .find_mut::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, HashEqHash<Ptr<HeapObjectHeader>>>(
                        object.p(),
                    ),
            ),
            Ptr::to(&mut self.objects.end_mut::<Ptr<HeapObjectHeader>>()),
        )
    }

    pub unsafe fn extract(&self, ret: Ptr<FlatHashSetHeapObjectHeader>) {
        let _guard = rt::scoped(ConditionalMutexGuard::new(self.lock.p()));
        *ret.m() = FlatHashSetHeapObjectHeader::new();
        let _extracted = rt::guard(ret);
        swap_mut_heap_object_header(ret, self.objects.p());
        // DCHECK(objects.empty());
        core::mem::forget(_extracted);
    }

    pub unsafe fn clear(&self) { self.objects.clear::<true, 8, 8>(); }

    pub unsafe fn is_empty(&self) -> bool { self.objects.empty() }
}

impl MarkingWorklists {
    pub unsafe fn clear_for_testing(&self) {
        self.marking_worklist.clear();
        self.not_fully_constructed_worklist.clear();
        self.previously_not_fully_constructed_worklist.clear();
        self.write_barrier_worklist.clear();
        self.weak_container_callback_worklist.clear();
        self.parallel_weak_callback_worklist.clear();
        self.weak_custom_callback_worklist.clear();
        self.concurrent_marking_bailout_worklist.clear();
        self.discovered_ephemeron_pairs_worklist.clear();
        self.ephemeron_pairs_for_processing_worklist.clear();
        self.retrace_marked_objects_worklist.clear();
    }
}

impl ExternalMarkingWorklist {
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.is_empty());
        self.objects.destroy();
        self.lock.destroy();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marking_worklists.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
