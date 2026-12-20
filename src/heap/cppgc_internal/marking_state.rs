// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-state.cc, src/heap/cppgc-internal/marking-state.h

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_1f82b;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Local_73533, make_unique_T_712};
use crate::lib::__utility::exchange::__Cr_exchange_T_T_42_637ed;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_const_HeapObjectHeader_ptr;
use crate::src::base::hashing::hash;
use crate::src::copies::lib::__algorithm::find::find_c203;
use crate::src::heap::base::cached_unordered_map::CachedUnorderedMap;
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::concurrent_marker::{
    ConcurrentMarkingTask_ProcessWorklists_Lambda_117, ConcurrentMarkingTask_ProcessWorklists_Lambda_131,
    ConcurrentMarkingTask_ProcessWorklists_Lambda_151, ConcurrentMarkingTask_ProcessWorklists_Lambda_166,
    DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34, DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_39,
    DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34, DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_39,
    DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34, DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_39,
    DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34, DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_39,
};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::marker::{
    DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70,
    DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_74,
    DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70,
    DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_74,
    DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70,
    DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_74,
    DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70,
    DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_74,
    DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70,
    DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_74,
    DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70,
    DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_74,
    MarkerBase_ProcessWorklistsWithDeadline_Lambda_673, MarkerBase_ProcessWorklistsWithDeadline_Lambda_687,
    MarkerBase_ProcessWorklistsWithDeadline_Lambda_699, MarkerBase_ProcessWorklistsWithDeadline_Lambda_714,
    MarkerBase_ProcessWorklistsWithDeadline_Lambda_727, MarkerBase_ProcessWorklistsWithDeadline_Lambda_743,
};
use crate::src::heap::cppgc_internal::marking_worklists::{
    MarkingWorklists, MarkingWorklists_ConcurrentMarkingBailoutItem, MarkingWorklists_EphemeronPairItem,
    MarkingWorklists_ExternalMarkingWorklist, MarkingWorklists_WeakCallbackItem,
};
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_InternalScope};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map_BasePage_ptr_6c47};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_c5c4};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_op_ne_iterator_ref_iterator_ref_79a49,
    container_internal_raw_hash_set_60269, raw_hash_set_1302, raw_hash_set_1302_iterator, raw_hash_set_b627_iterator,
};

impl MarkingStateBase {
    pub unsafe fn Publish(this: *mut Self) {
        Worklist_Local::<TraceDescriptor, 512>::Publish(&raw mut (*this).marking_worklist_);
    }
}

