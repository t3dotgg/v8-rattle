// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-base.cc, src/heap/cppgc-internal/heap-base.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{
    Heap_MarkingType, Heap_StackSupport, Heap_SweepingType, StackStartMarker, heap_marking_type, heap_sweeping_type,
};
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_statistics::{HeapStatistics, HeapStatistics_DetailLevel};
use crate::include::cppgc::internal::caged_heap_local_data::{
    AgeTable, CagedHeapLocalData, age_table_adjacent_cards_policy, age_table_age,
};
use crate::include::cppgc::internal::name_trait::{HeapObjectNameForUnnamedObject, heap_object_name_for_unnamed_object};
use crate::include::cppgc::internal::persistent_node::{
    CrossThreadPersistentRegion, PersistentRegion, PersistentRegionBase, PersistentRegionLock,
};
use crate::include::cppgc::platform::{AllocationSampler, AllocationSampler_vtable, Platform, Platform_vtable};
use crate::include::v8_platform::PageAllocator;
use crate::lib::__algorithm::remove::remove;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_FatalOutOfMemoryHandler, unique_ptr_MarkerBase, unique_ptr_MetricRecorder,
    unique_ptr_PageBackend, unique_ptr_PreFinalizerHandler, unique_ptr_Stack, unique_ptr_StatsCollector,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_CheckedAllocationSampler_0,
};
use crate::lib::__utility::in_place::in_place;
use crate::lib::__vector::vector::{
    vector_MoveListener_ptr, vector_SpaceStatistics, vector_string, vector_unique_ptr_CustomSpaceBase,
};
use crate::src::base::logging::{CmpEQImpl_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_PageBackend_0, make_unique_PreFinalizerHandler_0, make_unique_Stack_0, make_unique_StatsCollector_0,
};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::heap_config::{
    SweepingConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
    sweeping_config_compactable_space_handling,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_statistics_collector::HeapStatisticsCollector;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::{NormalPageMemoryPool, PageBackend};
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry_Subscription;
use crate::src::heap::cppgc_internal::process_heap_statistics::ProcessHeapStatisticsUpdater_AllocationObserverImpl;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_AllocationObserver};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_internal::write_barrier::YoungGenerationEnabler;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, erase_if_e1f1, flat_hash_set_c5c4};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    raw_hash_set_b627_iterator,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeCounter {
    pub accumulated_size_: usize,
}

impl ObjectSizeCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { accumulated_size_: 0 } }

    #[inline]
    pub unsafe fn GetSize(this: *mut Self, heap: *mut RawHeap) -> usize {
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_8254b(this as *mut HeapVisitor<Self>, heap);
        (*this).accumulated_size_
    }

    #[inline]
    pub unsafe fn ObjectSize(header: *const HeapObjectHeader) -> usize {
        let mut t_1 = rt::room!(ObjectView<0>);
        ObjectView::<0>::internal_ctor_HeapObjectHeader_ref_f0515(&raw mut t_1, header);
        ObjectView::<0>::internal_Size_const_e5911(&raw mut t_1)
    }

    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::IsFree_0(header) {
            return true;
        }
        let v_1 = Self::ObjectSize(header);
        (*this).accumulated_size_ = (*this).accumulated_size_.wrapping_add(v_1);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgeTableResetter {
    pub age_table_: *mut AgeTable,
}

impl AgeTableResetter {
    #[inline]
    pub unsafe fn new() -> Self { Self { age_table_: &raw mut (*CagedHeapLocalData::Get()).age_table } }

    #[inline]
    pub unsafe fn Run(this: *mut Self, raw_heap: *mut RawHeap) {
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_d5ea9(this as *mut HeapVisitor<Self>, raw_heap);
    }

    #[inline]
    pub unsafe fn VisitPage(this: *mut Self, page: *mut BasePage) -> bool {
        if !BasePage::contains_young_objects(page) {
            return true;
        }
        // Mark the entire page as old in the age-table.
        // TODO(chromium:1029379): Consider decommitting pages once in a while.
        AgeTable::SetAgeForRange(
            (*this).age_table_,
            CagedHeap::OffsetFromAddress_usize(BasePage::PayloadStart(page) as *const rt::c_void),
            CagedHeap::OffsetFromAddress_usize(BasePage::PayloadEnd(page) as *const rt::c_void),
            age_table_age::kOld,
            age_table_adjacent_cards_policy::kIgnore,
        );
        // Promote page.
        BasePage::set_as_containing_young_objects(page, false);
        true
    }

    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitPage(this, page as *mut BasePage)
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitPage(this, page as *mut BasePage)
    }
}

