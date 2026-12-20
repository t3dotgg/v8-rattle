// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap.cc, src/heap/cppgc-internal/heap.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{
    Heap_HeapOptions, Heap_MarkingType, Heap_SweepingType, heap_marking_type, heap_sweeping_type,
};
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::TaskRunner;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Heap_f7447, unique_ptr_MarkerBase};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{CmpLEImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_Heap_4c63, make_unique_Marker_0};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollector_vtable};
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, MarkingConfig, SweepingConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
    sweeping_config_compactable_space_handling,
};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_InternalScope};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use rt::offset_of;

impl crate::include::cppgc::heap::Heap {
    /// *
    /// Creates a new heap that can be used for object allocation.
    ///
    /// \param platform implemented and provided by the embedder.
    /// \param options HeapOptions specifying various properties for the Heap.
    /// \returns a new Heap instance.
    pub unsafe fn Create(
        mut platform: shared_ptr<Platform>,
        options: *mut Heap_HeapOptions,
    ) -> __Cr_unique_ptr_Heap_f7447 {
        let _platform = rt::guard(&raw mut platform);
        __Cr_unique_ptr_Heap_f7447::new_Heap_a6d6(&mut rt::scoped(make_unique_Heap_4c63(&raw mut platform, options)).0)
    }

    /// *
    /// Forces garbage collection.
    ///
    /// \param source String specifying the source (or caller) triggering a
    ///  forced garbage collection.
    /// \param reason String specifying the reason for the forced garbage
    ///  collection.
    /// \param stack_state The embedder stack state, see StackState.
    pub unsafe fn ForceGarbageCollectionSlow(
        this: *mut Self,
        source: *const i8,
        reason: *const i8,
        stack_state: EmbedderStackState,
    ) {
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(this),
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kReleaseMemory,
                is_forced_gc: marking_config_is_forced_gc::kForced,
            },
        );
    }

    /// *
    /// \returns the opaque handle for allocating objects using
    /// `MakeGarbageCollected()`.
    pub unsafe fn GetAllocationHandle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(Heap::internal_From_Heap_ptr_ec67b(this) as *mut HeapBase) as *mut AllocationHandle
    }

    /// *
    /// \returns the opaque heap handle which may be used to refer to this heap in
    ///  other APIs. Valid as long as the underlying `Heap` is alive.
    pub unsafe fn GetHeapHandle(this: *mut Self) -> *mut HeapHandle {
        &raw mut (*Heap::internal_From_Heap_ptr_ec67b(this)).base_HeapBase.base_HeapHandle
    }
}

