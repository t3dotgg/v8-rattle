// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-state.cc, src/heap/cppgc-internal/marking-state.h

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::eq_wrap_iter_wrap_iter;
use crate::lib::memory::{Delete, UniquePtrWorklistLocal, allocator, make_unique};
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
use crate::src::heap::cppgc_internal::marker::DrainWorklistWithPredicate;
use crate::src::heap::cppgc_internal::marking_worklists::{
    ConcurrentMarkingBailoutItem, EphemeronPairItem, ExternalMarkingWorklist, MarkingWorklists, WeakCallbackItem,
};
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapIsizeBasePage, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetHeapObjectHeader_2;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasePage, RawHashSetIteratorBasePage, ne, ne_3, raw_hash_set_2, raw_hash_set_iterator,
};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::memory_order_;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::concurrent_marker;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_object_header::{EncodedHalf, LoadEncoded};

/// C++ marking implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase {
    pub vptr: *const rt::Table,
    pub heap: *mut HeapBase,
    pub marking_worklist: WorklistLocal<TraceDescriptor, 512>,
    pub not_fully_constructed_worklist: *mut ExternalMarkingWorklist,
}

impl MarkingStateBase {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MarkingStateBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(MARKING_STATE_BASE_VTABLE);
        WorklistLocal::destroy(&raw mut (*this).marking_worklist);
    }

    #[inline(always)]
    pub unsafe fn dyn_publish(this: *mut Self) { ((**(this as *const *const MarkingStateBaseVtable)).publish)(this) }

    #[inline]
    pub unsafe fn marking_worklist(this: *mut Self) -> *mut WorklistLocal<TraceDescriptor, 512> {
        &raw mut (*this).marking_worklist
    }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(this: *mut Self) -> *mut ExternalMarkingWorklist {
        (*this).not_fully_constructed_worklist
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
        destroy: MarkingStateBase::destroy,
        delete: |p0| unsafe {
            MarkingStateBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        publish: MarkingStateBase::publish,
    },
},));

