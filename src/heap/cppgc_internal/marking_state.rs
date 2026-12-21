// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-state.cc, src/heap/cppgc-internal/marking-state.h

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::find_ptr_ptr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{UniquePtrWorklistLocal, allocator, make_unique};
use crate::lib::utility::{exchange_2, pair};
use crate::lib::vector::vector;
use crate::src::heap::base::cached_unordered_map::CachedUnorderedMap;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::marking_worklists::{
    ConcurrentMarkingBailoutItem, EphemeronPairItem, ExternalMarkingWorklist, MarkingWorklists, WeakCallbackItem,
};
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapIsizeBasePage, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetHeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetBasePage, ne_2, ne_3};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::memory_order_;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::concurrent_marker::DrainWorklistWithPredicate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_object_header::{EncodedHalf, LoadEncoded};
#[cfg(feature = "libv8.so")]
use crate::src::heap::cppgc_internal::marker::DrainWorklistWithPredicate;

/// C++ marking implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<HeapBase>,
    pub marking_worklist: WorklistLocal<TraceDescriptor, 512>,
    pub not_fully_constructed_worklist: Ptr<ExternalMarkingWorklist>,
}

impl MarkingStateBase {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MarkingStateBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MARKING_STATE_BASE_VTABLE));
        self.marking_worklist.destroy();
    }

    #[inline(always)]
    pub unsafe fn dyn_publish(&self) { ((*self.p().cast::<Ptr<MarkingStateBaseVtable>>()).publish)(self.p().raw()) }

    #[inline]
    pub unsafe fn marking_worklist(&self) -> Ptr<WorklistLocal<TraceDescriptor, 512>> { self.marking_worklist.p() }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(&self) -> Ptr<ExternalMarkingWorklist> {
        self.not_fully_constructed_worklist
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBaseVtable {
    pub destroy: unsafe fn(*mut MarkingStateBase),
    pub delete: unsafe fn(*mut MarkingStateBase),
    pub publish: unsafe fn(*mut MarkingStateBase),
}

pub static MARKING_STATE_BASE_VTABLE: rt::Const<(rt::VTable<MarkingStateBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingStateBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        publish: |p0| unsafe { (*p0).publish() },
    },
},));