impl CheckedAllocationSampler {
    pub unsafe fn GetSampleInterval(this: *const Self) -> usize {
        rt::local!(no_gc, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(no_gc, &raw mut (*(*this).heap_).base_HeapHandle);
        let _no_gc = rt::guard(no_gc);
        ((**((*this).sampler_ as *const *const AllocationSampler_vtable)).GetSampleInterval)((*this).sampler_)
    }

    pub unsafe fn OnAllocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        rt::local!(no_gc, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(no_gc, &raw mut (*(*this).heap_).base_HeapHandle);
        let _no_gc = rt::guard(no_gc);
        ((**((*this).sampler_ as *const *const AllocationSampler_vtable)).OnAllocated)((*this).sampler_, address, size)
    }

    pub unsafe fn OnFreed(this: *mut Self, address: *mut rt::c_void) {
        rt::local!(no_gc, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(no_gc, &raw mut (*(*this).heap_).base_HeapHandle);
        let _no_gc = rt::guard(no_gc);
        ((**((*this).sampler_ as *const *const AllocationSampler_vtable)).OnFreed)((*this).sampler_, address);
    }

    pub unsafe fn OnMove(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        rt::local!(no_gc, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(no_gc, &raw mut (*(*this).heap_).base_HeapHandle);
        let _no_gc = rt::guard(no_gc);
        ((**((*this).sampler_ as *const *const AllocationSampler_vtable)).OnMove)((*this).sampler_, from, to, size)
    }
}

impl HeapBase {
    pub unsafe fn ctor(
        this: *mut Self,
        mut platform: shared_ptr<Platform>,
        custom_spaces: *const vector_unique_ptr_CustomSpaceBase,
        stack_support: Heap_StackSupport,
        marking_support: Heap_MarkingType,
        sweeping_support: Heap_SweepingType,
        garbage_collector: *mut GarbageCollector,
        mut stack_start_marker: __Cr_optional_15d95<StackStartMarker>,
        allocation_sampler: *mut AllocationSampler,
    ) {
        let _platform = rt::guard(&raw mut platform);
        (*this).base_HeapHandle = HeapHandle::new();
        *(this as *mut MoveListener) = MoveListener::new();
        (*this).base_MoveListener.vptr = &raw const HeapBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_thread_id_ = OS::GetCurrentThreadId();
        RawHeap::ctor(&raw mut (*this).raw_heap_, this, custom_spaces);
        (*this).platform_ = <shared_ptr<Platform>>::__Cr_new_T_8c1f9(&raw mut platform);
        (*this).oom_handler_ =
            make_unique_T_712::<FatalOutOfMemoryHandler>(FatalOutOfMemoryHandler::new_HeapBase_ptr(this));
        (*this).page_backend_ = Self::InitializePageBackend(Self::page_allocator(this));
        HeapRegistry_Subscription::ctor(&raw mut (*this).heap_registry_subscription_, this);
        (*this).stats_collector_ = make_unique_StatsCollector_0((*this).platform_.get());
        (*this).stack_ = make_unique_Stack_0();
        (*this).prefinalizer_handler_ = make_unique_PreFinalizerHandler_0(this);
        (*this).marker_ = unique_ptr_MarkerBase::new_157();
        (*this).allocation_sampler_ = if !allocation_sampler.is_null() {
            __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::new_in_place_t_3a48(in_place, this, allocation_sampler)
        } else {
            __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_new_nullopt_t_77985(nullopt)
        };
        Compactor::ctor(&raw mut (*this).compactor_, &raw mut (*this).raw_heap_);
        ObjectAllocator::ctor(&raw mut (*this).object_allocator_, &raw mut (*this).raw_heap_, (*this).page_backend_.op_deref(), (*this).stats_collector_.op_deref(), (*this).prefinalizer_handler_.op_deref(), (*this).oom_handler_.op_deref(), garbage_collector, if __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).allocation_sampler_) { __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_value_cdb01(&raw mut (*this).allocation_sampler_) } else { std::ptr::null_mut::<CheckedAllocationSampler>() } as *mut AllocationSampler);
        Sweeper::ctor(&raw mut (*this).sweeper_, this);
        PersistentRegion::ctor(&raw mut (*this).strong_persistent_region_, this, (*this).oom_handler_.op_deref());
        PersistentRegion::ctor(&raw mut (*this).weak_persistent_region_, this, (*this).oom_handler_.op_deref());
        CrossThreadPersistentRegion::ctor(
            &raw mut (*this).strong_cross_thread_persistent_region_,
            (*this).oom_handler_.op_deref(),
        );
        CrossThreadPersistentRegion::ctor(
            &raw mut (*this).weak_cross_thread_persistent_region_,
            (*this).oom_handler_.op_deref(),
        );
        (*this).allocation_observer_for_PROCESS_HEAP_STATISTICS_ =
            ProcessHeapStatisticsUpdater_AllocationObserverImpl::new();
        OldToNewRememberedSet::ctor(&raw mut (*this).remembered_set_, this);
        (*this).no_gc_scope_ = 0;
        (*this).disallow_gc_scope_ = 0;
        (*this).stack_support_ = stack_support;
        (*this).stack_state_of_prev_gc_ = embedder_stack_state::kNoHeapPointers;
        (*this).stack_start_marker_ = stack_start_marker;
        (*this).in_atomic_pause_ = false;
        (*this).marking_support_ = marking_support;
        (*this).sweeping_support_ = sweeping_support;
        (*this).name_for_unnamed_object_ = heap_object_name_for_unnamed_object::kUseHiddenName;
        (*this).move_listeners_ = vector_MoveListener_ptr::new();
        (*this).sampled_objects_ = flat_hash_set_c5c4::absl_new_5aaa5();
        StatsCollector::RegisterObserver(
            (*this).stats_collector_.op_arrow(),
            &raw mut (*this).allocation_observer_for_PROCESS_HEAP_STATISTICS_ as *mut StatsCollector_AllocationObserver,
        );
        let check_for_tls = Self::ShouldCheckForTLSOnStack(this);
        if stack_start_marker.__Cr_to_bool_const_b2e93() {
            Stack::SetStackStart(
                (*this).stack_.op_arrow(),
                (*__Cr_optional_15d95::<StackStartMarker>::__Cr_op_arrow_020a9(&raw mut stack_start_marker))
                    .stack_start(),
                check_for_tls,
            );
        } else {
            Stack::SetStackStart(
                (*this).stack_.op_arrow(),
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                check_for_tls,
            );
        }
        if __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).allocation_sampler_) {
            Self::RegisterMoveListener(this, this as *mut MoveListener);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_MoveListener.vptr = &raw const HeapBase_VTABLE.0.0.slots as *const rt::Table;
        if __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).allocation_sampler_) {
            Self::UnregisterMoveListener(this, this as *mut MoveListener);
            let mut begin_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::begin::<*mut HeapObjectHeader>(&raw mut (*this).sampled_objects_.base);
            let end_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<*mut HeapObjectHeader>(&raw mut (*this).sampled_objects_.base);
            while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(&raw const begin_1, &raw const end_1) {
                let header = *raw_hash_set_b627_iterator::container_internal_op_deref_const_e3293(&raw const begin_1);
                CheckedAllocationSampler::OnFreed(__Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_op_arrow_85e75(&raw mut (*this).allocation_sampler_), HeapObjectHeader::ObjectStart(header) as *mut rt::c_void);
                raw_hash_set_b627_iterator::op_inc(&raw mut begin_1);
            }
        }
        flat_hash_set_c5c4::absl_dtor_9d6e1(&raw mut (*this).sampled_objects_);
        vector_MoveListener_ptr::__Cr_dtor_6810b(&raw mut (*this).move_listeners_);
        OldToNewRememberedSet::dtor(&raw mut (*this).remembered_set_);
        CrossThreadPersistentRegion::dtor(&raw mut (*this).weak_cross_thread_persistent_region_);
        CrossThreadPersistentRegion::dtor(&raw mut (*this).strong_cross_thread_persistent_region_);
        PersistentRegion::dtor(&raw mut (*this).weak_persistent_region_);
        PersistentRegion::dtor(&raw mut (*this).strong_persistent_region_);
        Sweeper::dtor(&raw mut (*this).sweeper_);
        Compactor::dtor(&raw mut (*this).compactor_);
        __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_dtor_6b7e4(&raw mut (*this).allocation_sampler_);
        unique_ptr_MarkerBase::__Cr_dtor_3ac26(&raw mut (*this).marker_);
        unique_ptr_PreFinalizerHandler::__Cr_dtor_957c8(&raw mut (*this).prefinalizer_handler_);
        unique_ptr_Stack::__Cr_dtor_8d5dc(&raw mut (*this).stack_);
        unique_ptr_StatsCollector::__Cr_dtor_39de1(&raw mut (*this).stats_collector_);
        HeapRegistry_Subscription::dtor(&raw mut (*this).heap_registry_subscription_);
        unique_ptr_PageBackend::__Cr_dtor_34a63(&raw mut (*this).page_backend_);
        unique_ptr_FatalOutOfMemoryHandler::__Cr_dtor_e449d(&raw mut (*this).oom_handler_);
        <shared_ptr<Platform>>::dtor(&raw mut (*this).platform_);
        RawHeap::dtor(&raw mut (*this).raw_heap_);
    }

    pub unsafe fn RemoveSampledObject(this: *mut Self, header: *mut HeapObjectHeader) {
        if __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).allocation_sampler_) && container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::erase_T(&raw mut (*this).sampled_objects_.base, &raw const header) != 0 {
            CheckedAllocationSampler::OnFreed(__Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_op_arrow_85e75(&raw mut (*this).allocation_sampler_), HeapObjectHeader::ObjectStart(header) as *mut rt::c_void);
        }
    }

    pub unsafe fn FilterSampledObjects(this: *mut Self) {
        if __Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).allocation_sampler_) {
            erase_if_e1f1(&raw mut (*this).sampled_objects_, HeapBase_FilterSampledObjects_Lambda { this_: this });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBase_FilterSampledObjects_Lambda {
    pub this_: *mut HeapBase,
}

impl HeapBase_FilterSampledObjects_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) -> bool {
        if !HeapObjectHeader::IsMarked_0(header) {
            CheckedAllocationSampler::OnFreed(__Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_op_arrow_85e75(&raw mut (*(*this).this_).allocation_sampler_), HeapObjectHeader::ObjectStart(header) as *mut rt::c_void);
            return true;
        }
        false
    }
}