pub unsafe fn CheckConfig(config: GCConfig, marking_support: Heap_MarkingType, sweeping_support: Heap_SweepingType) {
    let _cmp = CmpLEImpl_i32_i32(config.marking_type as i32, marking_support as i32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(config.marking_type) <= static_cast<int>(marking_support)");
    let _cmp = CmpLEImpl_i32_i32(config.sweeping_type as i32, sweeping_support as i32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(config.sweeping_type) <= static_cast<int>(sweeping_support)");
}

impl Heap {
    pub unsafe fn ctor(this: *mut Self, mut platform: shared_ptr<Platform>, options: *mut Heap_HeapOptions) {
        let _platform = rt::guard(&raw mut platform);
        (*this).base_HeapBase.base_MoveListener.vptr = &raw const Heap_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Heap.vptr = &raw const Heap_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_GarbageCollector.vptr = &raw const Heap_VTABLE.0.2.slots as *const rt::Table;
        HeapBase::ctor(
            this as *mut HeapBase,
            <shared_ptr<Platform>>::__Cr_new_T_d58d3(platform),
            &raw const (*options).custom_spaces,
            (*options).stack_support,
            (*options).marking_support,
            (*options).sweeping_support,
            &raw mut (*this).gc_invoker_.base,
            (*options).stack_start_marker,
            (*options).allocation_sampler,
        );
        (*this).base_Heap = crate::include::cppgc::heap::Heap::new();
        (*this).base_GarbageCollector = GarbageCollector::new();
        (*this).base_HeapBase.base_MoveListener.vptr = &raw const Heap_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Heap.vptr = &raw const Heap_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_GarbageCollector.vptr = &raw const Heap_VTABLE.0.2.slots as *const rt::Table;
        (*this).config_ = GCConfig::new();
        GCInvoker::ctor(
            &raw mut (*this).gc_invoker_,
            &raw mut (*this).base_GarbageCollector,
            (*this).base_HeapBase.platform_.get(),
            (*options).stack_support,
        );
        HeapGrowing::ctor(
            &raw mut (*this).growing_,
            &raw mut (*this).gc_invoker_ as *mut GarbageCollector,
            (*this).base_HeapBase.stats_collector_.get(),
            (*options).resource_constraints,
            (*options).marking_support,
            (*options).sweeping_support,
        );
        (*this).generational_gc_enabled_ = false;
        (*this).epoch_ = 0;
        (*this).override_stack_state_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        rt::check!(
            !{
                rt::temp!(t_2, shared_ptr<TaskRunner>);
                !((*options).marking_support == heap_marking_type::kAtomic
                    || (*{
                        let this_1 = (*this).base_HeapBase.platform_.op_arrow();
                        *t_2.p() = Platform::GetForegroundTaskRunner(this_1);
                        t_2.live()
                    })
                    .__Cr_to_bool_const_8afed())
            },
            V8_Fatal,
            c"options.marking_support != HeapBase::MarkingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        rt::check!(
            !{
                rt::temp!(t_4, shared_ptr<TaskRunner>);
                !((*options).sweeping_support == heap_sweeping_type::kAtomic
                    || (*{
                        let this_3 = (*this).base_HeapBase.platform_.op_arrow();
                        *t_4.p() = Platform::GetForegroundTaskRunner(this_3);
                        t_4.live()
                    })
                    .__Cr_to_bool_const_8afed())
            },
            V8_Fatal,
            c"options.sweeping_support != HeapBase::SweepingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        ObjectAllocator::UpdateAllocationTimeout(HeapBase::object_allocator(this as *mut HeapBase));
    }

    pub unsafe fn dtor(this: *mut Self) {
        // Gracefully finish already running GC if any, but don't finalize live
        // objects.
        Self::FinalizeIncrementalGarbageCollectionIfRunning(
            this,
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state: embedder_stack_state::kMayContainHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kRetainMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
        {
            rt::local!(no_gc, NoGarbageCollectionScope);
            NoGarbageCollectionScope::ctor(no_gc, &raw mut (*this).base_HeapBase.base_HeapHandle);
            let _no_gc = rt::guard(no_gc);
            Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
        }
        HeapGrowing::dtor(&raw mut (*this).growing_);
        GCInvoker::dtor(&raw mut (*this).gc_invoker_);
        crate::include::cppgc::heap::Heap::dtor(&raw mut (*this).base_Heap);
        HeapBase::dtor(this as *mut HeapBase);
    }

    pub unsafe fn CollectGarbage(this: *mut Self, config: GCConfig) {
        CheckConfig(config, (*this).base_HeapBase.marking_support_, (*this).base_HeapBase.sweeping_support_);
        if !HeapBase::IsGCAllowed(this as *const HeapBase) {
            return;
        }
        (*this).config_ = config;
        if !HeapBase::IsMarking(this as *const HeapBase) {
            Self::StartGarbageCollection(this, config);
        }
        Self::FinalizeGarbageCollection(this, config.stack_state);
    }

    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, config: GCConfig) {
        CheckConfig(config, (*this).base_HeapBase.marking_support_, (*this).base_HeapBase.sweeping_support_);
        if HeapBase::IsMarking(this as *const HeapBase) || HeapBase::in_no_gc_scope(this as *const HeapBase) {
            return;
        }
        (*this).config_ = config;
        Self::StartGarbageCollection(this, config);
    }

    pub unsafe fn RetryAllocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn FinalizeIncrementalGarbageCollectionIfRunning(this: *mut Self, config: GCConfig) {
        CheckConfig(config, (*this).base_HeapBase.marking_support_, (*this).base_HeapBase.sweeping_support_);
        if !HeapBase::IsMarking(this as *const HeapBase) {
            return;
        }
        (*this).config_ = config;
        Self::FinalizeGarbageCollection(this, config.stack_state);
    }

    pub unsafe fn StartGarbageCollection(this: *mut Self, config: GCConfig) {
        // Finish sweeping in case it is still running.
        Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
        (*this).epoch_ = (*this).epoch_.wrapping_add(1);
        if config.collection_type == collection_type::kMajor
            && HeapBase::generational_gc_supported(this as *const HeapBase)
        {
            StatsCollector::NotifyUnmarkingStarted(
                HeapBase::stats_collector(this as *mut HeapBase),
                config.collection_type,
            );
            let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(this as *mut HeapBase),
                StatsCollector::kUnmark,
            ));
            rt::local!(unmarker, SequentialUnmarker);
            SequentialUnmarker::ctor(unmarker, HeapBase::raw_heap(this as *mut HeapBase));
        }
        let marking_config = MarkingConfig {
            collection_type: config.collection_type,
            stack_state: config.stack_state,
            marking_type: config.marking_type,
            is_forced_gc: config.is_forced_gc,
        };
        unique_ptr_MarkerBase::__Cr_op_assign_T_213_8bd7d::<Marker>(
            &raw mut (*this).base_HeapBase.marker_,
            &mut rt::scoped(make_unique_Marker_0(
                Self::AsBase(this),
                (*this).base_HeapBase.platform_.get(),
                marking_config,
            ))
            .0,
        );
        MarkerBase::StartMarking((*this).base_HeapBase.marker_.op_arrow());
    }

    pub unsafe fn FinalizeGarbageCollection(this: *mut Self, stack_state: EmbedderStackState) {
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_11ada(
            HeapBase::stack(this as *mut HeapBase),
            Heap_FinalizeGarbageCollection_Lambda { this_: this, stack_state },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_FinalizeGarbageCollection_Lambda {
    pub this_: *mut Heap,
    pub stack_state: EmbedderStackState,
}

impl Heap_FinalizeGarbageCollection_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Heap::FinalizeGarbageCollectionImpl((*this).this_, (*this).stack_state); }
}

impl Heap {
    pub unsafe fn FinalizeGarbageCollectionImpl(this: *mut Self, stack_state: EmbedderStackState) {
        rt::check!(!HeapBase::IsGCForbidden(this as *const HeapBase), V8_Fatal, c"!IsGCForbidden()");
        (*this).config_.stack_state = stack_state;
        (*this).base_HeapBase.in_atomic_pause_ = true;
        // Check if the young generation was enabled. We must enable young generation
        // before calling the custom weak callbacks to make sure that the callbacks
        // for old objects are registered in the remembered set.
        if (*this).generational_gc_enabled_ {
            HeapBase::EnableGenerationalGC(this as *mut HeapBase);
        }
        {
            // This guards atomic pause marking, meaning that no internal method or
            // external callbacks are allowed to allocate new objects.
            rt::local!(no_gc_scope, DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(no_gc_scope, &raw mut (*this).base_HeapBase.base_HeapHandle);
            let _no_gc_scope = rt::guard(no_gc_scope);
            MarkerBase::FinishMarking((*this).base_HeapBase.marker_.op_arrow(), (*this).config_.stack_state);
        }
        unique_ptr_MarkerBase::reset_MarkerBase_ptr(
            &raw mut (*this).base_HeapBase.marker_,
            std::ptr::null_mut::<MarkerBase>(),
        );
        HeapBase::ExecutePreFinalizers(this as *mut HeapBase);
        HeapBase::ResetRememberedSet(this as *mut HeapBase);
        HeapBase::FilterSampledObjects(this as *mut HeapBase);
        rt::local!(no_gc, NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(no_gc, &raw mut (*this).base_HeapBase.base_HeapHandle);
        let _no_gc = rt::guard(no_gc);
        let sweeping_config = SweepingConfig {
            sweeping_type: (*this).config_.sweeping_type,
            compactable_space_handling: sweeping_config_compactable_space_handling::kSweep,
            free_memory_handling: (*this).config_.free_memory_handling,
        };
        Sweeper::Start(&raw mut (*this).base_HeapBase.sweeper_, sweeping_config);
        if (*this).config_.sweeping_type == heap_sweeping_type::kAtomic {
            Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
        }
        (*this).base_HeapBase.in_atomic_pause_ = false;
    }

    pub unsafe fn EnableGenerationalGC(this: *mut Self) { (*this).generational_gc_enabled_ = true; }

    pub unsafe fn DisableHeapGrowingForTesting(this: *mut Self) {
        HeapGrowing::DisableForTesting(&raw mut (*this).growing_);
    }

    pub unsafe fn FinalizeIncrementalGarbageCollectionIfNeeded(this: *mut Self, stack_state: EmbedderStackState) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            HeapBase::stats_collector(this as *mut HeapBase),
            StatsCollector::kMarkIncrementalFinalize,
        ));
        Self::FinalizeGarbageCollection(this, stack_state);
    }

    pub unsafe fn StartIncrementalGarbageCollectionForTesting(this: *mut Self) {
        Self::StartGarbageCollection(
            this,
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state: embedder_stack_state::kNoHeapPointers,
                marking_type: heap_marking_type::kIncrementalAndConcurrent,
                sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
                free_memory_handling: free_memory_handling::kRetainMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
    }

    pub unsafe fn FinalizeIncrementalGarbageCollectionForTesting(this: *mut Self, stack_state: EmbedderStackState) {
        Self::FinalizeGarbageCollection(this, stack_state);
        Sweeper::FinishIfRunning(&raw mut (*this).base_HeapBase.sweeper_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_vtable {
    pub OnMove: unsafe fn(*mut Heap, *mut u8, *mut u8, usize),
    pub destroy: unsafe fn(*mut Heap),
    pub delete: unsafe fn(*mut Heap),
    pub stack: unsafe fn(*mut Heap) -> *mut Stack,
    pub set_override_stack_state: unsafe fn(*mut Heap, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut Heap),
    pub IsGCForbidden: unsafe fn(*const Heap) -> bool,
    pub StartIncrementalGarbageCollectionForTesting: unsafe fn(*mut Heap),
    pub FinalizeIncrementalGarbageCollectionForTesting: unsafe fn(*mut Heap, EmbedderStackState),
    pub CurrentThreadIsHeapThread: unsafe fn(*const Heap) -> bool,
    pub FinalizeIncrementalGarbageCollectionIfNeeded: unsafe fn(*mut Heap, EmbedderStackState),
    pub IsGCAllowed: unsafe fn(*const Heap) -> bool,
    pub CollectGarbage: unsafe fn(*mut Heap, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut Heap, GCConfig),
    pub RetryAllocate: unsafe fn(*mut Heap, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const Heap) -> usize,
    pub overridden_stack_state: unsafe fn(*const Heap) -> __Cr_optional_15d95<i32>,
    pub UpdateAllocationTimeout: unsafe fn(*mut Heap) -> __Cr_optional_15d95<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    pub base_HeapBase: HeapBase,
    pub base_Heap: crate::include::cppgc::heap::Heap,
    pub base_GarbageCollector: GarbageCollector,
    pub config_: GCConfig,
    pub gc_invoker_: GCInvoker,
    pub growing_: HeapGrowing,
    pub generational_gc_enabled_: bool,
    pub epoch_: usize,
    pub override_stack_state_: __Cr_optional_15d95<i32>,
}

pub static Heap_VTABLE: rt::Const<(
    rt::VTable<Heap_vtable>,
    rt::VTable<crate::include::cppgc::heap::Heap_vtable>,
    rt::VTable<GarbageCollector_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Heap_vtable {
            OnMove: |p0, p1, p2, p3| unsafe { HeapBase::OnMove(p0 as *mut HeapBase, p1, p2, p3) },
            destroy: Heap::dtor,
            delete: |p0| unsafe {
                Heap::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            stack: |p0| unsafe { HeapBase::stack(p0 as *mut HeapBase) },
            set_override_stack_state: Heap::set_override_stack_state,
            clear_overridden_stack_state: Heap::clear_overridden_stack_state,
            IsGCForbidden: |p0| unsafe { HeapBase::IsGCForbidden(p0 as *const HeapBase) },
            StartIncrementalGarbageCollectionForTesting: Heap::StartIncrementalGarbageCollectionForTesting,
            FinalizeIncrementalGarbageCollectionForTesting: Heap::FinalizeIncrementalGarbageCollectionForTesting,
            CurrentThreadIsHeapThread: |p0| unsafe { HeapBase::CurrentThreadIsHeapThread(p0 as *const HeapBase) },
            FinalizeIncrementalGarbageCollectionIfNeeded: Heap::FinalizeIncrementalGarbageCollectionIfNeeded,
            IsGCAllowed: |p0| unsafe { HeapBase::IsGCAllowed(p0 as *const HeapBase) },
            CollectGarbage: Heap::CollectGarbage,
            StartIncrementalGarbageCollection: Heap::StartIncrementalGarbageCollection,
            RetryAllocate: Heap::RetryAllocate,
            epoch: Heap::epoch,
            overridden_stack_state: Heap::overridden_stack_state,
            UpdateAllocationTimeout: Heap::UpdateAllocationTimeout,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_Heap) as isize),
        type_info: std::ptr::null(),
        slots: crate::include::cppgc::heap::Heap_vtable {
            destroy: |p0| unsafe { Heap::dtor((p0 as *mut u8).sub(offset_of!(Heap, base_Heap)) as *mut Heap) },
            delete: |p0| unsafe {
                Heap::dtor((p0 as *mut u8).sub(offset_of!(Heap, base_Heap)) as *mut Heap);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(Heap, base_Heap)) as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_GarbageCollector) as isize),
        type_info: std::ptr::null(),
        slots: GarbageCollector_vtable {
            CollectGarbage: |p0, p1| unsafe {
                Heap::CollectGarbage((p0 as *mut u8).sub(offset_of!(Heap, base_GarbageCollector)) as *mut Heap, p1)
            },
            StartIncrementalGarbageCollection: |p0, p1| unsafe {
                Heap::StartIncrementalGarbageCollection(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_GarbageCollector)) as *mut Heap,
                    p1,
                )
            },
            RetryAllocate: |p0, p1| unsafe {
                Heap::RetryAllocate((p0 as *mut u8).sub(offset_of!(Heap, base_GarbageCollector)) as *mut Heap, p1)
            },
            epoch: |p0| unsafe {
                Heap::epoch((p0 as *const u8).sub(offset_of!(Heap, base_GarbageCollector)) as *const Heap)
            },
            overridden_stack_state: |p0| unsafe {
                Heap::overridden_stack_state(
                    (p0 as *const u8).sub(offset_of!(Heap, base_GarbageCollector)) as *const Heap
                )
            },
            set_override_stack_state: |p0, p1| unsafe {
                Heap::set_override_stack_state(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_GarbageCollector)) as *mut Heap,
                    p1,
                )
            },
            clear_overridden_stack_state: |p0| unsafe {
                Heap::clear_overridden_stack_state(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_GarbageCollector)) as *mut Heap
                )
            },
            UpdateAllocationTimeout: |p0| unsafe {
                Heap::UpdateAllocationTimeout((p0 as *mut u8).sub(offset_of!(Heap, base_GarbageCollector)) as *mut Heap)
            },
        },
    },
));