impl BasicMarkingState {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        compaction_worklists: *mut CompactionWorklists,
    ) {
        *(this as *mut MarkingStateBase) = MarkingStateBase::new(heap, marking_worklists);
        (*this).base.vptr = &raw const BasicMarkingState_VTABLE.0.0.slots as *const rt::Table;
        (*this).previously_not_fully_constructed_worklist_ = Worklist_Local::<*mut HeapObjectHeader, 16>::new(
            MarkingWorklists::previously_not_fully_constructed_worklist(marking_worklists),
        );
        (*this).weak_container_callback_worklist_ = Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::new(
            MarkingWorklists::weak_container_callback_worklist(marking_worklists),
        );
        (*this).parallel_weak_callback_worklist_ = Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::new(
            MarkingWorklists::parallel_weak_callback_worklist(marking_worklists),
        );
        (*this).weak_custom_callback_worklist_ = Worklist_Local::<MarkingWorklists_WeakCallbackItem, 16>::new(
            MarkingWorklists::weak_custom_callback_worklist(marking_worklists),
        );
        (*this).write_barrier_worklist_ = Worklist_Local::<*mut HeapObjectHeader, 64>::new(
            MarkingWorklists::write_barrier_worklist(marking_worklists),
        );
        (*this).concurrent_marking_bailout_worklist_ =
            Worklist_Local::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::new(
                MarkingWorklists::concurrent_marking_bailout_worklist(marking_worklists),
            );
        (*this).discovered_ephemeron_pairs_worklist_ = Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::new(
            MarkingWorklists::discovered_ephemeron_pairs_worklist(marking_worklists),
        );
        (*this).ephemeron_pairs_for_processing_worklist_ =
            Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::new(
                MarkingWorklists::ephemeron_pairs_for_processing_worklist(marking_worklists),
            );
        (*this).weak_containers_worklist_ = MarkingWorklists::weak_containers_worklist(marking_worklists);
        (*this).movable_slots_worklist_ = __Cr_unique_ptr_Local_73533::new_157();
        (*this).marked_bytes_ = 0;
        (*this).last_marked_bytes_ = 0;
        (*this).in_ephemeron_processing_ = false;
        (*this).discovered_new_ephemeron_pairs_ = false;
        (*this).in_atomic_pause_ = false;
        (*this).marked_bytes_map_ = <CachedUnorderedMap<*mut BasePage, isize>>::new();
        if !compaction_worklists.is_null() {
            __Cr_unique_ptr_Local_73533::__Cr_op_assign_unique_ptr_Local_ref_9ed14(
                &raw mut (*this).movable_slots_worklist_,
                &mut rt::scoped(make_unique_T_712::<Worklist_Local<*mut *const rt::c_void, 256>>(Worklist_Local::<
                    *mut *const rt::c_void,
                    256,
                >::new(
                    CompactionWorklists::movable_slots_worklist(compaction_worklists),
                )))
                .0,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const BasicMarkingState_VTABLE.0.0.slots as *const rt::Table;
        <CachedUnorderedMap<*mut BasePage, isize>>::base_dtor_7684f(&raw mut (*this).marked_bytes_map_);
        __Cr_unique_ptr_Local_73533::__Cr_dtor_c2d37(&raw mut (*this).movable_slots_worklist_);
        Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::dtor(
            &raw mut (*this).ephemeron_pairs_for_processing_worklist_,
        );
        Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::dtor(
            &raw mut (*this).discovered_ephemeron_pairs_worklist_,
        );
        Worklist_Local::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::dtor(
            &raw mut (*this).concurrent_marking_bailout_worklist_,
        );
        Worklist_Local::<*mut HeapObjectHeader, 64>::dtor(&raw mut (*this).write_barrier_worklist_);
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 16>::dtor(&raw mut (*this).weak_custom_callback_worklist_);
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::dtor(
            &raw mut (*this).parallel_weak_callback_worklist_,
        );
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::dtor(
            &raw mut (*this).weak_container_callback_worklist_,
        );
        Worklist_Local::<*mut HeapObjectHeader, 16>::dtor(&raw mut (*this).previously_not_fully_constructed_worklist_);
        MarkingStateBase::dtor(this as *mut MarkingStateBase);
    }

    pub unsafe fn Publish(this: *mut Self) {
        MarkingStateBase::Publish(this as *mut MarkingStateBase);
        Worklist_Local::<*mut HeapObjectHeader, 16>::Publish(
            &raw mut (*this).previously_not_fully_constructed_worklist_,
        );
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::Publish(
            &raw mut (*this).weak_container_callback_worklist_,
        );
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::Publish(
            &raw mut (*this).parallel_weak_callback_worklist_,
        );
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 16>::Publish(
            &raw mut (*this).weak_custom_callback_worklist_,
        );
        Worklist_Local::<*mut HeapObjectHeader, 64>::Publish(&raw mut (*this).write_barrier_worklist_);
        Worklist_Local::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::Publish(
            &raw mut (*this).concurrent_marking_bailout_worklist_,
        );
        Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Publish(
            &raw mut (*this).discovered_ephemeron_pairs_worklist_,
        );
        Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Publish(
            &raw mut (*this).ephemeron_pairs_for_processing_worklist_,
        );
        if (*this).movable_slots_worklist_.to_bool() {
            Worklist_Local::<*mut *const rt::c_void, 256>::Publish((*this).movable_slots_worklist_.op_arrow());
        }
        {
            let mut range_1 = rt::room!(flat_hash_map_BasePage_ptr_6c47);
            <CachedUnorderedMap<*mut BasePage, isize>>::Take(&raw mut range_1, &raw mut (*this).marked_bytes_map_);
            let _range_1 = rt::guard(&raw mut range_1);
            let mut begin_1 = raw_hash_set_1302::begin(&raw mut range_1.base.base);
            let end_1 = raw_hash_set_1302::end::<map_slot_type<*mut BasePage, isize>>(&raw mut range_1.base.base);
            while container_internal_op_ne_iterator_ref_iterator_ref_79a49::<
                FlatHashMapPolicy<*mut BasePage, isize>,
                hash<*mut BasePage>,
                map_slot_type<*mut BasePage, isize>,
            >(&raw const begin_1, &raw const end_1)
            {
                let entry = raw_hash_set_1302_iterator::container_internal_op_deref_const_9abcb(&raw const begin_1)
                    as *const pair<*mut BasePage, isize>;
                BasePage::IncrementMarkedBytes((*entry).first, (*entry).second as usize);
                raw_hash_set_1302_iterator::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl MutatorMarkingState {
    /// Moves objects in not_fully_constructed_worklist_ to
    /// previously_not_full_constructed_worklists_.
    pub unsafe fn FlushNotFullyConstructedObjects(this: *mut Self) {
        let mut objects = rt::room!(flat_hash_set_c5c4);
        MarkingWorklists_ExternalMarkingWorklist::Extract_1(
            &raw mut objects,
            (*this).base.base.not_fully_constructed_worklist_,
        );
        let _objects = rt::guard(&raw mut objects);
        let mut begin_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::begin::<
            *mut HeapObjectHeader,
        >(&raw mut objects.base);
        let end_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<
            *mut HeapObjectHeader,
        >(&raw mut objects.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashSetPolicy<*mut HeapObjectHeader>,
            *mut HeapObjectHeader,
        >(&raw const begin_1, &raw const end_1)
        {
            let object = *raw_hash_set_b627_iterator::container_internal_op_deref_const_e3293(&raw const begin_1);
            if Self::MarkNoPush(this, object) {
                Worklist_Local::<*mut HeapObjectHeader, 16>::Push(
                    &raw mut (*this).base.previously_not_fully_constructed_worklist_,
                    object,
                );
            }
            raw_hash_set_b627_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Moves ephemeron pairs in discovered_ephemeron_pairs_worklist_ to
    /// ephemeron_pairs_for_processing_worklist_.
    pub unsafe fn FlushDiscoveredEphemeronPairs(this: *mut Self) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            HeapBase::stats_collector((*this).base.base.heap_),
            StatsCollector::kMarkFlushEphemerons,
        ));
        Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Publish(
            &raw mut (*this).base.discovered_ephemeron_pairs_worklist_,
        );
        if !Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::IsGlobalEmpty(
            &raw const (*this).base.discovered_ephemeron_pairs_worklist_,
        ) {
            Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Merge(
                &raw mut (*this).base.ephemeron_pairs_for_processing_worklist_,
                &raw mut (*this).base.discovered_ephemeron_pairs_worklist_,
            );
        }
    }

    pub unsafe fn Publish(this: *mut Self) {
        BasicMarkingState::Publish(this as *mut BasicMarkingState);
        Worklist_Local::<*mut HeapObjectHeader, 16>::Publish(&raw mut (*this).retrace_marked_objects_worklist_);
    }
}

/// C++ marking implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase_vtable {
    pub destroy: unsafe fn(*mut MarkingStateBase),
    pub delete: unsafe fn(*mut MarkingStateBase),
    pub Publish: unsafe fn(*mut MarkingStateBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase {
    pub vptr: *const rt::Table,
    pub heap_: *mut HeapBase,
    pub marking_worklist_: Worklist_Local<TraceDescriptor, 512>,
    pub not_fully_constructed_worklist_: *mut MarkingWorklists_ExternalMarkingWorklist,
}

pub static MarkingStateBase_VTABLE: rt::Const<(rt::VTable<MarkingStateBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingStateBase_vtable {
        destroy: MarkingStateBase::dtor,
        delete: |p0| unsafe {
            MarkingStateBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Publish: MarkingStateBase::Publish,
    },
},));

impl MarkingStateBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const MarkingStateBase_VTABLE.0.0.slots as *const rt::Table;
        Worklist_Local::<TraceDescriptor, 512>::dtor(&raw mut (*this).marking_worklist_);
    }

    #[inline]
    pub unsafe fn marking_worklist(this: *mut Self) -> *mut Worklist_Local<TraceDescriptor, 512> {
        &raw mut (*this).marking_worklist_
    }

    #[inline]
    pub unsafe fn not_fully_constructed_worklist(this: *mut Self) -> *mut MarkingWorklists_ExternalMarkingWorklist {
        (*this).not_fully_constructed_worklist_
    }

    #[inline]
    pub unsafe fn new(heap: *mut HeapBase, marking_worklists: *mut MarkingWorklists) -> Self {
        Self {
            vptr: &raw const MarkingStateBase_VTABLE.0.0.slots as *const rt::Table,
            heap_: heap,
            marking_worklist_: Worklist_Local::<TraceDescriptor, 512>::new(MarkingWorklists::marking_worklist(
                marking_worklists,
            )),
            not_fully_constructed_worklist_: MarkingWorklists::not_fully_constructed_worklist(marking_worklists),
        }
    }

    #[inline]
    pub unsafe fn MarkAndPush_void_ptr(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor) {
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(desc.base_object_payload as *mut rt::c_void);
        if HeapObjectHeader::IsInConstruction_1(header) {
            MarkingWorklists_ExternalMarkingWorklist::Push_1((*this).not_fully_constructed_worklist_, header);
        } else if Self::MarkNoPush(this, header) {
            Self::PushMarked(this, header, desc);
        }
    }

    #[inline]
    pub unsafe fn MarkNoPush(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        // A GC should only mark the objects that belong in its heap.
        // Never mark free space objects. This would e.g. hint to marking a promptly
        // freed backing store.
        HeapObjectHeader::TryMarkAtomic(header)
    }

    #[inline]
    pub unsafe fn MarkAndPush(this: *mut Self, header: *mut HeapObjectHeader) {
        if HeapObjectHeader::IsInConstruction_1(header) {
            MarkingWorklists_ExternalMarkingWorklist::Push_1((*this).not_fully_constructed_worklist_, header);
        } else if Self::MarkNoPush(this, header) {
            Self::PushMarked(
                this,
                header,
                TraceDescriptor {
                    base_object_payload: HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
                    callback: (*GlobalGCInfoTable::GCInfoFromIndex(HeapObjectHeader::GetGCInfoIndex_0(header))).trace,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn PushMarked(this: *mut Self, header: *mut HeapObjectHeader, desc: TraceDescriptor) {
        Worklist_Local::<TraceDescriptor, 512>::Push(&raw mut (*this).marking_worklist_, desc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMarkingState {
    pub base: MarkingStateBase,
    pub previously_not_fully_constructed_worklist_: Worklist_Local<*mut HeapObjectHeader, 16>,
    pub weak_container_callback_worklist_: Worklist_Local<MarkingWorklists_WeakCallbackItem, 64>,
    pub parallel_weak_callback_worklist_: Worklist_Local<MarkingWorklists_WeakCallbackItem, 64>,
    pub weak_custom_callback_worklist_: Worklist_Local<MarkingWorklists_WeakCallbackItem, 16>,
    pub write_barrier_worklist_: Worklist_Local<*mut HeapObjectHeader, 64>,
    pub concurrent_marking_bailout_worklist_: Worklist_Local<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>,
    pub discovered_ephemeron_pairs_worklist_: Worklist_Local<MarkingWorklists_EphemeronPairItem, 64>,
    pub ephemeron_pairs_for_processing_worklist_: Worklist_Local<MarkingWorklists_EphemeronPairItem, 64>,
    pub weak_containers_worklist_: *mut MarkingWorklists_ExternalMarkingWorklist,
    /// Existence of the worklist (|movable_slot_worklist_| != nullptr) denotes
    /// that compaction is currently enabled and slots must be recorded.
    pub movable_slots_worklist_: __Cr_unique_ptr_Local_73533,
    pub marked_bytes_: usize,
    pub last_marked_bytes_: usize,
    pub in_ephemeron_processing_: bool,
    pub discovered_new_ephemeron_pairs_: bool,
    pub in_atomic_pause_: bool,
    pub marked_bytes_map_: CachedUnorderedMap<*mut BasePage, isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMarkingState_vtable {
    pub destroy: unsafe fn(*mut BasicMarkingState),
    pub delete: unsafe fn(*mut BasicMarkingState),
    pub Publish: unsafe fn(*mut BasicMarkingState),
}

pub static BasicMarkingState_VTABLE: rt::Const<(rt::VTable<BasicMarkingState_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicMarkingState_vtable {
            destroy: BasicMarkingState::dtor,
            delete: |p0| unsafe {
                BasicMarkingState::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Publish: BasicMarkingState::Publish,
        },
    },));

impl BasicMarkingState {
    #[inline]
    pub unsafe fn RegisterMovableReference(this: *mut Self, slot: *mut *const rt::c_void) {
        if !(*this).movable_slots_worklist_.to_bool() {
            return;
        }
        if !CagedHeapBase::IsWithinCage(slot as *const rt::c_void) {
            return;
        }
        Worklist_Local::<*mut *const rt::c_void, 256>::Push((*this).movable_slots_worklist_.op_arrow(), slot);
    }

    #[inline]
    pub unsafe fn marked_bytes(this: *const Self) -> usize { (*this).marked_bytes_ }

    /// Returns marked_bytes() and resets the counter internally, basically
    /// consuming the value of the marked bytes.
    #[inline]
    pub unsafe fn RecentlyMarkedBytes(this: *mut Self) -> usize {
        (*this).marked_bytes_.wrapping_sub(__Cr_exchange_T_T_42_637ed::<usize>(
            &raw mut (*this).last_marked_bytes_,
            (*this).marked_bytes_,
        ))
    }

    #[inline]
    pub unsafe fn previously_not_fully_constructed_worklist(
        this: *mut Self,
    ) -> *mut Worklist_Local<*mut HeapObjectHeader, 16> {
        &raw mut (*this).previously_not_fully_constructed_worklist_
    }

    #[inline]
    pub unsafe fn weak_container_callback_worklist(
        this: *mut Self,
    ) -> *mut Worklist_Local<MarkingWorklists_WeakCallbackItem, 64> {
        &raw mut (*this).weak_container_callback_worklist_
    }

    #[inline]
    pub unsafe fn parallel_weak_callback_worklist(
        this: *mut Self,
    ) -> *mut Worklist_Local<MarkingWorklists_WeakCallbackItem, 64> {
        &raw mut (*this).parallel_weak_callback_worklist_
    }

    #[inline]
    pub unsafe fn weak_custom_callback_worklist(
        this: *mut Self,
    ) -> *mut Worklist_Local<MarkingWorklists_WeakCallbackItem, 16> {
        &raw mut (*this).weak_custom_callback_worklist_
    }

    #[inline]
    pub unsafe fn write_barrier_worklist(this: *mut Self) -> *mut Worklist_Local<*mut HeapObjectHeader, 64> {
        &raw mut (*this).write_barrier_worklist_
    }

    #[inline]
    pub unsafe fn concurrent_marking_bailout_worklist(
        this: *mut Self,
    ) -> *mut Worklist_Local<MarkingWorklists_ConcurrentMarkingBailoutItem, 64> {
        &raw mut (*this).concurrent_marking_bailout_worklist_
    }

    #[inline]
    pub unsafe fn ephemeron_pairs_for_processing_worklist(
        this: *mut Self,
    ) -> *mut Worklist_Local<MarkingWorklists_EphemeronPairItem, 64> {
        &raw mut (*this).ephemeron_pairs_for_processing_worklist_
    }

    #[inline]
    pub unsafe fn DidDiscoverNewEphemeronPairs(this: *const Self) -> bool { (*this).discovered_new_ephemeron_pairs_ }

    #[inline]
    pub unsafe fn ResetDidDiscoverNewEphemeronPairs(this: *mut Self) {
        (*this).discovered_new_ephemeron_pairs_ = false;
    }

    #[inline]
    pub unsafe fn set_in_atomic_pause(this: *mut Self) { (*this).in_atomic_pause_ = true; }

    #[inline]
    pub unsafe fn RegisterWeakReferenceIfNeeded(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: *const rt::c_void,
    ) {
        // Filter out already marked values. The write barrier for WeakMember
        // ensures that any newly set value after this point is kept alive and does
        // not require the callback.
        let header = HeapObjectHeader::internal_FromObject_void_ptr_b0838(desc.base_object_payload);
        if !HeapObjectHeader::IsInConstruction_1(header) && HeapObjectHeader::IsMarked_1(header) {
            return;
        }
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::Push(
            &raw mut (*this).parallel_weak_callback_worklist_,
            MarkingWorklists_WeakCallbackItem { callback: weak_callback, parameter },
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakContainerCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 64>::Push(
            &raw mut (*this).weak_container_callback_worklist_,
            MarkingWorklists_WeakCallbackItem { callback, parameter: object },
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCustomCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        Worklist_Local::<MarkingWorklists_WeakCallbackItem, 16>::Push(
            &raw mut (*this).weak_custom_callback_worklist_,
            MarkingWorklists_WeakCallbackItem { callback, parameter: object },
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakContainer(this: *mut Self, header: *mut HeapObjectHeader) {
        MarkingWorklists_ExternalMarkingWorklist::Push_1((*this).weak_containers_worklist_, header);
    }

    /// Weak containers are special in that they may require re-tracing if
    /// reachable through stack, even if the container was already traced before.
    /// ProcessWeakContainer records which weak containers were already marked so
    /// that conservative stack scanning knows to retrace them.
    #[inline]
    pub unsafe fn ProcessWeakContainer(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        if HeapObjectHeader::IsInConstruction_1(header) {
            MarkingWorklists_ExternalMarkingWorklist::Push_1((*this).base.not_fully_constructed_worklist_, header);
            return;
        }
        Self::RegisterWeakContainer(this, header);
        // Only mark the container initially. Its buckets will be processed after
        // marking.
        if !MarkingStateBase::MarkNoPush(this as *mut MarkingStateBase, header) {
            return;
        }
        // Register final weak processing of the backing store.
        Self::RegisterWeakContainerCallback(this, callback, data);
        // Weak containers might not require tracing. In such cases the callback in
        // the TraceDescriptor will be nullptr. For ephemerons the callback will be
        // non-nullptr so that the container is traced and the ephemeron pairs are
        // processed.
        if desc.callback.is_some() {
            MarkingStateBase::PushMarked(this as *mut MarkingStateBase, header, desc);
        } else {
            // For weak containers, there's no trace callback and no processing loop to
            // update the marked bytes, hence inline that here.
            Self::AccountMarkedBytes(this, header);
        }
    }

    #[inline]
    pub unsafe fn ProcessEphemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
        visitor: *mut Visitor,
    ) {
        // ProcessEphemeron is not expected to find new ephemerons recursively, which
        // would break the main marking loop.
        (*this).in_ephemeron_processing_ = true;
        // Keys are considered live even in incremental/concurrent marking settings
        // because the write barrier for WeakMember ensures that any newly set value
        // after this point is kept alive and does not require the callback.
        let key_in_construction =
            HeapObjectHeader::IsInConstruction_1(HeapObjectHeader::internal_FromObject_void_ptr_b0838(key));
        let key_considered_as_live: bool = if key_in_construction {
            (*this).in_atomic_pause_
        } else {
            HeapObjectHeader::IsMarked_1(HeapObjectHeader::internal_FromObject_void_ptr_b0838(key))
        };
        if key_considered_as_live {
            if !value_desc.base_object_payload.is_null() {
                MarkingStateBase::MarkAndPush_void_ptr(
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
            Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Push(
                &raw mut (*this).discovered_ephemeron_pairs_worklist_,
                MarkingWorklists_EphemeronPairItem { key, value, value_desc },
            );
            (*this).discovered_new_ephemeron_pairs_ = true;
        }
        (*this).in_ephemeron_processing_ = false;
    }

    #[inline]
    pub unsafe fn AccountMarkedBytes(this: *mut Self, header: *const HeapObjectHeader) {
        let marked_bytes: usize = if HeapObjectHeader::IsLargeObject_1(header) {
            LargePage::PayloadSize(
                BasePage::internal_FromPayload_void_ptr_aee38(header as *const rt::c_void) as *const LargePage
            )
        } else {
            HeapObjectHeader::AllocatedSize_1(header)
        };
        let base_page = BasePage::internal_FromPayload_void_ptr_18f29(header as *mut rt::c_void);
        Self::AccountMarkedBytes_BasePage_ptr(this, base_page, marked_bytes);
    }

    #[inline]
    pub unsafe fn AccountMarkedBytes_BasePage_ptr(this: *mut Self, base_page: *mut BasePage, marked_bytes: usize) {
        (*this).marked_bytes_ = (*this).marked_bytes_.wrapping_add(marked_bytes);
        let p_1 = <CachedUnorderedMap<*mut BasePage, isize>>::op_index(
            &raw mut (*this).marked_bytes_map_,
            &raw const base_page,
        );
        *p_1 = (*p_1).wrapping_add(marked_bytes as isize);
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
    pub recently_retraced_weak_containers_: MutatorMarkingState_RecentlyRetracedWeakContainers,
    pub retrace_marked_objects_worklist_: Worklist_Local<*mut HeapObjectHeader, 16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingState_vtable {
    pub destroy: unsafe fn(*mut MutatorMarkingState),
    pub delete: unsafe fn(*mut MutatorMarkingState),
    pub Publish: unsafe fn(*mut MutatorMarkingState),
}

pub static MutatorMarkingState_VTABLE: rt::Const<(rt::VTable<MutatorMarkingState_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MutatorMarkingState_vtable {
            destroy: MutatorMarkingState::dtor,
            delete: |p0| unsafe {
                MutatorMarkingState::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Publish: MutatorMarkingState::Publish,
        },
    },));

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        compaction_worklists: *mut CompactionWorklists,
    ) {
        BasicMarkingState::ctor(this as *mut BasicMarkingState, heap, marking_worklists, compaction_worklists);
        (*this).base.base.vptr = &raw const MutatorMarkingState_VTABLE.0.0.slots as *const rt::Table;
        (*this).recently_retraced_weak_containers_ = MutatorMarkingState_RecentlyRetracedWeakContainers::new();
        (*this).retrace_marked_objects_worklist_ = Worklist_Local::<*mut HeapObjectHeader, 16>::new(
            MarkingWorklists::retrace_marked_objects_worklist(marking_worklists),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Worklist_Local::<*mut HeapObjectHeader, 16>::dtor(&raw mut (*this).retrace_marked_objects_worklist_);
        MutatorMarkingState_RecentlyRetracedWeakContainers::dtor(&raw mut (*this).recently_retraced_weak_containers_);
        BasicMarkingState::dtor(this as *mut BasicMarkingState);
    }

    #[inline]
    pub unsafe fn MarkNoPush(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        MarkingStateBase::MarkNoPush(this as *mut MarkingStateBase, header)
    }

    #[inline]
    pub unsafe fn retrace_marked_objects_worklist(this: *mut Self) -> *mut Worklist_Local<*mut HeapObjectHeader, 16> {
        &raw mut (*this).retrace_marked_objects_worklist_
    }
}

/// Weak containers are strongly retraced during conservative stack scanning.
/// Stack scanning happens once per GC at the start of the atomic pause.
/// Because the visitor is not retained between GCs, there is no need to clear
/// the set at the end of GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingState_RecentlyRetracedWeakContainers {
    pub recently_retraced_cache_: vector_const_HeapObjectHeader_ptr,
    pub last_used_index_: usize,
}

impl MutatorMarkingState_RecentlyRetracedWeakContainers {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { recently_retraced_cache_: vector_const_HeapObjectHeader_ptr::new(), last_used_index_: usize::MAX }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_HeapObjectHeader_ptr::__Cr_dtor_6810b(&raw mut (*this).recently_retraced_cache_);
    }

    pub const kMaxCacheSize: usize = 8;
}

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn ReTraceMarkedWeakContainer(this: *mut Self, visitor: *mut Visitor, header: *mut HeapObjectHeader) {
        MutatorMarkingState_RecentlyRetracedWeakContainers::Insert(
            &raw mut (*this).recently_retraced_weak_containers_,
            header,
        );
        Worklist_Local::<*mut HeapObjectHeader, 16>::Push(Self::retrace_marked_objects_worklist(this), header);
    }

    #[inline]
    pub unsafe fn DynamicallyMarkAddress(this: *mut Self, address: *const u8) {
        let header = BasePage::ObjectHeaderFromInnerAddress::<0>(
            BasePage::internal_FromPayload_void_ptr_aee38(address as *const rt::c_void),
            address as *mut rt::c_void,
        );
        if Self::MarkNoPush(this, header) {
            Worklist_Local::<TraceDescriptor, 512>::Push(
                &raw mut (*this).base.base.marking_worklist_,
                TraceDescriptor {
                    base_object_payload: HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
                    callback: (*GlobalGCInfoTable::GCInfoFromIndex(HeapObjectHeader::GetGCInfoIndex_0(header))).trace,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn InvokeWeakRootsCallbackIfNeeded(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: *const rt::c_void,
    ) {
        rt::known(weak_callback)(&LivenessBrokerFactory::Create(), parameter);
    }

    #[inline]
    pub unsafe fn IsMarkedWeakContainer(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        let result =
            MarkingWorklists_ExternalMarkingWorklist::Contains_1((*this).base.weak_containers_worklist_, header)
                && !MutatorMarkingState_RecentlyRetracedWeakContainers::Contains(
                    &raw const (*this).recently_retraced_weak_containers_,
                    header,
                );
        result
    }
}

impl MutatorMarkingState_RecentlyRetracedWeakContainers {
    #[inline]
    pub unsafe fn Contains(this: *const Self, header: *const HeapObjectHeader) -> bool {
        !__Cr_op_eq_T_T_1f82b::<*const HeapObjectHeader>(
            find_c203(
                vector_const_HeapObjectHeader_ptr::begin_const(&raw const (*this).recently_retraced_cache_),
                vector_const_HeapObjectHeader_ptr::end_const(&raw const (*this).recently_retraced_cache_),
                &raw const header,
            ),
            vector_const_HeapObjectHeader_ptr::end_const(&raw const (*this).recently_retraced_cache_),
        )
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, header: *const HeapObjectHeader) {
        (*this).last_used_index_ = (*this).last_used_index_.wrapping_add(1) % Self::kMaxCacheSize;
        if vector_const_HeapObjectHeader_ptr::size(&raw const (*this).recently_retraced_cache_)
            <= (*this).last_used_index_
        {
            vector_const_HeapObjectHeader_ptr::__Cr_push_back_T_7444b(
                &raw mut (*this).recently_retraced_cache_,
                header,
            );
        } else {
            *vector_const_HeapObjectHeader_ptr::op_index(
                &raw mut (*this).recently_retraced_cache_,
                (*this).last_used_index_,
            ) = header;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingState {
    pub base: BasicMarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingState_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingState),
    pub delete: unsafe fn(*mut ConcurrentMarkingState),
    pub Publish: unsafe fn(*mut ConcurrentMarkingState),
}

impl rt::Destroy for ConcurrentMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentMarkingState) { ConcurrentMarkingState::dtor(this) }
}

pub static ConcurrentMarkingState_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingState_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingState_vtable {
            destroy: ConcurrentMarkingState::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkingState::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Publish: |p0| unsafe { BasicMarkingState::Publish(p0 as *mut BasicMarkingState) },
        },
    },));

impl ConcurrentMarkingState {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        compaction_worklists: *mut CompactionWorklists,
    ) {
        BasicMarkingState::ctor(this as *mut BasicMarkingState, heap, marking_worklists, compaction_worklists);
        (*this).base.base.vptr = &raw const ConcurrentMarkingState_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicMarkingState::dtor(this as *mut BasicMarkingState); }

    #[inline]
    pub unsafe fn AccountDeferredMarkedBytes(this: *mut Self, base_page: *mut BasePage, deferred_bytes: usize) {
        // AccountDeferredMarkedBytes is called from Trace methods, which are always
        // called after AccountMarkedBytes, so there should be no underflow here.
        (*this).base.marked_bytes_ = (*this).base.marked_bytes_.wrapping_sub(deferred_bytes);
        let p_1 = <CachedUnorderedMap<*mut BasePage, isize>>::op_index(
            &raw mut (*this).base.marked_bytes_map_,
            &raw const base_page,
        );
        *p_1 = (*p_1).wrapping_sub(deferred_bytes as isize);
    }
}

pub unsafe fn internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_04321(
    ShouldYield: DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70,
    CreateStatsScope: DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_74,
    worklist_local: *mut Worklist_Local<TraceDescriptor, 512>,
    ProcessWorklistItem: MarkerBase_ProcessWorklistsWithDeadline_Lambda_699,
) -> bool {
    if Worklist_Local::<TraceDescriptor, 512>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 0>);
    DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_74::call(
        &raw mut stats_scope,
        &raw const CreateStatsScope,
    );
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = rt::room!(TraceDescriptor);
    while Worklist_Local::<TraceDescriptor, 512>::Pop(worklist_local, &raw mut item) {
        MarkerBase_ProcessWorklistsWithDeadline_Lambda_699::call(&raw const ProcessWorklistItem, &raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_5fd42(
    ShouldYield: DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70,
    CreateStatsScope: DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_74,
    worklist_local: *mut Worklist_Local<*mut HeapObjectHeader, 16>,
    ProcessWorklistItem: MarkerBase_ProcessWorklistsWithDeadline_Lambda_687,
) -> bool {
    if Worklist_Local::<*mut HeapObjectHeader, 16>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 0>);
    DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_74::call(
        &raw mut stats_scope,
        &raw const CreateStatsScope,
    );
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = std::ptr::null_mut::<HeapObjectHeader>();
    while Worklist_Local::<*mut HeapObjectHeader, 16>::Pop(worklist_local, &raw mut item) {
        MarkerBase_ProcessWorklistsWithDeadline_Lambda_687::call(&raw const ProcessWorklistItem, item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_c25a2(
    ShouldYield: DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70,
    CreateStatsScope: DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_74,
    worklist_local: *mut Worklist_Local<*mut HeapObjectHeader, 16>,
    ProcessWorklistItem: MarkerBase_ProcessWorklistsWithDeadline_Lambda_727,
) -> bool {
    if Worklist_Local::<*mut HeapObjectHeader, 16>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 0>);
    DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_74::call(
        &raw mut stats_scope,
        &raw const CreateStatsScope,
    );
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = std::ptr::null_mut::<HeapObjectHeader>();
    while Worklist_Local::<*mut HeapObjectHeader, 16>::Pop(worklist_local, &raw mut item) {
        MarkerBase_ProcessWorklistsWithDeadline_Lambda_727::call(&raw const ProcessWorklistItem, item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_f3f65(
    ShouldYield: DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70,
    CreateStatsScope: DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_74,
    worklist_local: *mut Worklist_Local<*mut HeapObjectHeader, 64>,
    ProcessWorklistItem: MarkerBase_ProcessWorklistsWithDeadline_Lambda_714,
) -> bool {
    if Worklist_Local::<*mut HeapObjectHeader, 64>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 0>);
    DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_74::call(
        &raw mut stats_scope,
        &raw const CreateStatsScope,
    );
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = std::ptr::null_mut::<HeapObjectHeader>();
    while Worklist_Local::<*mut HeapObjectHeader, 64>::Pop(worklist_local, &raw mut item) {
        MarkerBase_ProcessWorklistsWithDeadline_Lambda_714::call(&raw const ProcessWorklistItem, item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_a495a(
    ShouldYield: DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70,
    CreateStatsScope: DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_74,
    worklist_local: *mut Worklist_Local<MarkingWorklists_EphemeronPairItem, 64>,
    ProcessWorklistItem: MarkerBase_ProcessWorklistsWithDeadline_Lambda_743,
) -> bool {
    if Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 0>);
    DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_74::call(
        &raw mut stats_scope,
        &raw const CreateStatsScope,
    );
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 150;
    let mut item = rt::room!(MarkingWorklists_EphemeronPairItem);
    while Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Pop(worklist_local, &raw mut item) {
        MarkerBase_ProcessWorklistsWithDeadline_Lambda_743::call(&raw const ProcessWorklistItem, &raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 150;
        }
    }
    true
}

pub unsafe fn DrainWorklistWithPredicate_30_Lambda_Lambda_Local_Lambda(
    ShouldYield: DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70,
    CreateStatsScope: DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_74,
    worklist_local: *mut Worklist_Local<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>,
    ProcessWorklistItem: MarkerBase_ProcessWorklistsWithDeadline_Lambda_673,
) -> bool {
    if Worklist_Local::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 0>);
    DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_74::call(
        &raw mut stats_scope,
        &raw const CreateStatsScope,
    );
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 30;
    let mut item = rt::room!(MarkingWorklists_ConcurrentMarkingBailoutItem);
    while Worklist_Local::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::Pop(worklist_local, &raw mut item) {
        MarkerBase_ProcessWorklistsWithDeadline_Lambda_673::call(&raw const ProcessWorklistItem, &raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 30;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_41b32(
    ShouldYield: DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34,
    CreateStatsScope: DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_39,
    worklist_local: *mut Worklist_Local<TraceDescriptor, 512>,
    ProcessWorklistItem: ConcurrentMarkingTask_ProcessWorklists_Lambda_131,
) -> bool {
    if Worklist_Local::<TraceDescriptor, 512>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 1>);
    DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_39::call(&raw mut stats_scope, &raw const CreateStatsScope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = rt::room!(TraceDescriptor);
    while Worklist_Local::<TraceDescriptor, 512>::Pop(worklist_local, &raw mut item) {
        ConcurrentMarkingTask_ProcessWorklists_Lambda_131::call(&raw const ProcessWorklistItem, &raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_be66f(
    ShouldYield: DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34,
    CreateStatsScope: DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_39,
    worklist_local: *mut Worklist_Local<*mut HeapObjectHeader, 16>,
    ProcessWorklistItem: ConcurrentMarkingTask_ProcessWorklists_Lambda_117,
) -> bool {
    if Worklist_Local::<*mut HeapObjectHeader, 16>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 1>);
    DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_39::call(&raw mut stats_scope, &raw const CreateStatsScope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = std::ptr::null_mut::<HeapObjectHeader>();
    while Worklist_Local::<*mut HeapObjectHeader, 16>::Pop(worklist_local, &raw mut item) {
        ConcurrentMarkingTask_ProcessWorklists_Lambda_117::call(&raw const ProcessWorklistItem, item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_f9fef(
    ShouldYield: DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34,
    CreateStatsScope: DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_39,
    worklist_local: *mut Worklist_Local<*mut HeapObjectHeader, 64>,
    ProcessWorklistItem: ConcurrentMarkingTask_ProcessWorklists_Lambda_151,
) -> bool {
    if Worklist_Local::<*mut HeapObjectHeader, 64>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 1>);
    DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_39::call(&raw mut stats_scope, &raw const CreateStatsScope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = std::ptr::null_mut::<HeapObjectHeader>();
    while Worklist_Local::<*mut HeapObjectHeader, 64>::Pop(worklist_local, &raw mut item) {
        ConcurrentMarkingTask_ProcessWorklists_Lambda_151::call(&raw const ProcessWorklistItem, item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

pub unsafe fn internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_6d148(
    ShouldYield: DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34,
    CreateStatsScope: DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_39,
    worklist_local: *mut Worklist_Local<MarkingWorklists_EphemeronPairItem, 64>,
    ProcessWorklistItem: ConcurrentMarkingTask_ProcessWorklists_Lambda_166,
) -> bool {
    if Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::IsLocalAndGlobalEmpty(worklist_local) {
        return true;
    }
    if DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
        return false;
    }
    let mut stats_scope = rt::room!(StatsCollector_InternalScope<1, 1>);
    DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_39::call(&raw mut stats_scope, &raw const CreateStatsScope);
    let _stats_scope = rt::guard(&raw mut stats_scope);
    let mut processed_callback_count: usize = 750;
    let mut item = rt::room!(MarkingWorklists_EphemeronPairItem);
    while Worklist_Local::<MarkingWorklists_EphemeronPairItem, 64>::Pop(worklist_local, &raw mut item) {
        ConcurrentMarkingTask_ProcessWorklists_Lambda_166::call(&raw const ProcessWorklistItem, &raw const item);
        processed_callback_count = processed_callback_count.wrapping_sub(1);
        if processed_callback_count == 0 {
            if DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34::call(&raw const ShouldYield) {
                return false;
            }
            processed_callback_count = 750;
        }
    }
    true
}

pub unsafe fn DynamicallyTraceMarkedObject_1(visitor: *mut Visitor, header: *const HeapObjectHeader) {
    HeapObjectHeader::TraceImpl_1(header, visitor);
}

pub unsafe fn DynamicallyTraceMarkedObject_0(visitor: *mut Visitor, header: *const HeapObjectHeader) {
    HeapObjectHeader::TraceImpl_0(header, visitor);
}