impl HeapBase {
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1)
    }

    pub unsafe fn ObjectPayloadSize(this: *const Self) -> usize {
        ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), Self::raw_heap_const(this) as *mut RawHeap)
    }

    pub unsafe fn InitializePageBackend(allocator: *mut PageAllocator) -> unique_ptr_PageBackend {
        let caged_heap = CagedHeap::Instance();
        make_unique_PageBackend_0(
            CagedHeap::page_allocator(caged_heap) as *mut PageAllocator,
            CagedHeap::page_allocator(caged_heap) as *mut PageAllocator,
        )
    }

    /// Returns amount of bytes allocated while executing prefinalizers.
    pub unsafe fn ExecutePreFinalizers(this: *mut Self) -> usize {
        // Pre finalizers are forbidden from allocating objects.
        rt::local!(no_gc_scope, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(no_gc_scope, &raw mut (*this).base_HeapHandle);
        let _no_gc_scope = rt::guard(no_gc_scope);
        PreFinalizerHandler::InvokePreFinalizers((*this).prefinalizer_handler_.op_arrow());
        PreFinalizerHandler::ExtractBytesAllocatedInPrefinalizers((*this).prefinalizer_handler_.op_arrow())
    }

    pub unsafe fn EnableGenerationalGC(this: *mut Self) {
        if (*this).base_HeapHandle.is_young_generation_enabled_ {
            return;
        }
        // Commit storage for the age table.
        CagedHeap::CommitAgeTable(Self::page_allocator(this));
        // Notify the global flag that the write barrier must always be enabled.
        YoungGenerationEnabler::Enable();
        // Enable young generation for the current heap.
        (*this).base_HeapHandle.is_young_generation_enabled_ = true;
        // Assume everything that has so far been allocated is young.
        ObjectAllocator::MarkAllPagesAsYoung(&raw mut (*this).object_allocator_);
    }

    pub unsafe fn ResetRememberedSet(this: *mut Self) {
        if !Self::generational_gc_supported(this) {
            return;
        }
        let mut age_table_resetter = AgeTableResetter::new();
        AgeTableResetter::Run(&raw mut age_table_resetter, Self::raw_heap(this));
        OldToNewRememberedSet::Reset(&raw mut (*this).remembered_set_);
    }

    /// Termination drops all roots (clears them out) and runs garbage collections
    /// in a bounded fixed point loop  until no new objects are created in
    /// destructors. Exceeding the loop bound results in a crash.
    pub unsafe fn Terminate(this: *mut Self) {
        rt::check!(!Self::IsMarking(this), V8_Fatal, c"!IsMarking()");
        rt::check!(!Self::IsGCForbidden(this), V8_Fatal, c"!IsGCForbidden()");
        // Cannot use IsGCAllowed() as `Terminate()` will be invoked after detaching
        // which implies GC is prohibited at this point.
        rt::check!(
            !Sweeper::IsSweepingOnMutatorThread(Self::sweeper(this)),
            V8_Fatal,
            c"!sweeper().IsSweepingOnMutatorThread()"
        );
        Sweeper::FinishIfRunning(Self::sweeper(this));
        if Self::generational_gc_supported(this) {
            (*this).base_HeapHandle.is_young_generation_enabled_ = false;
            YoungGenerationEnabler::Disable();
        }
        let kMaxTerminationGCs: usize = 20;
        let mut gc_count: usize = 0;
        let mut more_termination_gcs_needed = false;
        loop {
            // Clear root sets.
            PersistentRegionBase::ClearAllUsedNodes(&raw mut (*this).strong_persistent_region_.base);
            PersistentRegionBase::ClearAllUsedNodes(&raw mut (*this).weak_persistent_region_.base);
            {
                rt::local!(guard, PersistentRegionLock);
                PersistentRegionLock::ctor(guard);
                let _guard = rt::guard(guard);
                CrossThreadPersistentRegion::ClearAllUsedNodes(&raw mut (*this).strong_cross_thread_persistent_region_);
                CrossThreadPersistentRegion::ClearAllUsedNodes(&raw mut (*this).weak_cross_thread_persistent_region_);
            }
            if Self::generational_gc_supported(this) {
                // Unmark the heap so that the sweeper destructs all objects.
                // TODO(chromium:1029379): Merge two heap iterations (unmarking +
                // sweeping) into forced finalization.
                rt::local!(unmarker, SequentialUnmarker);
                SequentialUnmarker::ctor(unmarker, Self::raw_heap(this));
            }
            (*this).in_atomic_pause_ = true;
            StatsCollector::NotifyMarkingStarted(
                Self::stats_collector(this),
                collection_type::kMajor,
                heap_marking_type::kAtomic,
                marking_config_is_forced_gc::kForced,
            );
            ObjectAllocator::ResetLinearAllocationBuffers(Self::object_allocator(this));
            StatsCollector::NotifyMarkingCompleted(Self::stats_collector(this), 0);
            Self::ExecutePreFinalizers(this);
            Self::FilterSampledObjects(this);
            // TODO(chromium:1029379): Prefinalizers may black-allocate objects (under a
            // compile-time option). Run sweeping with forced finalization here.
            Sweeper::Start(
                Self::sweeper(this),
                SweepingConfig {
                    sweeping_type: heap_sweeping_type::kAtomic,
                    compactable_space_handling: sweeping_config_compactable_space_handling::kSweep,
                    free_memory_handling: free_memory_handling::kRetainMemory,
                },
            );
            (*this).in_atomic_pause_ = false;
            Sweeper::FinishIfRunning(Self::sweeper(this));
            more_termination_gcs_needed =
                PersistentRegionBase::NodesInUse(&raw const (*this).strong_persistent_region_.base) != 0
                    || PersistentRegionBase::NodesInUse(&raw const (*this).weak_persistent_region_.base) != 0
                    || HeapBase_Terminate_Lambda::call(&HeapBase_Terminate_Lambda { this_: this });
            gc_count = gc_count.wrapping_add(1);
            if !(more_termination_gcs_needed && gc_count < kMaxTerminationGCs) {
                break;
            }
        }
        let _cmp =
            CmpEQImpl_usize(0, PersistentRegionBase::NodesInUse(&raw const (*this).strong_persistent_region_.base));
        rt::check!(_cmp, V8_Fatal, c"0u == strong_persistent_region_.NodesInUse()");
        let _cmp =
            CmpEQImpl_usize(0, PersistentRegionBase::NodesInUse(&raw const (*this).weak_persistent_region_.base));
        rt::check!(_cmp, V8_Fatal, c"0u == weak_persistent_region_.NodesInUse()");
        {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard_2 = rt::guard(guard);
            let _cmp = CmpEQImpl_usize(
                0,
                CrossThreadPersistentRegion::NodesInUse(&raw const (*this).strong_cross_thread_persistent_region_),
            );
            rt::check!(_cmp, V8_Fatal, c"0u == strong_cross_thread_persistent_region_.NodesInUse()");
            let _cmp = CmpEQImpl_usize(
                0,
                CrossThreadPersistentRegion::NodesInUse(&raw const (*this).weak_cross_thread_persistent_region_),
            );
            rt::check!(_cmp, V8_Fatal, c"0u == weak_cross_thread_persistent_region_.NodesInUse()");
        }
        let _cmp = CmpLEImpl_usize_usize(gc_count, kMaxTerminationGCs);
        rt::check!(_cmp, V8_Fatal, c"gc_count <= kMaxTerminationGCs");
        ObjectAllocator::ResetLinearAllocationBuffers(Self::object_allocator(this));
        (*this).disallow_gc_scope_ = (*this).disallow_gc_scope_.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBase_Terminate_Lambda {
    pub this_: *mut HeapBase,
}

impl HeapBase_Terminate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        CrossThreadPersistentRegion::NodesInUse(&raw const (*(*this).this_).strong_cross_thread_persistent_region_) != 0
            || CrossThreadPersistentRegion::NodesInUse(&raw const (*(*this).this_).weak_cross_thread_persistent_region_)
                != 0
    }
}