impl Heap {
    #[inline]
    pub unsafe fn internal_From_Heap_ptr_ec67b(heap: *mut crate::include::cppgc::heap::Heap) -> *mut Self {
        if heap.is_null() {
            std::ptr::null_mut::<Self>()
        } else {
            (heap as *mut u8).sub(offset_of!(Self, base_Heap)) as *mut Self
        }
    }

    #[inline]
    pub unsafe fn internal_From_Heap_ptr_4607c(heap: *const crate::include::cppgc::heap::Heap) -> *const Self {
        if heap.is_null() {
            std::ptr::null::<Self>()
        } else {
            (heap as *const u8).sub(offset_of!(Self, base_Heap)) as *const Self
        }
    }

    #[inline]
    pub unsafe fn AsBase(this: *mut Self) -> *mut HeapBase { this as *mut HeapBase }

    #[inline]
    pub unsafe fn AsBase_const(this: *const Self) -> *const HeapBase { this as *const HeapBase }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch_ }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> __Cr_optional_15d95<i32> {
        (*this).override_stack_state_
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        rt::check!(!(*this).override_stack_state_.__Cr_to_bool_const_b2e93(), V8_Fatal, c"!override_stack_state_");
        (*this).override_stack_state_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(state);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        __Cr___optional_destruct_base_48189::<i32>::reset(
            &raw mut (*this).override_stack_state_.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> __Cr_optional_15d95<i32> {
        __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
    }
}
