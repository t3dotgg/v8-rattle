// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap.cc, src/heap/cppgc-internal/heap.h

use std::ptr;
use crate::include::cppgc::heap;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::TaskRunner;
use crate::lib::absl::functional::function_ref;
use crate::lib::memory::{Delete, default_delete, make_unique_8, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalDestructBaseTrue, optional};
use crate::lib::type_traits::Call_2;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_le_2, unimplemented, v8_fatal};
use crate::src::copies::lib::memory::make_unique_heap;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollectorVtable};
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, MarkingConfig, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::heap::cppgc_internal::stats_collector::{
    InternalScope, ScopeContext, StatsCollector, StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    pub base_heap_base: HeapBase,
    pub base_heap: heap::Heap,
    pub base_garbage_collector: GarbageCollector,
    pub config: GCConfig,
    pub gc_invoker: GCInvoker,
    pub growing: HeapGrowing,
    pub generational_gc_enabled: bool,
    pub epoch: usize,
    pub override_stack_state: optional<EmbedderStackState>,
}

impl Heap {
    #[inline]
    pub unsafe fn from_mut(heap: *mut heap::Heap) -> *mut Self {
        if heap.is_null() { ptr::null_mut() } else { (heap as *mut u8).sub(offset_of!(Self, base_heap)) as *mut Self }
    }

    #[inline]
    pub unsafe fn from(heap: *const heap::Heap) -> *const Self {
        if heap.is_null() { ptr::null() } else { (heap as *const u8).sub(offset_of!(Self, base_heap)) as *const Self }
    }

    #[inline]
    pub unsafe fn as_base_mut(this: *mut Self) -> *mut HeapBase { this as *mut HeapBase }

    #[inline]
    pub unsafe fn as_base(this: *const Self) -> *const HeapBase { this as *const HeapBase }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        (*this).override_stack_state
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {
        check!(!(*this).override_stack_state.to_bool(), c"!override_stack_state_");
        (*this).override_stack_state = optional::from_value_ref(state);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        OptionalDestructBaseTrue::reset(&raw mut (*this).override_stack_state.base.base.base.base.base.base);
    }