impl HeapBase {
    pub unsafe fn CollectStatistics(
        ret: *mut HeapStatistics,
        this: *mut Self,
        detail_level: HeapStatistics_DetailLevel,
    ) {
        if detail_level == HeapStatistics::kBrief {
            let pooled_memory =
                NormalPageMemoryPool::PooledMemory(PageBackend::page_pool((*this).page_backend_.op_arrow()));
            let committed_memory =
                StatsCollector::allocated_memory_size((*this).stats_collector_.op_arrow()).wrapping_add(pooled_memory);
            let resident_memory =
                StatsCollector::resident_memory_size((*this).stats_collector_.op_arrow()).wrapping_add(pooled_memory);
            *ret = HeapStatistics {
                committed_size_bytes: committed_memory,
                resident_size_bytes: resident_memory,
                used_size_bytes: StatsCollector::allocated_object_size((*this).stats_collector_.op_arrow()),
                pooled_memory_size_bytes: pooled_memory,
                detail_level: HeapStatistics::kBrief,
                space_stats: vector_SpaceStatistics::new(),
                type_names: vector_string::new(),
            };
            return;
        }
        Sweeper::FinishIfRunning(&raw mut (*this).sweeper_);
        ObjectAllocator::ResetLinearAllocationBuffers(&raw mut (*this).object_allocator_);
        HeapStatisticsCollector::CollectDetailedStatistics(
            ret,
            &mut rt::scoped(HeapStatisticsCollector::new()).0,
            this,
        );
    }