rt::forward!(MarkingStateBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MarkingStateBase {
    #[inline]
    pub unsafe fn new(heap: *mut HeapBase, marking_worklists: *mut MarkingWorklists) -> Self {
        Self {
            vptr: rt::table!(MARKING_STATE_BASE_VTABLE),
            heap,
            marking_worklist: WorklistLocal::new(MarkingWorklists::marking_worklist(marking_worklists)),
            not_fully_constructed_worklist: MarkingWorklists::not_fully_constructed_worklist(marking_worklists),
        }
    }

    #[inline]
    pub unsafe fn mark_and_push_void(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor) {
        rt::dcheck!(!object.is_null());
        let header = HeapObjectHeader::from_object_mut(desc.base_object_payload as *mut rt::c_void);
        rt::dcheck!(desc.callback.is_some());
        if HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(header) {
            ExternalMarkingWorklist::push((*this).not_fully_constructed_worklist, header);
        } else if Self::mark_no_push(this, header) {
            Self::push_marked(this, header, desc);
        }
    }

    #[inline]
    pub unsafe fn mark_no_push(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        // A GC should only mark the objects that belong in its heap.
        rt::dcheck!((*this).heap == BasePage::heap(BasePage::from_payload_mut(header as *mut rt::c_void)));
        // Never mark free space objects. This would e.g. hint to marking a promptly
        // freed backing store.
        // DCHECK(!header.is_free<AccessMode::Atomic>());
        HeapObjectHeader::try_mark_atomic(header)
    }

    #[inline]
    pub unsafe fn mark_and_push(this: *mut Self, header: *mut HeapObjectHeader) {
        if HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(header) {
            ExternalMarkingWorklist::push((*this).not_fully_constructed_worklist, header);
        } else if Self::mark_no_push(this, header) {
            Self::push_marked(
                this,
                header,
                TraceDescriptor {
                    base_object_payload: HeapObjectHeader::object_start(header) as *const rt::c_void,
                    callback: (*GlobalGCInfoTable::gc_info_from_index(HeapObjectHeader::get_gc_info_index::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)))
                    .trace,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn push_marked(this: *mut Self, header: *mut HeapObjectHeader, desc: TraceDescriptor) {
        // DCHECK(header.IsMarked<AccessMode::Atomic>());
        // DCHECK(!header.is_in_construction<AccessMode::Atomic>());
        rt::dcheck!(desc.callback.is_some());
        WorklistLocal::push(&raw mut (*this).marking_worklist, desc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMarkingState {
    pub base: MarkingStateBase,
    pub previously_not_fully_constructed_worklist: WorklistLocal<*mut HeapObjectHeader, 16>,
    pub weak_container_callback_worklist: WorklistLocal<WeakCallbackItem, 64>,
    pub parallel_weak_callback_worklist: WorklistLocal<WeakCallbackItem, 64>,
    pub weak_custom_callback_worklist: WorklistLocal<WeakCallbackItem, 16>,
    pub write_barrier_worklist: WorklistLocal<*mut HeapObjectHeader, 64>,
    pub concurrent_marking_bailout_worklist: WorklistLocal<ConcurrentMarkingBailoutItem, 64>,
    pub discovered_ephemeron_pairs_worklist: WorklistLocal<EphemeronPairItem, 64>,
    pub ephemeron_pairs_for_processing_worklist: WorklistLocal<EphemeronPairItem, 64>,
    pub weak_containers_worklist: *mut ExternalMarkingWorklist,
    /// Existence of the worklist (|movable_slot_worklist| != nullptr) denotes
    /// that compaction is currently enabled and slots must be recorded.
    pub movable_slots_worklist: UniquePtrWorklistLocal,
    pub marked_bytes: usize,
    pub last_marked_bytes: usize,
    pub in_ephemeron_processing: bool,
    pub discovered_new_ephemeron_pairs: bool,
    pub in_atomic_pause: bool,
    pub marked_bytes_map: CachedUnorderedMap<*mut BasePage, isize>,
}

impl BasicMarkingState {
    #[inline]
    pub unsafe fn register_movable_reference(this: *mut Self, slot: *mut *const rt::c_void) {
        if !(*this).movable_slots_worklist.to_bool() {
            return;
        }
        if !CagedHeapBase::is_within_cage(slot as *const rt::c_void) {
            return;
        }
        WorklistLocal::push((*this).movable_slots_worklist.arrow(), slot);
    }

    #[inline]
    pub unsafe fn marked_bytes(this: *const Self) -> usize { (*this).marked_bytes }

    /// Returns marked_bytes() and resets the counter internally, basically
    /// consuming the value of the marked bytes.
    #[inline]
    pub unsafe fn recently_marked_bytes(this: *mut Self) -> usize {
        (*this).marked_bytes.wrapping_sub(exchange_2(&raw mut (*this).last_marked_bytes, (*this).marked_bytes))
    }

    #[inline(always)]
    pub unsafe fn dyn_publish(this: *mut Self) { ((**(this as *const *const BasicMarkingStateVtable)).publish)(this) }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(
        this: *mut Self,
    ) -> *mut WorklistLocal<*mut HeapObjectHeader, 16> {
        &raw mut (*this).previously_not_fully_constructed_worklist
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(this: *mut Self) -> *mut WorklistLocal<WeakCallbackItem, 64> {
        &raw mut (*this).weak_container_callback_worklist
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(this: *mut Self) -> *mut WorklistLocal<WeakCallbackItem, 64> {
        &raw mut (*this).parallel_weak_callback_worklist
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(this: *mut Self) -> *mut WorklistLocal<WeakCallbackItem, 16> {
        &raw mut (*this).weak_custom_callback_worklist
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(this: *mut Self) -> *mut WorklistLocal<*mut HeapObjectHeader, 64> {
        &raw mut (*this).write_barrier_worklist
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(
        this: *mut Self,
    ) -> *mut WorklistLocal<ConcurrentMarkingBailoutItem, 64> {
        &raw mut (*this).concurrent_marking_bailout_worklist
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(
        this: *mut Self,
    ) -> *mut WorklistLocal<EphemeronPairItem, 64> {
        &raw mut (*this).ephemeron_pairs_for_processing_worklist
    }

    #[inline]
    pub unsafe fn did_discover_new_ephemeron_pairs(this: *const Self) -> bool { (*this).discovered_new_ephemeron_pairs }

    #[inline]
    pub unsafe fn reset_did_discover_new_ephemeron_pairs(this: *mut Self) {
        (*this).discovered_new_ephemeron_pairs = false;
    }

    #[inline]
    pub unsafe fn set_in_atomic_pause(this: *mut Self) { (*this).in_atomic_pause = true; }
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
            destroy: BasicMarkingState::destroy,
            delete: |p0| unsafe {
                BasicMarkingState::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            publish: BasicMarkingState::publish,
        },
    },));

impl BasicMarkingState {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn register_weak_reference_if_needed(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: *const rt::c_void,
    ) {
        // Filter out already marked values. The write barrier for WeakMember
        // ensures that any newly set value after this point is kept alive and does
        // not require the callback.
        let header = HeapObjectHeader::from_object(desc.base_object_payload);
        if !HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(header)
            && HeapObjectHeader::is_marked::<{ AccessMode::Atomic as u8 }>(header)
        {
            return;
        }
        WorklistLocal::push(
            &raw mut (*this).parallel_weak_callback_worklist,
            WeakCallbackItem { callback: weak_callback, parameter },
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn register_weak_container_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        rt::dcheck!(callback.is_some());
        WorklistLocal::push(
            &raw mut (*this).weak_container_callback_worklist,
            WeakCallbackItem { callback, parameter: object },
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn register_weak_custom_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        rt::dcheck!(callback.is_some());
        WorklistLocal::push(
            &raw mut (*this).weak_custom_callback_worklist,
            WeakCallbackItem { callback, parameter: object },
        );
    }

    #[inline]
    pub unsafe fn register_weak_container(this: *mut Self, header: *mut HeapObjectHeader) {
        ExternalMarkingWorklist::push((*this).weak_containers_worklist, header);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Weak containers are special in that they may require re-tracing if
    /// reachable through stack, even if the container was already traced before.
    /// process_weak_container records which weak containers were already marked so
    /// that conservative stack scanning knows to retrace them.
    #[inline]
    pub unsafe fn process_weak_container(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        rt::dcheck!(!object.is_null());
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
        if HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(header) {
            ExternalMarkingWorklist::push((*this).base.not_fully_constructed_worklist, header);
            return;
        }
        Self::register_weak_container(this, header);
        // Only mark the container initially. Its buckets will be processed after
        // marking.
        if !MarkingStateBase::mark_no_push(this as *mut MarkingStateBase, header) {
            return;
        }
        // Register final weak processing of the backing store.
        Self::register_weak_container_callback(this, callback, data);
        // Weak containers might not require tracing. In such cases the callback in
        // the TraceDescriptor will be nullptr. For ephemerons the callback will be
        // non-nullptr so that the container is traced and the ephemeron pairs are
        // processed.
        if desc.callback.is_some() {
            MarkingStateBase::push_marked(this as *mut MarkingStateBase, header, desc);
        } else {
            // For weak containers, there's no trace callback and no processing loop to
            // update the marked bytes, hence inline that here.
            Self::account_marked_bytes(this, header);
        }
    }

    #[inline]
    pub unsafe fn process_ephemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
        visitor: *mut Visitor,
    ) {
        // process_ephemeron is not expected to find new ephemerons recursively, which
        // would break the main marking loop.
        rt::dcheck!(!(*this).in_ephemeron_processing);
        (*this).in_ephemeron_processing = true;
        // Keys are considered live even in incremental/concurrent marking settings
        // because the write barrier for WeakMember ensures that any newly set value
        // after this point is kept alive and does not require the callback.
        let key_in_construction =
            HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(HeapObjectHeader::from_object(key));
        let key_considered_as_live: bool = if key_in_construction {
            (*this).in_atomic_pause
        } else {
            HeapObjectHeader::is_marked::<{ AccessMode::Atomic as u8 }>(HeapObjectHeader::from_object(key))
        };
        // DCHECK_IMPLIES(key_in_construction && in_atomic_pause,
        //     HeapObjectHeader::FromObject(key).IsMarked<AccessMode::Atomic>());
        if key_considered_as_live {
            if !value_desc.base_object_payload.is_null() {
                MarkingStateBase::mark_and_push_void(
                    this as *mut MarkingStateBase,
                    value_desc.base_object_payload,
                    value_desc,
                );
            } else {
                // If value_desc.base_object_payload is nullptr, the value is not GCed and
                // should be immediately traced.
                rt::known(value_desc.callback)(visitor, value);
            }
        } else {
            WorklistLocal::push(
                &raw mut (*this).discovered_ephemeron_pairs_worklist,
                EphemeronPairItem { key, value, value_desc },
            );
            (*this).discovered_new_ephemeron_pairs = true;
        }
        (*this).in_ephemeron_processing = false;
    }

    #[inline]
    pub unsafe fn account_marked_bytes(this: *mut Self, header: *const HeapObjectHeader) {
        let marked_bytes: usize = if HeapObjectHeader::is_large_object::<{ AccessMode::Atomic as u8 }>(header) {
            LargePage::payload_size(BasePage::from_payload(header as *const rt::c_void) as *const LargePage)
        } else {
            HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header)
        };
        let base_page = BasePage::from_payload_mut(header as *mut rt::c_void);
        Self::account_marked_bytes_base_page(this, base_page, marked_bytes);
    }

    #[inline]
    pub unsafe fn account_marked_bytes_base_page(this: *mut Self, base_page: *mut BasePage, marked_bytes: usize) {
        (*this).marked_bytes = (*this).marked_bytes.wrapping_add(marked_bytes);
        let p =
            <CachedUnorderedMap<*mut BasePage, isize>>::index(&raw mut (*this).marked_bytes_map, &raw const base_page);
        *p = (*p).wrapping_add(marked_bytes as isize);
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
    pub retrace_marked_objects_worklist: WorklistLocal<*mut HeapObjectHeader, 16>,
}

/// Weak containers are strongly retraced during conservative stack scanning.
/// Stack scanning happens once per GC at the start of the atomic pause.
/// Because the visitor is not retained between GCs, there is no need to clear
/// the set at the end of GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecentlyRetracedWeakContainers {
    pub recently_retraced_cache: vector<*const HeapObjectHeader, allocator<*const HeapObjectHeader>>,
    pub last_used_index: usize,
}

impl RecentlyRetracedWeakContainers {
    pub const MAX_CACHE_SIZE: usize = 8;
}

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        compaction_worklists: *mut CompactionWorklists,
    ) {
        BasicMarkingState::construct(this as *mut BasicMarkingState, heap, marking_worklists, compaction_worklists);
        (*this).base.base.vptr = rt::table!(MUTATOR_MARKING_STATE_VTABLE);
        (*this).recently_retraced_weak_containers = RecentlyRetracedWeakContainers::new();
        (*this).retrace_marked_objects_worklist =
            WorklistLocal::new(MarkingWorklists::retrace_marked_objects_worklist(marking_worklists));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WorklistLocal::destroy(&raw mut (*this).retrace_marked_objects_worklist);
        RecentlyRetracedWeakContainers::destroy(&raw mut (*this).recently_retraced_weak_containers);
        BasicMarkingState::destroy(this as *mut BasicMarkingState);
    }

    #[inline]
    pub unsafe fn mark_no_push(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        MarkingStateBase::mark_no_push(this as *mut MarkingStateBase, header)
    }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(this: *mut Self) -> *mut WorklistLocal<*mut HeapObjectHeader, 16> {
        &raw mut (*this).retrace_marked_objects_worklist
    }
}

impl RecentlyRetracedWeakContainers {
    #[inline]
    pub unsafe fn new() -> Self { Self { recently_retraced_cache: vector::new(), last_used_index: usize::MAX } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).recently_retraced_cache); }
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
            destroy: MutatorMarkingState::destroy,
            delete: |p0| unsafe {
                MutatorMarkingState::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            publish: MutatorMarkingState::publish,
        },
    },));

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn re_trace_marked_weak_container(
        this: *mut Self,
        visitor: *mut Visitor,
        header: *mut HeapObjectHeader,
    ) {
        rt::dcheck!(ExternalMarkingWorklist::contains_atomic((*this).base.weak_containers_worklist, header));
        RecentlyRetracedWeakContainers::insert(&raw mut (*this).recently_retraced_weak_containers, header);
        WorklistLocal::push(Self::retrace_marked_objects_worklist(this), header);
    }

    #[inline]
    pub unsafe fn dynamically_mark_address(this: *mut Self, address: *const u8) {
        let header = BasePage::object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(
            BasePage::from_payload(address as *const rt::c_void),
            address as *mut rt::c_void,
        );
        // DCHECK(!header.is_in_construction());
        if Self::mark_no_push(this, header) {
            WorklistLocal::push(
                &raw mut (*this).base.base.marking_worklist,
                TraceDescriptor {
                    base_object_payload: HeapObjectHeader::object_start(header) as *const rt::c_void,
                    callback: (*GlobalGCInfoTable::gc_info_from_index(HeapObjectHeader::get_gc_info_index::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)))
                    .trace,
                },
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn invoke_weak_roots_callback_if_needed(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: *const rt::c_void,
    ) {
        rt::known(weak_callback)(&LivenessBrokerFactory::create(), parameter);
    }

    #[inline]
    pub unsafe fn is_marked_weak_container(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        let result = ExternalMarkingWorklist::contains_atomic((*this).base.weak_containers_worklist, header)
            && !RecentlyRetracedWeakContainers::contains(&raw const (*this).recently_retraced_weak_containers, header);
        // DCHECK_IMPLIES(result, header.IsMarked<AccessMode::Atomic>());
        // DCHECK_IMPLIES(result, !header.is_in_construction());
        result
    }
}

impl RecentlyRetracedWeakContainers {
    #[inline]
    pub unsafe fn contains(this: *const Self, header: *const HeapObjectHeader) -> bool {
        !eq_wrap_iter_wrap_iter(
            find_wrap_iter(
                vector::begin(&raw const (*this).recently_retraced_cache),
                vector::end(&raw const (*this).recently_retraced_cache),
                &raw const header,
            ),
            vector::end(&raw const (*this).recently_retraced_cache),
        )
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, header: *const HeapObjectHeader) {
        (*this).last_used_index = (*this).last_used_index.wrapping_add(1) % Self::MAX_CACHE_SIZE;
        if vector::size(&raw const (*this).recently_retraced_cache) <= (*this).last_used_index {
            vector::push_back_copy(&raw mut (*this).recently_retraced_cache, header);
        } else {
            *vector::index_mut(&raw mut (*this).recently_retraced_cache, (*this).last_used_index) = header;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingState {
    pub base: BasicMarkingState,
}

impl ConcurrentMarkingState {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        compaction_worklists: *mut CompactionWorklists,
    ) {
        BasicMarkingState::construct(this as *mut BasicMarkingState, heap, marking_worklists, compaction_worklists);
        (*this).base.base.vptr = rt::table!(CONCURRENT_MARKING_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicMarkingState::destroy(this as *mut BasicMarkingState); }

    #[inline]
    pub unsafe fn account_deferred_marked_bytes(this: *mut Self, base_page: *mut BasePage, deferred_bytes: usize) {
        // account_deferred_marked_bytes is called from Trace methods, which are always
        // called after account_marked_bytes, so there should be no underflow here.
        rt::dcheck!(deferred_bytes <= (*this).base.marked_bytes);
        (*this).base.marked_bytes = (*this).base.marked_bytes.wrapping_sub(deferred_bytes);
        let p = <CachedUnorderedMap<*mut BasePage, isize>>::index(
            &raw mut (*this).base.marked_bytes_map,
            &raw const base_page,
        );
        *p = (*p).wrapping_sub(deferred_bytes as isize);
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
    unsafe fn destroy(this: *mut ConcurrentMarkingState) { ConcurrentMarkingState::destroy(this) }
}

pub static CONCURRENT_MARKING_STATE_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkingStateVtable {
            destroy: ConcurrentMarkingState::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkingState::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            publish: |p0| unsafe { BasicMarkingState::publish(p0 as *mut BasicMarkingState) },
        },
    },));

pub unsafe fn drain_worklist_with_predicate_150(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    ) + Copy,
    worklist_local: *mut WorklistLocal<TraceDescriptor, 512>,
    process_worklist_item: impl Fn(*const TraceDescriptor) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope =
        rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = rt::room!(TraceDescriptor);
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(&raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate<const N: u16>(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    ) + Copy,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, N>,
    process_worklist_item: impl Fn(*mut HeapObjectHeader) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope =
        rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = ptr::null_mut::<HeapObjectHeader>();
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate_150_2(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    ) + Copy,
    worklist_local: *mut WorklistLocal<EphemeronPairItem, 64>,
    process_worklist_item: impl Fn(*const EphemeronPairItem) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope =
        rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = rt::room!(EphemeronPairItem);
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(&raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate_30(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    ) + Copy,
    worklist_local: *mut WorklistLocal<ConcurrentMarkingBailoutItem, 64>,
    process_worklist_item: impl Fn(*const ConcurrentMarkingBailoutItem) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope =
        rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 30;
    let mut item = rt::room!(ConcurrentMarkingBailoutItem);
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(&raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 30;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate_750_2(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >,
    ) + Copy,
    worklist_local: *mut WorklistLocal<TraceDescriptor, 512>,
    process_worklist_item: impl Fn(*const TraceDescriptor) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope = rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = rt::room!(TraceDescriptor);
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(&raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate_750<const N: u16>(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >,
    ) + Copy,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, N>,
    process_worklist_item: impl Fn(*mut HeapObjectHeader) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope = rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = ptr::null_mut::<HeapObjectHeader>();
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

pub unsafe fn drain_worklist_with_predicate_750_3(
    should_yield: impl Fn() -> bool + Copy,
    create_stats_scope: impl Fn(
        *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >,
    ) + Copy,
    worklist_local: *mut WorklistLocal<EphemeronPairItem, 64>,
    process_worklist_item: impl Fn(*const EphemeronPairItem) + Copy,
) -> bool {
    if WorklistLocal::is_local_and_global_empty(worklist_local) {
        return true;
    }
    if should_yield() {
        return false;
    }
    let mut stats_scope = rt::room!(InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>);
    create_stats_scope(&raw mut stats_scope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = rt::room!(EphemeronPairItem);
    while WorklistLocal::pop(worklist_local, &raw mut item) {
        process_worklist_item(&raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if should_yield() {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

rt::forward!(*mut WorklistLocal<TraceDescriptor, 512> as DrainWorklistWithPredicate<*const TraceDescriptor, 150>: drain_worklist_with_predicate(should_yield: impl Fn() -> bool + Copy, create_stats_scope: impl Fn(*mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>) + Copy, worklist_local: Self, process_worklist_item: impl Fn(*const TraceDescriptor) + Copy) -> bool = drain_worklist_with_predicate_150);

impl<const N: u16> DrainWorklistWithPredicate<*mut HeapObjectHeader, 150>
    for *mut WorklistLocal<*mut HeapObjectHeader, N>
{
    #[inline(always)]
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(
            *mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
        ) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(*mut HeapObjectHeader) + Copy,
    ) -> bool {
        drain_worklist_with_predicate::<N>(should_yield, create_stats_scope, worklist_local, process_worklist_item)
    }
}

rt::forward!(*mut WorklistLocal<EphemeronPairItem, 64> as DrainWorklistWithPredicate<*const EphemeronPairItem, 150>: drain_worklist_with_predicate(should_yield: impl Fn() -> bool + Copy, create_stats_scope: impl Fn(*mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>) + Copy, worklist_local: Self, process_worklist_item: impl Fn(*const EphemeronPairItem) + Copy) -> bool = drain_worklist_with_predicate_150_2);
rt::forward!(*mut WorklistLocal<ConcurrentMarkingBailoutItem, 64> as DrainWorklistWithPredicate<*const ConcurrentMarkingBailoutItem, 30>: drain_worklist_with_predicate(should_yield: impl Fn() -> bool + Copy, create_stats_scope: impl Fn(*mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>) + Copy, worklist_local: Self, process_worklist_item: impl Fn(*const ConcurrentMarkingBailoutItem) + Copy) -> bool = drain_worklist_with_predicate_30);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut WorklistLocal<TraceDescriptor, 512> as concurrent_marker::DrainWorklistWithPredicate<*const TraceDescriptor>: drain_worklist_with_predicate(should_yield: impl Fn() -> bool + Copy, create_stats_scope: impl Fn(*mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>) + Copy, worklist_local: Self, process_worklist_item: impl Fn(*const TraceDescriptor) + Copy) -> bool = drain_worklist_with_predicate_750_2);

#[cfg(not(feature = "libv8.so"))]
impl<const N: u16> concurrent_marker::DrainWorklistWithPredicate<*mut HeapObjectHeader>
    for *mut WorklistLocal<*mut HeapObjectHeader, N>
{
    #[inline(always)]
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(
            *mut InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >,
        ) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(*mut HeapObjectHeader) + Copy,
    ) -> bool {
        drain_worklist_with_predicate_750::<N>(should_yield, create_stats_scope, worklist_local, process_worklist_item)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut WorklistLocal<EphemeronPairItem, 64> as concurrent_marker::DrainWorklistWithPredicate<*const EphemeronPairItem>: drain_worklist_with_predicate(should_yield: impl Fn() -> bool + Copy, create_stats_scope: impl Fn(*mut InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>) + Copy, worklist_local: Self, process_worklist_item: impl Fn(*const EphemeronPairItem) + Copy) -> bool = drain_worklist_with_predicate_750_3);

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn dynamically_trace_marked_object<const MODE: u8>(visitor: *mut Visitor, header: *const HeapObjectHeader)
where
    HeapObjectHeader: LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>,
{
    // DCHECK(!header.is_in_construction<mode>());
    // DCHECK(header.IsMarked<AccessMode::Atomic>());
    HeapObjectHeader::trace_impl::<MODE>(header, visitor);
}

impl MarkingStateBase {
    pub unsafe fn publish(this: *mut Self) { WorklistLocal::publish(&raw mut (*this).marking_worklist); }
}

impl BasicMarkingState {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        compaction_worklists: *mut CompactionWorklists,
    ) {
        *(this as *mut MarkingStateBase) = MarkingStateBase::new(heap, marking_worklists);
        (*this).base.vptr = rt::table!(BASIC_MARKING_STATE_VTABLE);
        (*this).previously_not_fully_constructed_worklist =
            WorklistLocal::new(MarkingWorklists::previously_not_fully_constructed_worklist(marking_worklists));
        (*this).weak_container_callback_worklist =
            WorklistLocal::new(MarkingWorklists::weak_container_callback_worklist(marking_worklists));
        (*this).parallel_weak_callback_worklist =
            WorklistLocal::new(MarkingWorklists::parallel_weak_callback_worklist(marking_worklists));
        (*this).weak_custom_callback_worklist =
            WorklistLocal::new(MarkingWorklists::weak_custom_callback_worklist(marking_worklists));
        (*this).write_barrier_worklist =
            WorklistLocal::new(MarkingWorklists::write_barrier_worklist(marking_worklists));
        (*this).concurrent_marking_bailout_worklist =
            WorklistLocal::new(MarkingWorklists::concurrent_marking_bailout_worklist(marking_worklists));
        (*this).discovered_ephemeron_pairs_worklist =
            WorklistLocal::new(MarkingWorklists::discovered_ephemeron_pairs_worklist(marking_worklists));
        (*this).ephemeron_pairs_for_processing_worklist =
            WorklistLocal::new(MarkingWorklists::ephemeron_pairs_for_processing_worklist(marking_worklists));
        (*this).weak_containers_worklist = MarkingWorklists::weak_containers_worklist(marking_worklists);
        (*this).movable_slots_worklist = UniquePtrWorklistLocal::new();
        (*this).marked_bytes = 0;
        (*this).last_marked_bytes = 0;
        (*this).in_ephemeron_processing = false;
        (*this).discovered_new_ephemeron_pairs = false;
        (*this).in_atomic_pause = false;
        (*this).marked_bytes_map = CachedUnorderedMap::new();
        if !compaction_worklists.is_null() {
            UniquePtrWorklistLocal::assign_move_unique_ptr(
                &raw mut (*this).movable_slots_worklist,
                &mut rt::scoped(make_unique::<_, UniquePtrWorklistLocal>(WorklistLocal::new(
                    CompactionWorklists::movable_slots_worklist(compaction_worklists),
                )))
                .0,
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BASIC_MARKING_STATE_VTABLE);
        rt::dcheck!((*this).last_marked_bytes == (*this).marked_bytes);
        CachedUnorderedMap::destroy(&raw mut (*this).marked_bytes_map);
        UniquePtrWorklistLocal::destroy_2::<()>(&raw mut (*this).movable_slots_worklist);
        WorklistLocal::destroy(&raw mut (*this).ephemeron_pairs_for_processing_worklist);
        WorklistLocal::destroy(&raw mut (*this).discovered_ephemeron_pairs_worklist);
        WorklistLocal::destroy(&raw mut (*this).concurrent_marking_bailout_worklist);
        WorklistLocal::destroy(&raw mut (*this).write_barrier_worklist);
        WorklistLocal::destroy(&raw mut (*this).weak_custom_callback_worklist);
        WorklistLocal::destroy(&raw mut (*this).parallel_weak_callback_worklist);
        WorklistLocal::destroy(&raw mut (*this).weak_container_callback_worklist);
        WorklistLocal::destroy(&raw mut (*this).previously_not_fully_constructed_worklist);
        MarkingStateBase::destroy(this as *mut MarkingStateBase);
    }

    pub unsafe fn publish(this: *mut Self) {
        MarkingStateBase::publish(this as *mut MarkingStateBase);
        WorklistLocal::publish(&raw mut (*this).previously_not_fully_constructed_worklist);
        WorklistLocal::publish(&raw mut (*this).weak_container_callback_worklist);
        WorklistLocal::publish(&raw mut (*this).parallel_weak_callback_worklist);
        WorklistLocal::publish(&raw mut (*this).weak_custom_callback_worklist);
        WorklistLocal::publish(&raw mut (*this).write_barrier_worklist);
        WorklistLocal::publish(&raw mut (*this).concurrent_marking_bailout_worklist);
        WorklistLocal::publish(&raw mut (*this).discovered_ephemeron_pairs_worklist);
        WorklistLocal::publish(&raw mut (*this).ephemeron_pairs_for_processing_worklist);
        if (*this).movable_slots_worklist.to_bool() {
            WorklistLocal::publish((*this).movable_slots_worklist.arrow());
        }
        {
            let mut range = rt::room!(FlatHashMapIsizeBasePage);
            <CachedUnorderedMap<*mut BasePage, isize>>::take(&raw mut range, &raw mut (*this).marked_bytes_map);
            let _range = rt::guard(&raw mut range);
            let mut begin = RawHashSetBasePage::begin(&raw mut range.base.base);
            let end = RawHashSetBasePage::end::<map_slot_type<*mut BasePage, isize>>(&raw mut range.base.base);
            while ne_3(&raw const begin, &raw const end) {
                let entry = RawHashSetIteratorBasePage::deref::<
                    *mut pair<*mut BasePage, isize>,
                    FlatHashMapPolicy<*mut BasePage, isize>,
                >(&raw const begin) as *const pair<*mut BasePage, isize>;
                BasePage::increment_marked_bytes((*entry).first, (*entry).second as usize);
                RawHashSetIteratorBasePage::inc(&raw mut begin);
            }
        }
    }
}

impl MutatorMarkingState {
    /// Moves objects in not_fully_constructed_worklist to
    /// previously_not_full_constructed_worklists.
    pub unsafe fn flush_not_fully_constructed_objects(this: *mut Self) {
        let mut objects = rt::room!(FlatHashSetHeapObjectHeader_2);
        ExternalMarkingWorklist::extract(&raw mut objects, (*this).base.base.not_fully_constructed_worklist);
        let _objects = rt::guard(&raw mut objects);
        let mut begin = raw_hash_set_2::begin_mut::<*mut HeapObjectHeader>(&raw mut objects.base);
        let end = raw_hash_set_2::end_mut::<*mut HeapObjectHeader>(&raw mut objects.base);
        while ne(&raw const begin, &raw const end) {
            let object = *raw_hash_set_iterator::deref::<*const *mut HeapObjectHeader>(&raw const begin);
            if Self::mark_no_push(this, object) {
                WorklistLocal::push(&raw mut (*this).base.previously_not_fully_constructed_worklist, object);
            }
            raw_hash_set_iterator::inc(&raw mut begin);
        }
    }

    /// Moves ephemeron pairs in discovered_ephemeron_pairs_worklist to
    /// ephemeron_pairs_for_processing_worklist.
    pub unsafe fn flush_discovered_ephemeron_pairs(this: *mut Self) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector((*this).base.base.heap),
            StatsCollectorScopeId::MarkFlushEphemerons,
        ));
        WorklistLocal::publish(&raw mut (*this).base.discovered_ephemeron_pairs_worklist);
        if !WorklistLocal::is_global_empty(&raw const (*this).base.discovered_ephemeron_pairs_worklist) {
            WorklistLocal::merge(
                &raw mut (*this).base.ephemeron_pairs_for_processing_worklist,
                &raw mut (*this).base.discovered_ephemeron_pairs_worklist,
            );
        }
    }

    pub unsafe fn publish(this: *mut Self) {
        BasicMarkingState::publish(this as *mut BasicMarkingState);
        WorklistLocal::publish(&raw mut (*this).retrace_marked_objects_worklist);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marking_state.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