    #[inline]
    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVtable {
    pub on_move: unsafe fn(*mut Heap, *mut u8, *mut u8, usize),
    pub destroy: unsafe fn(*mut Heap),
    pub delete: unsafe fn(*mut Heap),
    pub stack: unsafe fn(*mut Heap) -> *mut Stack,
    pub set_override_stack_state: unsafe fn(*mut Heap, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut Heap),
    pub is_gc_forbidden: unsafe fn(*const Heap) -> bool,
    pub start_incremental_garbage_collection_for_testing: unsafe fn(*mut Heap),
    pub finalize_incremental_garbage_collection_for_testing: unsafe fn(*mut Heap, i32),
    pub current_thread_is_heap_thread: unsafe fn(*const Heap) -> bool,
    pub finalize_incremental_garbage_collection_if_needed: unsafe fn(*mut Heap, i32),
    pub is_gc_allowed: unsafe fn(*const Heap) -> bool,
    pub collect_garbage: unsafe fn(*mut Heap, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut Heap, GCConfig),
    pub retry_allocate: unsafe fn(*mut Heap, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const Heap) -> usize,
    pub overridden_stack_state: unsafe fn(*const Heap) -> optional<EmbedderStackState>,
    pub update_allocation_timeout: unsafe fn(*mut Heap) -> optional<i32>,
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_VTABLE: rt::Const<(
    rt::VTable<HeapVtable>,
    rt::VTable<heap::HeapVtable>,
    rt::VTable<GarbageCollectorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapVtable {
            on_move: |p0, p1, p2, p3| unsafe { HeapBase::on_move(p0 as *mut HeapBase, p1, p2, p3) },
            destroy: Heap::destroy,
            delete: |p0| unsafe {
                Heap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            stack: |p0| unsafe { HeapBase::stack(p0 as *mut HeapBase) },
            set_override_stack_state: |p0, p1| unsafe {
                Heap::set_override_stack_state(p0, EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: Heap::clear_overridden_stack_state,
            is_gc_forbidden: |p0| unsafe { HeapBase::is_gc_forbidden(p0 as *const HeapBase) },
            start_incremental_garbage_collection_for_testing: Heap::start_incremental_garbage_collection_for_testing,
            finalize_incremental_garbage_collection_for_testing: |p0, p1| unsafe {
                Heap::finalize_incremental_garbage_collection_for_testing(p0, EmbedderStackState::from_raw(p1))
            },
            current_thread_is_heap_thread: |p0| unsafe {
                HeapBase::current_thread_is_heap_thread(p0 as *const HeapBase)
            },
            finalize_incremental_garbage_collection_if_needed: |p0, p1| unsafe {
                Heap::finalize_incremental_garbage_collection_if_needed(p0, EmbedderStackState::from_raw(p1))
            },
            is_gc_allowed: |p0| unsafe { HeapBase::is_gc_allowed(p0 as *const HeapBase) },
            collect_garbage: Heap::collect_garbage,
            start_incremental_garbage_collection: Heap::start_incremental_garbage_collection,
            retry_allocate: Heap::retry_allocate,
            epoch: Heap::epoch,
            overridden_stack_state: Heap::overridden_stack_state,
            update_allocation_timeout: Heap::update_allocation_timeout,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_heap) as isize),
        type_info: ptr::null(),
        slots: heap::HeapVtable {
            destroy: |p0| unsafe { Heap::destroy((p0 as *mut u8).sub(offset_of!(Heap, base_heap)) as *mut Heap) },
            delete: |p0| unsafe {
                Heap::destroy((p0 as *mut u8).sub(offset_of!(Heap, base_heap)) as *mut Heap);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(Heap, base_heap)) as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_garbage_collector) as isize),
        type_info: ptr::null(),
        slots: GarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe {
                Heap::collect_garbage((p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap, p1)
            },
            start_incremental_garbage_collection: |p0, p1| unsafe {
                Heap::start_incremental_garbage_collection(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap,
                    p1,
                )
            },
            retry_allocate: |p0, p1| unsafe {
                Heap::retry_allocate((p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap, p1)
            },
            epoch: |p0| unsafe {
                Heap::epoch((p0 as *const u8).sub(offset_of!(Heap, base_garbage_collector)) as *const Heap)
            },
            overridden_stack_state: |p0| unsafe {
                Heap::overridden_stack_state(
                    (p0 as *const u8).sub(offset_of!(Heap, base_garbage_collector)) as *const Heap
                )
            },
            set_override_stack_state: |p0, p1| unsafe {
                Heap::set_override_stack_state(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap,
                    EmbedderStackState::from_raw(p1),
                )
            },
            clear_overridden_stack_state: |p0| unsafe {
                Heap::clear_overridden_stack_state(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap
                )
            },
            update_allocation_timeout: |p0| unsafe {
                Heap::update_allocation_timeout(
                    (p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)) as *mut Heap
                )
            },
        },
    },
));

impl heap::Heap {
    /// Creates a new heap that can be used for object allocation.
    ///
    /// \param platform implemented and provided by the embedder.
    /// \param options HeapOptions specifying various properties for the Heap.
    /// \returns a new Heap instance.
    pub unsafe fn create(
        mut platform: shared_ptr<Platform>,
        options: *mut HeapOptions,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _platform = rt::guard(&raw mut platform);
        // DCHECK(platform.get());
        unique_ptr::from_unique_ptr_2::<_, HeapBase>(&mut rt::scoped(make_unique_heap(&raw mut platform, options)).0)
    }

    /// Forces garbage collection.
    ///
    /// \param source String specifying the source (or caller) triggering a
    ///  forced garbage collection.
    /// \param reason String specifying the reason for the forced garbage
    ///  collection.
    /// \param stack_state The embedder stack state, see StackState.
    pub unsafe fn force_garbage_collection_slow(
        this: *mut Self,
        source: *const i8,
        reason: *const i8,
        stack_state: EmbedderStackState,
    ) {
        Heap::collect_garbage(
            Heap::from_mut(this),
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                is_forced_gc: IsForcedGC::Forced,
            },
        );
    }