    /// MoveListener implementation:
    pub unsafe fn OnMove(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        let header_from = from as *mut HeapObjectHeader;
        let it = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_find_T_3509_8cf2b(&raw mut (*this).sampled_objects_.base, &raw const header_from);
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashSetPolicy<*mut HeapObjectHeader>,
            *mut HeapObjectHeader,
        >(
            &raw const it,
            &container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<
                *mut HeapObjectHeader,
            >(&raw mut (*this).sampled_objects_.base),
        ) {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_erase_iterator_9df0f::<*mut HeapObjectHeader>(&raw mut (*this).sampled_objects_.base, it);
            let header_to = to as *mut HeapObjectHeader;
            if CheckedAllocationSampler::OnMove(__Cr_optional_695cf::<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>::__Cr_op_arrow_85e75(&raw mut (*this).allocation_sampler_), HeapObjectHeader::ObjectStart(header_from) as *mut rt::c_void, HeapObjectHeader::ObjectStart(header_to) as *mut rt::c_void, size_including_header) {
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_insert_HeapObjectHeader_ptr_3141_5a020(&raw mut (*this).sampled_objects_.base, header_to);
            }
        }
    }

    pub unsafe fn CallMoveListeners(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        for listener in rt::each(
            vector_MoveListener_ptr::begin(&raw mut (*this).move_listeners_).__i_,
            vector_MoveListener_ptr::end(&raw mut (*this).move_listeners_).__i_,
        ) {
            ((**(*listener as *const *const MoveListener_vtable)).OnMove)(*listener, from, to, size_including_header);
        }
    }

    pub unsafe fn RegisterMoveListener(this: *mut Self, listener: *mut MoveListener) {
        // Registering the same listener multiple times would work, but probably
        // indicates a mistake in the component requesting the registration.
        vector_MoveListener_ptr::__Cr_push_back_T_7444b(&raw mut (*this).move_listeners_, listener);
    }

    pub unsafe fn UnregisterMoveListener(this: *mut Self, listener: *mut MoveListener) {
        let it = remove::<MoveListener>(
            vector_MoveListener_ptr::begin(&raw mut (*this).move_listeners_),
            vector_MoveListener_ptr::end(&raw mut (*this).move_listeners_),
            &raw const listener,
        );
        vector_MoveListener_ptr::__Cr_erase_T_T_dadc1(
            &raw mut (*this).move_listeners_,
            __wrap_iter::<*const *mut MoveListener>::new_T_56(it),
            __wrap_iter::<*const *mut MoveListener>::new_T_56(vector_MoveListener_ptr::end(
                &raw mut (*this).move_listeners_,
            )),
        );
    }