impl MarkingStateBase {
    #[inline]
    pub unsafe fn new(heap: Ptr<HeapBase>, marking_worklists: Ptr<MarkingWorklists>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(MARKING_STATE_BASE_VTABLE)),
            heap,
            marking_worklist: WorklistLocal::new(marking_worklists.marking_worklist()),
            not_fully_constructed_worklist: marking_worklists.not_fully_constructed_worklist(),
        }
    }

    #[inline]
    pub unsafe fn mark_and_push_void(&self, object: Ptr<rt::c_void>, desc: TraceDescriptor) {
        rt::dcheck!(!object.is_null());
        let header = HeapObjectHeader::from_object_mut(desc.base_object_payload);
        rt::dcheck!(desc.callback.is_some());
        if header.is_in_construction::<{ AccessMode::Atomic as u8 }>() {
            self.not_fully_constructed_worklist.push(header);
        } else if self.mark_no_push(header) {
            self.push_marked(header, desc);
        }
    }

    #[inline]
    pub unsafe fn mark_no_push(&self, header: Ptr<HeapObjectHeader>) -> bool {
        // A GC should only mark the objects that belong in its heap.
        rt::dcheck!(self.heap == BasePage::from_payload_mut(header.cast()).heap());
        // Never mark free space objects. This would e.g. hint to marking a promptly
        // freed backing store.
        // DCHECK(!header.is_free<AccessMode::Atomic>());
        header.try_mark_atomic()
    }

    #[inline]
    pub unsafe fn mark_and_push(&self, header: Ptr<HeapObjectHeader>) {
        if header.is_in_construction::<{ AccessMode::Atomic as u8 }>() {
            self.not_fully_constructed_worklist.push(header);
        } else if self.mark_no_push(header) {
            self.push_marked(
                header,
                TraceDescriptor {
                    base_object_payload: header.object_start().cast(),
                    callback: GlobalGCInfoTable::gc_info_from_index(
                        header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(),
                    )
                    .trace,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn push_marked(&self, header: Ptr<HeapObjectHeader>, desc: TraceDescriptor) {
        // DCHECK(header.is_marked<AccessMode::Atomic>());
        // DCHECK(!header.is_in_construction<AccessMode::Atomic>());
        rt::dcheck!(desc.callback.is_some());
        self.marking_worklist.push(desc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMarkingState {
    pub base: MarkingStateBase,
    pub previously_not_fully_constructed_worklist: WorklistLocal<Ptr<HeapObjectHeader>, 16>,
    pub weak_container_callback_worklist: WorklistLocal<WeakCallbackItem, 64>,
    pub parallel_weak_callback_worklist: WorklistLocal<WeakCallbackItem, 64>,
    pub weak_custom_callback_worklist: WorklistLocal<WeakCallbackItem, 16>,
    pub write_barrier_worklist: WorklistLocal<Ptr<HeapObjectHeader>, 64>,
    pub concurrent_marking_bailout_worklist: WorklistLocal<ConcurrentMarkingBailoutItem, 64>,
    pub discovered_ephemeron_pairs_worklist: WorklistLocal<EphemeronPairItem, 64>,
    pub ephemeron_pairs_for_processing_worklist: WorklistLocal<EphemeronPairItem, 64>,
    pub weak_containers_worklist: Ptr<ExternalMarkingWorklist>,
    /// Existence of the worklist (|movable_slot_worklist| != nullptr) denotes
    /// that compaction is currently enabled and slots must be recorded.
    pub movable_slots_worklist: UniquePtrWorklistLocal,
    pub marked_bytes: usize,
    pub last_marked_bytes: usize,
    pub in_ephemeron_processing: bool,
    pub discovered_new_ephemeron_pairs: bool,
    pub in_atomic_pause: bool,
    pub marked_bytes_map: CachedUnorderedMap<Ptr<BasePage>, isize>,
}

rt::derives!(BasicMarkingState, base: MarkingStateBase);

impl BasicMarkingState {
    #[inline]
    pub unsafe fn register_movable_reference(&self, slot: Ptr<Ptr<rt::c_void>>) {
        if !self.movable_slots_worklist.to_bool() {
            return;
        }
        if !CagedHeapBase::is_within_cage(slot.cast()) {
            return;
        }
        self.movable_slots_worklist.arrow().push(slot);
    }

    #[inline]
    pub unsafe fn marked_bytes(&self) -> usize { self.marked_bytes }

    /// Returns marked_bytes() and resets the counter internally, basically
    /// consuming the value of the marked bytes.
    #[inline]
    pub unsafe fn recently_marked_bytes(&self) -> usize {
        self.marked_bytes.wrapping_sub(exchange_2(self.last_marked_bytes.p(), self.marked_bytes))
    }

    #[inline(always)]
    pub unsafe fn dyn_publish(&self) { ((*self.p().cast::<Ptr<BasicMarkingStateVtable>>()).publish)(self.p().raw()) }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(&self) -> Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 16>> {
        self.previously_not_fully_constructed_worklist.p()
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(&self) -> Ptr<WorklistLocal<WeakCallbackItem, 64>> {
        self.weak_container_callback_worklist.p()
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(&self) -> Ptr<WorklistLocal<WeakCallbackItem, 64>> {
        self.parallel_weak_callback_worklist.p()
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(&self) -> Ptr<WorklistLocal<WeakCallbackItem, 16>> {
        self.weak_custom_callback_worklist.p()
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(&self) -> Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 64>> {
        self.write_barrier_worklist.p()
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(&self) -> Ptr<WorklistLocal<ConcurrentMarkingBailoutItem, 64>> {
        self.concurrent_marking_bailout_worklist.p()
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(&self) -> Ptr<WorklistLocal<EphemeronPairItem, 64>> {
        self.ephemeron_pairs_for_processing_worklist.p()
    }

    #[inline]
    pub unsafe fn did_discover_new_ephemeron_pairs(&self) -> bool { self.discovered_new_ephemeron_pairs }

    #[inline]
    pub unsafe fn reset_did_discover_new_ephemeron_pairs(&self) { self.m().discovered_new_ephemeron_pairs = false; }

    #[inline]
    pub unsafe fn set_in_atomic_pause(&self) { self.m().in_atomic_pause = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMarkingStateVtable {
    pub destroy: unsafe fn(*mut BasicMarkingState),
    pub delete: unsafe fn(*mut BasicMarkingState),
    pub publish: unsafe fn(*mut BasicMarkingState),
}

pub static BASIC_MARKING_STATE_VTABLE: rt::Const<(rt::VTable<BasicMarkingStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BasicMarkingStateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            publish: |p0| unsafe { (*p0).publish() },
        },
    },));

impl BasicMarkingState {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn register_weak_reference_if_needed(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: Ptr<rt::c_void>,
    ) {
        // Filter out already marked values. The write barrier for WeakMember
        // ensures that any newly set value after this point is kept alive and does
        // not require the callback.
        let header = HeapObjectHeader::from_object(desc.base_object_payload);
        if !header.is_in_construction::<{ AccessMode::Atomic as u8 }>()
            && header.is_marked::<{ AccessMode::Atomic as u8 }>()
        {
            return;
        }
        self.parallel_weak_callback_worklist.push(WeakCallbackItem { callback: weak_callback, parameter });
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn register_weak_container_callback(
        &self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(callback.is_some());
        self.weak_container_callback_worklist.push(WeakCallbackItem { callback, parameter: object });
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn register_weak_custom_callback(
        &self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(callback.is_some());
        self.weak_custom_callback_worklist.push(WeakCallbackItem { callback, parameter: object });
    }

    #[inline]
    pub unsafe fn register_weak_container(&self, header: Ptr<HeapObjectHeader>) {
        self.weak_containers_worklist.push(header);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Weak containers are special in that they may require re-tracing if
    /// reachable through stack, even if the container was already traced before.
    /// process_weak_container records which weak containers were already marked so
    /// that conservative stack scanning knows to retrace them.
    #[inline]
    pub unsafe fn process_weak_container(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(!object.is_null());
        let header = HeapObjectHeader::from_object_mut(object);
        if header.is_in_construction::<{ AccessMode::Atomic as u8 }>() {
            self.not_fully_constructed_worklist.push(header);
            return;
        }
        self.register_weak_container(header);
        // Only mark the container initially. Its buckets will be processed after
        // marking.
        if !self.mark_no_push(header) {
            return;
        }
        // Register final weak processing of the backing store.
        self.register_weak_container_callback(callback, data);
        // Weak containers might not require tracing. In such cases the callback in
        // the TraceDescriptor will be nullptr. For ephemerons the callback will be
        // non-nullptr so that the container is traced and the ephemeron pairs are
        // processed.
        if desc.callback.is_some() {
            self.push_marked(header, desc);
        } else {
            // For weak containers, there's no trace callback and no processing loop to
            // update the marked bytes, hence inline that here.
            self.account_marked_bytes(header);
        }
    }

    #[inline]
    pub unsafe fn process_ephemeron(
        &self,
        key: Ptr<rt::c_void>,
        value: Ptr<rt::c_void>,
        value_desc: TraceDescriptor,
        visitor: Ptr<Visitor>,
    ) {
        // process_ephemeron is not expected to find new ephemerons recursively, which
        // would break the main marking loop.
        rt::dcheck!(!self.in_ephemeron_processing);
        self.m().in_ephemeron_processing = true;
        // Keys are considered live even in incremental/concurrent marking settings
        // because the write barrier for WeakMember ensures that any newly set value
        // after this point is kept alive and does not require the callback.
        let key_in_construction =
            HeapObjectHeader::from_object(key).is_in_construction::<{ AccessMode::Atomic as u8 }>();
        let key_considered_as_live: bool = if key_in_construction {
            self.in_atomic_pause
        } else {
            HeapObjectHeader::from_object(key).is_marked::<{ AccessMode::Atomic as u8 }>()
        };
        // DCHECK_IMPLIES(key_in_construction && in_atomic_pause,
        //     HeapObjectHeader::FromObject(key).is_marked<AccessMode::Atomic>());
        if key_considered_as_live {
            if !value_desc.base_object_payload.is_null() {
                self.mark_and_push_void(value_desc.base_object_payload, value_desc);
            } else {
                // If value_desc.base_object_payload is nullptr, the value is not GCed and
                // should be immediately traced.
                rt::known(value_desc.callback)(visitor.raw(), value.raw());
            }
        } else {
            self.discovered_ephemeron_pairs_worklist.push(EphemeronPairItem { key, value, value_desc });
            self.m().discovered_new_ephemeron_pairs = true;
        }
        self.m().in_ephemeron_processing = false;
    }

    #[inline]
    pub unsafe fn account_marked_bytes(&self, header: Ptr<HeapObjectHeader>) {
        let marked_bytes: usize = if header.is_large_object::<{ AccessMode::Atomic as u8 }>() {
            BasePage::from_payload(header.cast()).cast::<LargePage>().payload_size()
        } else {
            header.allocated_size::<{ AccessMode::Atomic as u8 }>()
        };
        let base_page = BasePage::from_payload_mut(header.cast());
        self.account_marked_bytes_base_page(base_page, marked_bytes);
    }

    #[inline]
    pub unsafe fn account_marked_bytes_base_page(&self, base_page: Ptr<BasePage>, marked_bytes: usize) {
        self.m().marked_bytes = self.marked_bytes.wrapping_add(marked_bytes);
        let p = self.marked_bytes_map.index(base_page.p());
        *p.m() = (*p).wrapping_add(marked_bytes as isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingState {
    pub base: BasicMarkingState,
    /// Weak containers are strongly retraced during conservative stack scanning.
    /// Stack scanning happens once per GC at the start of the atomic pause.
    /// Because the visitor is not retained between GCs, there is no need to clear
    /// the set at the end of GC.
    pub recently_retraced_weak_containers: RecentlyRetracedWeakContainers,
    pub retrace_marked_objects_worklist: WorklistLocal<Ptr<HeapObjectHeader>, 16>,
}

rt::derives!(MutatorMarkingState, base: BasicMarkingState);

/// Weak containers are strongly retraced during conservative stack scanning.
/// Stack scanning happens once per GC at the start of the atomic pause.
/// Because the visitor is not retained between GCs, there is no need to clear
/// the set at the end of GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecentlyRetracedWeakContainers {
    pub recently_retraced_cache: vector<Ptr<HeapObjectHeader>, allocator<Ptr<HeapObjectHeader>>>,
    pub last_used_index: usize,
}

impl RecentlyRetracedWeakContainers {
    pub const MAX_CACHE_SIZE: usize = 8;
}

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_worklists: Ptr<MarkingWorklists>,
        compaction_worklists: Ptr<CompactionWorklists>,
    ) {
        BasicMarkingState::construct(self, heap, marking_worklists, compaction_worklists);
        self.m().vptr = Ptr::new(rt::table!(MUTATOR_MARKING_STATE_VTABLE));
        self.m().recently_retraced_weak_containers = RecentlyRetracedWeakContainers::new();
        self.m().retrace_marked_objects_worklist =
            WorklistLocal::new(marking_worklists.retrace_marked_objects_worklist());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.retrace_marked_objects_worklist.destroy();
        self.recently_retraced_weak_containers.destroy();
        BasicMarkingState::destroy(self);
    }

    #[inline]
    pub unsafe fn mark_no_push(&self, header: Ptr<HeapObjectHeader>) -> bool {
        MarkingStateBase::mark_no_push(self, header)
    }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(&self) -> Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 16>> {
        self.retrace_marked_objects_worklist.p()
    }
}

impl RecentlyRetracedWeakContainers {
    #[inline]
    pub unsafe fn new() -> Self { Self { recently_retraced_cache: vector::new(), last_used_index: usize::MAX } }

    #[inline]
    pub unsafe fn destroy(&self) { self.recently_retraced_cache.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingStateVtable {
    pub destroy: unsafe fn(*mut MutatorMarkingState),
    pub delete: unsafe fn(*mut MutatorMarkingState),
    pub publish: unsafe fn(*mut MutatorMarkingState),
}

pub static MUTATOR_MARKING_STATE_VTABLE: rt::Const<(rt::VTable<MutatorMarkingStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MutatorMarkingStateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            publish: |p0| unsafe { (*p0).publish() },
        },
    },));

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn re_trace_marked_weak_container(&self, visitor: Ptr<Visitor>, header: Ptr<HeapObjectHeader>) {
        rt::dcheck!(self.weak_containers_worklist.contains_atomic(header));
        self.recently_retraced_weak_containers.insert(header);
        self.retrace_marked_objects_worklist().push(header);
    }

    #[inline]
    pub unsafe fn dynamically_mark_address(&self, address: Ptr<u8>) {
        let header = BasePage::from_payload(address.cast())
            .object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(address.cast());
        // DCHECK(!header.is_in_construction());
        if self.mark_no_push(header) {
            self.marking_worklist.push(TraceDescriptor {
                base_object_payload: header.object_start().cast(),
                callback: GlobalGCInfoTable::gc_info_from_index(
                    header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(),
                )
                .trace,
            });
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn invoke_weak_roots_callback_if_needed(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: Ptr<rt::c_void>,
    ) {
        rt::known(weak_callback)(Ptr::to(&mut LivenessBrokerFactory::create()).raw(), parameter.raw());
    }

    #[inline]
    pub unsafe fn is_marked_weak_container(&self, header: Ptr<HeapObjectHeader>) -> bool {
        let result = self.weak_containers_worklist.contains_atomic(header)
            && !self.recently_retraced_weak_containers.contains(header);
        // DCHECK_IMPLIES(result, header.is_marked<AccessMode::Atomic>());
        // DCHECK_IMPLIES(result, !header.is_in_construction());
        result
    }
}

impl RecentlyRetracedWeakContainers {
    #[inline]
    pub unsafe fn contains(&self, header: Ptr<HeapObjectHeader>) -> bool {
        !eq_wrap_iter(
            find_ptr_ptr::<_, *const HeapObjectHeader>(
                self.recently_retraced_cache.begin(),
                self.recently_retraced_cache.end(),
                header.p(),
            ),
            self.recently_retraced_cache.end(),
        )
    }

    #[inline]
    pub unsafe fn insert(&self, header: Ptr<HeapObjectHeader>) {
        self.m().last_used_index = self.last_used_index.wrapping_add(1) % Self::MAX_CACHE_SIZE;
        if self.recently_retraced_cache.size() <= self.last_used_index {
            self.recently_retraced_cache.push_back_copy(header);
        } else {
            *self.recently_retraced_cache.index_mut(self.last_used_index).m() = header;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingState {
    pub base: BasicMarkingState,
}

rt::derives!(ConcurrentMarkingState, base: BasicMarkingState);

impl ConcurrentMarkingState {
    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_worklists: Ptr<MarkingWorklists>,
        compaction_worklists: Ptr<CompactionWorklists>,
    ) {
        BasicMarkingState::construct(self, heap, marking_worklists, compaction_worklists);
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_MARKING_STATE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BasicMarkingState::destroy(self); }

    #[inline]
    pub unsafe fn account_deferred_marked_bytes(&self, base_page: Ptr<BasePage>, deferred_bytes: usize) {
        // account_deferred_marked_bytes is called from Trace methods, which are always
        // called after account_marked_bytes, so there should be no underflow here.
        rt::dcheck!(deferred_bytes <= self.marked_bytes);
        self.m().marked_bytes = self.marked_bytes.wrapping_sub(deferred_bytes);
        let p = self.marked_bytes_map.index(base_page.p());
        *p.m() = (*p).wrapping_sub(deferred_bytes as isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingStateVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingState),
    pub delete: unsafe fn(*mut ConcurrentMarkingState),
    pub publish: unsafe fn(*mut ConcurrentMarkingState),
}

impl rt::Destroy for ConcurrentMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentMarkingState) { ConcurrentMarkingState::destroy(&*this) }
}

pub static CONCURRENT_MARKING_STATE_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkingStateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            publish: |p0| unsafe { Ptr::new(p0 as *mut BasicMarkingState).publish() },
        },
    },));

pub unsafe fn drain_worklist_with_predicate<
    const DEADLINE_CHECK_INTERVAL: usize,
    const N: u32,
    T: Copy,
    U: Copy,
    const M: u16,
>(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
    worklist_local: Ptr<WorklistLocal<U, M>>,
    process_worklist_item: impl Fn(Ptr<U>) + Copy,
) -> bool
where
    InternalScope<{ TraceCategory::Disabled as u32 }, N, T>: rt::Destroy,
{
    if worklist_local.is_local_and_global_empty() {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope = rt::room::<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>();
    create_stats_scope(stats_scope.p());
    let _stats_scope = rt::guard(stats_scope.p());
    let mut processed_callback_count: usize = DEADLINE_CHECK_INTERVAL;
    let mut item = rt::room::<U>();
    while worklist_local.pop(item.p()) {
        process_worklist_item(item.p());
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = DEADLINE_CHECK_INTERVAL;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate_2<
    const DEADLINE_CHECK_INTERVAL: usize,
    const N: u32,
    T: Copy,
    const M: u16,
>(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
    worklist_local: Ptr<WorklistLocal<Ptr<HeapObjectHeader>, M>>,
    process_worklist_item: impl Fn(Ptr<HeapObjectHeader>) + Copy,
) -> bool
where
    InternalScope<{ TraceCategory::Disabled as u32 }, N, T>: rt::Destroy,
{
    if worklist_local.is_local_and_global_empty() {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope = rt::room::<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>();
    create_stats_scope(stats_scope.p());
    let _stats_scope = rt::guard(stats_scope.p());
    let mut processed_callback_count: usize = DEADLINE_CHECK_INTERVAL;
    let mut item = Ptr::<HeapObjectHeader>::null();
    while worklist_local.pop(item.p()) {
        process_worklist_item(item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = DEADLINE_CHECK_INTERVAL;
        }
    }
    true
}

impl<const N: u32, T: Copy, const M: usize> DrainWorklistWithPredicate<N, T, TraceDescriptor, M>
    for Ptr<WorklistLocal<TraceDescriptor, 512>>
where
    InternalScope<{ TraceCategory::Disabled as u32 }, N, T>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(Ptr<TraceDescriptor>) + Copy,
    ) -> bool {
        drain_worklist_with_predicate::<M, N, T, TraceDescriptor, 512>(
            should_yield,
            create_stats_scope,
            worklist_local,
            process_worklist_item,
        )
    }
}

impl<const N: u32, T: Copy, const M: usize> DrainWorklistWithPredicate<N, T, EphemeronPairItem, M>
    for Ptr<WorklistLocal<EphemeronPairItem, 64>>
where
    InternalScope<{ TraceCategory::Disabled as u32 }, N, T>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(Ptr<EphemeronPairItem>) + Copy,
    ) -> bool {
        drain_worklist_with_predicate::<M, N, T, EphemeronPairItem, 64>(
            should_yield,
            create_stats_scope,
            worklist_local,
            process_worklist_item,
        )
    }
}

rt::forward!(Ptr<WorklistLocal<ConcurrentMarkingBailoutItem, 64>> as DrainWorklistWithPredicate<{ ScopeContext::MutatorThread as u32 }, StatsCollectorScopeId, ConcurrentMarkingBailoutItem, 30>: drain_worklist_with_predicate(should_yield: impl Fn() -> bool + Copy, create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>>) + Copy, worklist_local: Self, process_worklist_item: impl Fn(Ptr<ConcurrentMarkingBailoutItem>) + Copy) -> bool = drain_worklist_with_predicate::<30, { ScopeContext::MutatorThread as u32 }, StatsCollectorScopeId, ConcurrentMarkingBailoutItem, 64>);

impl<const N: u32, T: Copy, const DEADLINE_CHECK_INTERVAL: usize, const M: u16>
    DrainWorklistWithPredicate<N, T, HeapObjectHeader, DEADLINE_CHECK_INTERVAL>
    for Ptr<WorklistLocal<Ptr<HeapObjectHeader>, M>>
where
    InternalScope<{ TraceCategory::Disabled as u32 }, N, T>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(Ptr<HeapObjectHeader>) + Copy,
    ) -> bool {
        drain_worklist_with_predicate_2::<DEADLINE_CHECK_INTERVAL, N, T, M>(
            should_yield,
            create_stats_scope,
            worklist_local,
            process_worklist_item,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn dynamically_trace_marked_object<const MODE: u8>(visitor: Ptr<Visitor>, header: Ptr<HeapObjectHeader>)
where
    HeapObjectHeader: LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>,
{
    // DCHECK(!header.is_in_construction<mode>());
    // DCHECK(header.is_marked<AccessMode::Atomic>());
    header.trace_impl::<MODE>(visitor);
}

impl MarkingStateBase {
    pub unsafe fn publish(&self) { self.marking_worklist.publish(); }
}

impl BasicMarkingState {
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_worklists: Ptr<MarkingWorklists>,
        compaction_worklists: Ptr<CompactionWorklists>,
    ) {
        *self.p().cast::<MarkingStateBase>().m() = MarkingStateBase::new(heap, marking_worklists);
        self.m().vptr = Ptr::new(rt::table!(BASIC_MARKING_STATE_VTABLE));
        self.m().previously_not_fully_constructed_worklist =
            WorklistLocal::new(marking_worklists.previously_not_fully_constructed_worklist());
        self.m().weak_container_callback_worklist =
            WorklistLocal::new(marking_worklists.weak_container_callback_worklist());
        self.m().parallel_weak_callback_worklist =
            WorklistLocal::new(marking_worklists.parallel_weak_callback_worklist());
        self.m().weak_custom_callback_worklist = WorklistLocal::new(marking_worklists.weak_custom_callback_worklist());
        self.m().write_barrier_worklist = WorklistLocal::new(marking_worklists.write_barrier_worklist());
        self.m().concurrent_marking_bailout_worklist =
            WorklistLocal::new(marking_worklists.concurrent_marking_bailout_worklist());
        self.m().discovered_ephemeron_pairs_worklist =
            WorklistLocal::new(marking_worklists.discovered_ephemeron_pairs_worklist());
        self.m().ephemeron_pairs_for_processing_worklist =
            WorklistLocal::new(marking_worklists.ephemeron_pairs_for_processing_worklist());
        self.m().weak_containers_worklist = marking_worklists.weak_containers_worklist();
        self.m().movable_slots_worklist = UniquePtrWorklistLocal::new();
        self.m().marked_bytes = 0;
        self.m().last_marked_bytes = 0;
        self.m().in_ephemeron_processing = false;
        self.m().discovered_new_ephemeron_pairs = false;
        self.m().in_atomic_pause = false;
        self.m().marked_bytes_map = <CachedUnorderedMap<Ptr<BasePage>, isize>>::new();
        if !compaction_worklists.is_null() {
            self.movable_slots_worklist.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorklistLocal>(WorklistLocal::new(
                    compaction_worklists.movable_slots_worklist(),
                )))
                .0,
            ));
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BASIC_MARKING_STATE_VTABLE));
        rt::dcheck!(self.last_marked_bytes == self.marked_bytes);
        self.marked_bytes_map.destroy();
        self.movable_slots_worklist.destroy::<(), (), (), ()>();
        self.ephemeron_pairs_for_processing_worklist.destroy();
        self.discovered_ephemeron_pairs_worklist.destroy();
        self.concurrent_marking_bailout_worklist.destroy();
        self.write_barrier_worklist.destroy();
        self.weak_custom_callback_worklist.destroy();
        self.parallel_weak_callback_worklist.destroy();
        self.weak_container_callback_worklist.destroy();
        self.previously_not_fully_constructed_worklist.destroy();
        MarkingStateBase::destroy(self);
    }

    pub unsafe fn publish(&self) {
        MarkingStateBase::publish(self);
        self.previously_not_fully_constructed_worklist.publish();
        self.weak_container_callback_worklist.publish();
        self.parallel_weak_callback_worklist.publish();
        self.weak_custom_callback_worklist.publish();
        self.write_barrier_worklist.publish();
        self.concurrent_marking_bailout_worklist.publish();
        self.discovered_ephemeron_pairs_worklist.publish();
        self.ephemeron_pairs_for_processing_worklist.publish();
        if self.movable_slots_worklist.to_bool() {
            self.movable_slots_worklist.arrow().publish();
        }
        rt::object!(FlatHashMapIsizeBasePage, mut range = self.marked_bytes_map.take());
        let begin = RawHashSetBasePage::begin(&range);
        let end = RawHashSetBasePage::end::<map_slot_type<Ptr<BasePage>, isize>>(&range);
        while ne_3(begin.p(), end.p()) {
            let entry = begin.deref::<pair<Ptr<BasePage>, isize>, FlatHashMapPolicy<Ptr<BasePage>, isize>>();
            entry.first.increment_marked_bytes(entry.second as usize);
            begin.inc();
        }
    }
}

impl MutatorMarkingState {
    /// Moves objects in not_fully_constructed_worklist to
    /// previously_not_full_constructed_worklists.
    pub unsafe fn flush_not_fully_constructed_objects(&self) {
        rt::object!(FlatHashSetHeapObjectHeader, mut objects = self.not_fully_constructed_worklist.extract());
        let begin = objects.begin_mut::<Ptr<HeapObjectHeader>>();
        let end = objects.end_mut::<Ptr<HeapObjectHeader>>();
        while ne_2(begin.p(), end.p()) {
            let object = *begin.deref::<Ptr<HeapObjectHeader>>();
            if self.mark_no_push(object) {
                self.previously_not_fully_constructed_worklist.push(object);
            }
            begin.inc();
        }
    }

    /// Moves ephemeron pairs in discovered_ephemeron_pairs_worklist to
    /// ephemeron_pairs_for_processing_worklist.
    pub unsafe fn flush_discovered_ephemeron_pairs(&self) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap.stats_collector(), StatsCollectorScopeId::MarkFlushEphemerons
        ));
        self.discovered_ephemeron_pairs_worklist.publish();
        if !self.discovered_ephemeron_pairs_worklist.is_global_empty() {
            self.ephemeron_pairs_for_processing_worklist.merge(self.discovered_ephemeron_pairs_worklist.p());
        }
    }

    pub unsafe fn publish(&self) {
        BasicMarkingState::publish(self);
        self.retrace_marked_objects_worklist.publish();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marking_state.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