    /// \returns the opaque handle for allocating objects using
    /// `MakeGarbageCollected()`.
    pub unsafe fn get_allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        HeapBase::object_allocator(Heap::from_mut(this) as *mut HeapBase) as *mut AllocationHandle
    }

    /// \returns the opaque heap handle which may be used to refer to this heap in
    ///  other APIs. Valid as long as the underlying `Heap` is alive.
    pub unsafe fn get_heap_handle(this: *mut Self) -> *mut HeapHandle {
        &raw mut (*Heap::from_mut(this)).base_heap_base.base_heap_handle
    }
}

pub unsafe fn check_config(config: GCConfig, marking_support: HeapMarkingType, sweeping_support: HeapSweepingType) {
    check_le_2!(
        config.marking_type as i32,
        marking_support as i32,
        c"static_cast<int>(config.marking_type) <= static_cast<int>(marking_support)"
    );
    check_le_2!(
        config.sweeping_type as i32,
        sweeping_support as i32,
        c"static_cast<int>(config.sweeping_type) <= static_cast<int>(sweeping_support)"
    );
}

impl Heap {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self, mut platform: shared_ptr<Platform>, options: *mut HeapOptions) {
        let _platform = rt::guard(&raw mut platform);
        (*this).base_heap_base.base_move_listener.vptr = rt::table!(HEAP_VTABLE);
        (*this).base_heap.vptr = rt::table!(HEAP_VTABLE, 1);
        (*this).base_garbage_collector.vptr = rt::table!(HEAP_VTABLE, 2);
        HeapBase::construct(
            this as *mut HeapBase,
            shared_ptr::new_copy(platform),
            &raw const (*options).custom_spaces,
            (*options).stack_support,
            (*options).marking_support,
            (*options).sweeping_support,
            &raw mut (*this).gc_invoker.base,
            (*options).stack_start_marker,
            (*options).allocation_sampler,
        );
        *rt::base_after::<HeapBase, _, heap::Heap>(this) = heap::Heap::new();
        (*this).base_garbage_collector = GarbageCollector::new();
        (*this).base_heap_base.base_move_listener.vptr = rt::table!(HEAP_VTABLE);
        (*this).base_heap.vptr = rt::table!(HEAP_VTABLE, 1);
        (*this).base_garbage_collector.vptr = rt::table!(HEAP_VTABLE, 2);
        (*this).config = GCConfig::new();
        GCInvoker::construct(
            &raw mut (*this).gc_invoker,
            &raw mut (*this).base_garbage_collector,
            (*this).base_heap_base.platform.get(),
            (*options).stack_support,
        );
        HeapGrowing::construct(
            &raw mut (*this).growing,
            &raw mut (*this).gc_invoker as *mut GarbageCollector,
            (*this).base_heap_base.stats_collector.get(),
            (*options).resource_constraints,
            (*options).marking_support,
            (*options).sweeping_support,
        );
        (*this).generational_gc_enabled = false;
        (*this).epoch = 0;
        (*this).override_stack_state = optional::<EmbedderStackState>::new_embedder_stack_state();
        rt::check!(
            !{
                rt::temp!(t, shared_ptr<TaskRunner>);
                !(!!matches!((*options).marking_support, HeapMarkingType::Atomic)
                    || (*{
                        *t.p() = Platform::get_foreground_task_runner((*this).base_heap_base.platform.arrow());
                        t.live()
                    })
                    .to_bool())
            },
            v8_fatal,
            c"options.marking_support != HeapBase::MarkingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        rt::check!(
            !{
                rt::temp!(t, shared_ptr<TaskRunner>);
                !(!!matches!((*options).sweeping_support, HeapSweepingType::Atomic)
                    || (*{
                        *t.p() = Platform::get_foreground_task_runner((*this).base_heap_base.platform.arrow());
                        t.live()
                    })
                    .to_bool())
            },
            v8_fatal,
            c"options.sweeping_support != HeapBase::SweepingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        ObjectAllocator::update_allocation_timeout(HeapBase::object_allocator(this as *mut HeapBase));
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const HeapVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        // Gracefully finish already running GC if any, but don't finalize live
        // objects.
        Self::finalize_incremental_garbage_collection_if_running(
            this,
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
        {
            rt::object!(no_gc = NoGarbageCollectionScope::construct(&raw mut (*this).base_heap_base.base_heap_handle));
            Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
        }
        HeapGrowing::destroy(&raw mut (*this).growing);
        GCInvoker::destroy(&raw mut (*this).gc_invoker);
        heap::Heap::destroy(rt::base_after::<HeapBase, _, _>(this));
        HeapBase::destroy(this as *mut HeapBase);
    }
}

rt::forward!(Heap as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Heap {
    pub unsafe fn collect_garbage(this: *mut Self, config: GCConfig) {
        rt::dcheck!(matches!(config.marking_type, HeapMarkingType::Atomic));
        check_config(config, (*this).base_heap_base.marking_support, (*this).base_heap_base.sweeping_support);
        if !HeapBase::is_gc_allowed(this as *const HeapBase) {
            return;
        }
        (*this).config = config;
        if !HeapBase::is_marking(this as *const HeapBase) {
            Self::start_garbage_collection(this, config);
        }
        rt::dcheck!(HeapBase::is_marking(this as *const HeapBase));
        Self::finalize_garbage_collection(this, config.stack_state);
    }

    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, config: GCConfig) {
        rt::dcheck!(!matches!(config.marking_type, HeapMarkingType::Atomic));
        rt::dcheck!(!matches!((*this).base_heap_base.marking_support, HeapMarkingType::Atomic));
        check_config(config, (*this).base_heap_base.marking_support, (*this).base_heap_base.sweeping_support);
        if HeapBase::is_marking(this as *const HeapBase) || HeapBase::in_no_gc_scope(this as *const HeapBase) {
            return;
        }
        (*this).config = config;
        Self::start_garbage_collection(this, config);
    }

    pub unsafe fn retry_allocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        unimplemented!()
    }