    pub unsafe fn IsGCForbidden(this: *const Self) -> bool { (*this).disallow_gc_scope_ > 0 }

    pub unsafe fn IsGCAllowed(this: *const Self) -> bool {
        // GC is prohibited in a GC forbidden scope, or when currently sweeping an
        // object.
        !Sweeper::IsSweepingOnMutatorThread(Self::sweeper_const(this)) && !Self::in_no_gc_scope(this)
    }

    pub unsafe fn CurrentThreadIsHeapThread(this: *const Self) -> bool {
        (*this).heap_thread_id_ == OS::GetCurrentThreadId()
    }

    pub unsafe fn stack_start_marker(this: *mut Self) -> __Cr_optional_15d95<StackStartMarker> {
        (*this).stack_start_marker_
    }

    pub unsafe fn ShouldCheckForTLSOnStack(this: *const Self) -> bool {
        // TODO(540324230):
        // 1. Remove `!stack_start_marker_` once embedders migrate to
        //    StackStartScope.
        // 2. Remove this method entirely and always check for TLS, once Blink
        //    correctly sets the stack start for all non-main threads.
        if !(*this).stack_start_marker_.__Cr_to_bool_const_b2e93()
            && !crate::src::base::platform::platform::Stack::HasCustomCurrentThreadStackStart()
        {
            return false;
        }
        true
    }
}

impl ClassNameAsHeapObjectNameScope {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap_ = heap;
        (*this).saved_heap_object_name_value_ = HeapBase::name_of_unnamed_object((*this).heap_);
        HeapBase::set_name_of_unnamed_object(
            (*this).heap_,
            heap_object_name_for_unnamed_object::kUseClassNameIfSupported,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        HeapBase::set_name_of_unnamed_object((*this).heap_, (*this).saved_heap_object_name_value_);
    }
}

pub type StickyBits = u8;
pub mod sticky_bits {
    pub const kDisabled: u8 = 0;
    pub const kEnabled: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListener_vtable {
    pub OnMove: unsafe fn(*mut MoveListener, *mut u8, *mut u8, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListener {
    pub vptr: *const rt::Table,
}

pub static MoveListener_VTABLE: rt::Const<(rt::VTable<MoveListener_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveListener_vtable { OnMove: |p0, p1, p2, p3| rt::pure_virtual() },
},));

impl MoveListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const MoveListener_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSampler {
    pub base: AllocationSampler,
    pub heap_: *mut HeapBase,
    pub sampler_: *mut AllocationSampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSampler_vtable {
    pub destroy: unsafe fn(*mut CheckedAllocationSampler),
    pub delete: unsafe fn(*mut CheckedAllocationSampler),
    pub GetSampleInterval: unsafe fn(*const CheckedAllocationSampler) -> usize,
    pub OnAllocated: unsafe fn(*mut CheckedAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub OnFreed: unsafe fn(*mut CheckedAllocationSampler, *mut rt::c_void),
    pub OnMove: unsafe fn(*mut CheckedAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

pub static CheckedAllocationSampler_VTABLE: rt::Const<(rt::VTable<CheckedAllocationSampler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckedAllocationSampler_vtable {
            destroy: CheckedAllocationSampler::dtor,
            delete: |p0| unsafe {
                CheckedAllocationSampler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetSampleInterval: CheckedAllocationSampler::GetSampleInterval,
            OnAllocated: CheckedAllocationSampler::OnAllocated,
            OnFreed: CheckedAllocationSampler::OnFreed,
            OnMove: CheckedAllocationSampler::OnMove,
        },
    },));

impl CheckedAllocationSampler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationSampler::dtor(this as *mut AllocationSampler); }

    #[inline]
    pub unsafe fn new(heap: *mut HeapBase, sampler: *mut AllocationSampler) -> Self {
        let mut this = Self { base: AllocationSampler::new(), heap_: heap, sampler_: sampler };
        this.base.vptr = &raw const CheckedAllocationSampler_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

/// Base class for heap implementations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBase_vtable {
    pub OnMove: unsafe fn(*mut HeapBase, *mut u8, *mut u8, usize),
    pub destroy: unsafe fn(*mut HeapBase),
    pub delete: unsafe fn(*mut HeapBase),
    pub stack: unsafe fn(*mut HeapBase) -> *mut Stack,
    pub set_override_stack_state: unsafe fn(*mut HeapBase, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut HeapBase),
    pub IsGCForbidden: unsafe fn(*const HeapBase) -> bool,
    pub StartIncrementalGarbageCollectionForTesting: unsafe fn(*mut HeapBase),
    pub FinalizeIncrementalGarbageCollectionForTesting: unsafe fn(*mut HeapBase, EmbedderStackState),
    pub CurrentThreadIsHeapThread: unsafe fn(*const HeapBase) -> bool,
    pub FinalizeIncrementalGarbageCollectionIfNeeded: unsafe fn(*mut HeapBase, EmbedderStackState),
    pub IsGCAllowed: unsafe fn(*const HeapBase) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBase {
    pub base_MoveListener: MoveListener,
    pub base_HeapHandle: HeapHandle,
    /// This field should be first so that it is initialized first at heap creation
    /// and is available upon initialization of other fields.
    pub heap_thread_id_: i32,
    pub raw_heap_: RawHeap,
    pub platform_: shared_ptr<Platform>,
    pub oom_handler_: unique_ptr_FatalOutOfMemoryHandler,
    pub page_backend_: unique_ptr_PageBackend,
    /// HeapRegistry requires access to page_backend_.
    pub heap_registry_subscription_: HeapRegistry_Subscription,
    pub stats_collector_: unique_ptr_StatsCollector,
    pub stack_: unique_ptr_Stack,
    pub prefinalizer_handler_: unique_ptr_PreFinalizerHandler,
    pub marker_: unique_ptr_MarkerBase,
    pub allocation_sampler_:
        __Cr_optional_695cf<CheckedAllocationSampler, __optional_move_base_CheckedAllocationSampler_0>,
    pub compactor_: Compactor,
    pub object_allocator_: ObjectAllocator,
    pub sweeper_: Sweeper,
    pub strong_persistent_region_: PersistentRegion,
    pub weak_persistent_region_: PersistentRegion,
    pub strong_cross_thread_persistent_region_: CrossThreadPersistentRegion,
    pub weak_cross_thread_persistent_region_: CrossThreadPersistentRegion,
    pub allocation_observer_for_PROCESS_HEAP_STATISTICS_: ProcessHeapStatisticsUpdater_AllocationObserverImpl,
    pub remembered_set_: OldToNewRememberedSet,
    pub no_gc_scope_: usize,
    pub disallow_gc_scope_: usize,
    pub stack_support_: Heap_StackSupport,
    pub stack_state_of_prev_gc_: EmbedderStackState,
    pub stack_start_marker_: __Cr_optional_15d95<StackStartMarker>,
    pub in_atomic_pause_: bool,
    pub marking_support_: Heap_MarkingType,
    pub sweeping_support_: Heap_SweepingType,
    pub name_for_unnamed_object_: HeapObjectNameForUnnamedObject,
    pub move_listeners_: vector_MoveListener_ptr,
    pub sampled_objects_: flat_hash_set_c5c4,
}

pub static HeapBase_VTABLE: rt::Const<(rt::VTable<HeapBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapBase_vtable {
        OnMove: HeapBase::OnMove,
        destroy: HeapBase::dtor,
        delete: |p0| unsafe {
            HeapBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        stack: HeapBase::stack,
        set_override_stack_state: |p0, p1| rt::pure_virtual(),
        clear_overridden_stack_state: |p0| rt::pure_virtual(),
        IsGCForbidden: HeapBase::IsGCForbidden,
        StartIncrementalGarbageCollectionForTesting: |p0| rt::pure_virtual(),
        FinalizeIncrementalGarbageCollectionForTesting: |p0, p1| rt::pure_virtual(),
        CurrentThreadIsHeapThread: HeapBase::CurrentThreadIsHeapThread,
        FinalizeIncrementalGarbageCollectionIfNeeded: |p0, p1| rt::pure_virtual(),
        IsGCAllowed: HeapBase::IsGCAllowed,
    },
},));

impl HeapBase {
    #[inline]
    pub unsafe fn internal_From_HeapHandle_ref_39c7f(heap_handle: *mut HeapHandle) -> *mut Self {
        (heap_handle as *mut u8).sub(offset_of!(Self, base_HeapHandle)) as *mut Self
    }

    #[inline]
    pub unsafe fn internal_From_HeapHandle_ref_09794(heap_handle: *const HeapHandle) -> *const Self {
        (heap_handle as *const u8).sub(offset_of!(Self, base_HeapHandle)) as *const Self
    }

    #[inline]
    pub unsafe fn raw_heap(this: *mut Self) -> *mut RawHeap { &raw mut (*this).raw_heap_ }

    #[inline]
    pub unsafe fn raw_heap_const(this: *const Self) -> *const RawHeap { &raw const (*this).raw_heap_ }

    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut Platform { (*this).platform_.get() }

    #[inline]
    pub unsafe fn oom_handler(this: *mut Self) -> *mut FatalOutOfMemoryHandler { (*this).oom_handler_.get() }

    #[inline]
    pub unsafe fn page_backend(this: *mut Self) -> *mut PageBackend { (*this).page_backend_.get() }

    #[inline]
    pub unsafe fn page_backend_const(this: *const Self) -> *const PageBackend { (*this).page_backend_.get() }

    #[inline]
    pub unsafe fn stats_collector(this: *mut Self) -> *mut StatsCollector { (*this).stats_collector_.get() }

    #[inline]
    pub unsafe fn prefinalizer_handler(this: *mut Self) -> *mut PreFinalizerHandler {
        (*this).prefinalizer_handler_.get()
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut MarkerBase { (*this).marker_.get() }

    #[inline]
    pub unsafe fn GetMarkerRefForTesting(this: *mut Self) -> *mut unique_ptr_MarkerBase { &raw mut (*this).marker_ }

    #[inline]
    pub unsafe fn compactor(this: *mut Self) -> *mut Compactor { &raw mut (*this).compactor_ }

    #[inline]
    pub unsafe fn object_allocator(this: *mut Self) -> *mut ObjectAllocator { &raw mut (*this).object_allocator_ }

    #[inline]
    pub unsafe fn AddSampledObject(this: *mut Self, header: *mut HeapObjectHeader) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_insert_HeapObjectHeader_ptr_3141_5a020(&raw mut (*this).sampled_objects_.base, header);
    }

    #[inline]
    pub unsafe fn sweeper(this: *mut Self) -> *mut Sweeper { &raw mut (*this).sweeper_ }

    #[inline]
    pub unsafe fn sweeper_const(this: *const Self) -> *const Sweeper { &raw const (*this).sweeper_ }

    #[inline]
    pub unsafe fn GetStrongPersistentRegion(this: *mut Self) -> *mut PersistentRegion {
        &raw mut (*this).strong_persistent_region_
    }

    #[inline]
    pub unsafe fn GetWeakPersistentRegion(this: *mut Self) -> *mut PersistentRegion {
        &raw mut (*this).weak_persistent_region_
    }

    #[inline]
    pub unsafe fn GetStrongCrossThreadPersistentRegion(this: *mut Self) -> *mut CrossThreadPersistentRegion {
        &raw mut (*this).strong_cross_thread_persistent_region_
    }

    #[inline]
    pub unsafe fn GetWeakCrossThreadPersistentRegion(this: *mut Self) -> *mut CrossThreadPersistentRegion {
        &raw mut (*this).weak_cross_thread_persistent_region_
    }

    #[inline]
    pub unsafe fn remembered_set(this: *mut Self) -> *mut OldToNewRememberedSet { &raw mut (*this).remembered_set_ }

    #[inline]
    pub unsafe fn stack(this: *mut Self) -> *mut Stack { (*this).stack_.get() }

    #[inline]
    pub unsafe fn in_atomic_pause(this: *const Self) -> bool { (*this).in_atomic_pause_ }

    #[inline]
    pub unsafe fn stack_state_of_prev_gc(this: *const Self) -> EmbedderStackState { (*this).stack_state_of_prev_gc_ }

    #[inline]
    pub unsafe fn SetStackStateOfPrevGC(this: *mut Self, stack_state: EmbedderStackState) {
        (*this).stack_state_of_prev_gc_ = stack_state;
    }

    #[inline]
    pub unsafe fn SetInAtomicPauseForTesting(this: *mut Self, value: bool) { (*this).in_atomic_pause_ = value; }

    #[inline]
    pub unsafe fn SetMetricRecorder(this: *mut Self, mut histogram_recorder: unique_ptr_MetricRecorder) {
        let _histogram_recorder = rt::guard(&raw mut histogram_recorder);
        StatsCollector::SetMetricRecorder(
            (*this).stats_collector_.op_arrow(),
            unique_ptr_MetricRecorder::new(&raw mut histogram_recorder),
        );
    }

    #[inline]
    pub unsafe fn marking_support(this: *const Self) -> Heap_MarkingType { (*this).marking_support_ }

    #[inline]
    pub unsafe fn sweeping_support(this: *const Self) -> Heap_SweepingType { (*this).sweeping_support_ }

    #[inline]
    pub unsafe fn incremental_marking_supported(this: *const Self) -> bool {
        (*this).marking_support_ != heap_marking_type::kAtomic
    }

    #[inline]
    pub unsafe fn generational_gc_supported(this: *const Self) -> bool {
        let supported = HeapHandle::is_young_generation_enabled(&raw const (*this).base_HeapHandle);
        supported
    }

    #[inline]
    pub unsafe fn sticky_bits(this: *const Self) -> StickyBits {
        if Self::generational_gc_supported(this) { sticky_bits::kEnabled } else { sticky_bits::kDisabled }
    }

    /// Returns whether objects should derive their name from C++ class names. Also
    /// requires build-time support through `CPPGC_SUPPORTS_OBJECT_NAMES`.
    #[inline]
    pub unsafe fn name_of_unnamed_object(this: *const Self) -> HeapObjectNameForUnnamedObject {
        (*this).name_for_unnamed_object_
    }

    #[inline]
    pub unsafe fn set_name_of_unnamed_object(this: *mut Self, value: HeapObjectNameForUnnamedObject) {
        (*this).name_for_unnamed_object_ = value;
    }

    /// Callback support so that other components can listen to when objects are
    /// moved.
    #[inline]
    pub unsafe fn HasMoveListeners(this: *const Self) -> bool {
        !vector_MoveListener_ptr::empty(&raw const (*this).move_listeners_)
    }

    #[inline]
    pub unsafe fn set_incremental_marking_in_progress(this: *mut Self, value: bool) {
        (*this).base_HeapHandle.is_incremental_marking_in_progress_ = value;
    }

    #[inline]
    pub unsafe fn EnterNoGCScope(this: *mut Self) { (*this).no_gc_scope_ = (*this).no_gc_scope_.wrapping_add(1); }

    #[inline]
    pub unsafe fn LeaveNoGCScope(this: *mut Self) { (*this).no_gc_scope_ = (*this).no_gc_scope_.wrapping_sub(1); }

    #[inline]
    pub unsafe fn EnterDisallowGCScope(this: *mut Self) {
        (*this).disallow_gc_scope_ = (*this).disallow_gc_scope_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn LeaveDisallowGCScope(this: *mut Self) {
        (*this).disallow_gc_scope_ = (*this).disallow_gc_scope_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn in_no_gc_scope(this: *const Self) -> bool { (*this).no_gc_scope_ > 0 }

    #[inline]
    pub unsafe fn IsMarking(this: *const Self) -> bool { !(*this).marker_.get().is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassNameAsHeapObjectNameScope {
    pub heap_: *mut HeapBase,
    pub saved_heap_object_name_value_: HeapObjectNameForUnnamedObject,
}

impl rt::Destroy for ClassNameAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassNameAsHeapObjectNameScope) { ClassNameAsHeapObjectNameScope::dtor(this) }
}