    pub unsafe fn finalize_incremental_garbage_collection_if_running(this: *mut Self, config: GCConfig) {
        check_config(config, (*this).base_heap_base.marking_support, (*this).base_heap_base.sweeping_support);
        if !HeapBase::is_marking(this as *const HeapBase) {
            return;
        }
        rt::dcheck!(!HeapBase::in_no_gc_scope(this as *const HeapBase));
        rt::dcheck!(!matches!((*this).config.marking_type, HeapMarkingType::Atomic));
        (*this).config = config;
        Self::finalize_garbage_collection(this, config.stack_state);
    }

    pub unsafe fn start_garbage_collection(this: *mut Self, config: GCConfig) {
        rt::dcheck!(!HeapBase::is_marking(this as *const HeapBase));
        rt::dcheck!(!HeapBase::in_no_gc_scope(this as *const HeapBase));
        // Finish sweeping in case it is still running.
        Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
        (*this).epoch = (*this).epoch.wrapping_add(1);
        if matches!(config.collection_type, CollectionType::Major)
            && HeapBase::generational_gc_supported(this as *const HeapBase)
        {
            StatsCollector::notify_unmarking_started(
                HeapBase::stats_collector(this as *mut HeapBase),
                config.collection_type,
            );
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(this as *mut HeapBase),
                StatsCollectorScopeId::Unmark,
            ));
            rt::local!(unmarker = SequentialUnmarker::construct(HeapBase::raw_heap_mut(this as *mut HeapBase)));
        }
        let marking_config = MarkingConfig {
            collection_type: config.collection_type,
            stack_state: config.stack_state,
            marking_type: config.marking_type,
            is_forced_gc: config.is_forced_gc,
        };
        unique_ptr::assign(
            &raw mut (*this).base_heap_base.marker,
            &mut rt::scoped(make_unique_8::<Marker, _, _, _>(
                Self::as_base_mut(this),
                (*this).base_heap_base.platform.get(),
                marking_config,
            ))
            .0,
        );
        MarkerBase::start_marking((*this).base_heap_base.marker.arrow());
    }

    pub unsafe fn finalize_garbage_collection(this: *mut Self, stack_state: EmbedderStackState) {
        Stack::set_marker_if_needed_and_callback(
            HeapBase::stack(this as *mut HeapBase),
            function_ref::FunctionRef::new::<FinalizeGarbageCollectionClosure, *mut FinalizeGarbageCollectionClosure>(
                &mut FinalizeGarbageCollectionClosure { this_: this, stack_state },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizeGarbageCollectionClosure {
    pub this_: *mut Heap,
    pub stack_state: EmbedderStackState,
}

impl FinalizeGarbageCollectionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Heap::finalize_garbage_collection_impl((*this).this_, (*this).stack_state);
    }
}

rt::forward!(FinalizeGarbageCollectionClosure as Call_2: call(this: *const Self) = Self::call);

impl Heap {
    pub unsafe fn finalize_garbage_collection_impl(this: *mut Self, stack_state: EmbedderStackState) {
        rt::dcheck!(HeapBase::is_marking(this as *const HeapBase));
        rt::dcheck!(!HeapBase::in_no_gc_scope(this as *const HeapBase));
        check!(!HeapBase::is_gc_forbidden(this as *const HeapBase), c"!IsGCForbidden()");
        (*this).config.stack_state = stack_state;
        (*this).base_heap_base.in_atomic_pause = true;
        // Check if the young generation was enabled. We must enable young generation
        // before calling the custom weak callbacks to make sure that the callbacks
        // for old objects are registered in the remembered set.
        if (*this).generational_gc_enabled {
            HeapBase::enable_generational_gc(this as *mut HeapBase);
        }
        {
            // This guards atomic pause marking, meaning that no internal method or
            // external callbacks are allowed to allocate new objects.
            rt::object!(
                no_gc_scope =
                    DisallowGarbageCollectionScope::construct(&raw mut (*this).base_heap_base.base_heap_handle)
            );
            MarkerBase::finish_marking((*this).base_heap_base.marker.arrow(), (*this).config.stack_state);
        }
        unique_ptr::<MarkerBase, default_delete<MarkerBase>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).base_heap_base.marker,
            ptr::null_mut(),
        );
        HeapBase::execute_pre_finalizers(this as *mut HeapBase);
        // DCHECK_EQ(0u, bytes_allocated_in_prefinalizers);
        HeapBase::reset_remembered_set(this as *mut HeapBase);
        HeapBase::filter_sampled_objects(this as *mut HeapBase);
        rt::object!(no_gc = NoGarbageCollectionScope::construct(&raw mut (*this).base_heap_base.base_heap_handle));
        let sweeping_config = SweepingConfig {
            sweeping_type: (*this).config.sweeping_type,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: (*this).config.free_memory_handling,
        };
        Sweeper::start(&raw mut (*this).base_heap_base.sweeper, sweeping_config);
        if matches!((*this).config.sweeping_type, HeapSweepingType::Atomic) {
            Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
        }
        (*this).base_heap_base.in_atomic_pause = false;
    }

    pub unsafe fn enable_generational_gc(this: *mut Self) {
        rt::dcheck!(!HeapBase::is_marking(this as *const HeapBase));
        rt::dcheck!(!(*this).generational_gc_enabled);
        (*this).generational_gc_enabled = true;
    }

    pub unsafe fn disable_heap_growing_for_testing(this: *mut Self) {
        HeapGrowing::disable_for_testing(&raw mut (*this).growing);
    }

    pub unsafe fn finalize_incremental_garbage_collection_if_needed(this: *mut Self, stack_state: EmbedderStackState) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(this as *mut HeapBase),
            StatsCollectorScopeId::MarkIncrementalFinalize,
        ));
        Self::finalize_garbage_collection(this, stack_state);
    }

    pub unsafe fn start_incremental_garbage_collection_for_testing(this: *mut Self) {
        rt::dcheck!(!HeapBase::is_marking(this as *const HeapBase));
        rt::dcheck!(!HeapBase::in_no_gc_scope(this as *const HeapBase));
        Self::start_garbage_collection(
            this,
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::NoHeapPointers,
                marking_type: HeapMarkingType::IncrementalAndConcurrent,
                sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
    }

    pub unsafe fn finalize_incremental_garbage_collection_for_testing(
        this: *mut Self,
        stack_state: EmbedderStackState,
    ) {
        rt::dcheck!(!HeapBase::in_no_gc_scope(this as *const HeapBase));
        rt::dcheck!(HeapBase::is_marking(this as *const HeapBase));
        Self::finalize_garbage_collection(this, stack_state);
        Sweeper::finish_if_running(&raw mut (*this).base_heap_base.sweeper);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
