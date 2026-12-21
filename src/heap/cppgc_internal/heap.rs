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
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_le, unimplemented, v8_fatal};
use crate::src::copies::lib::memory::{make_unique_marker, make_unique_with_args_heap};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollectorVtable};
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, MarkingConfig, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory};
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub override_stack_state: optional_2<EmbedderStackState>,
}

rt::derives!(Heap, base_heap_base: HeapBase);

impl Heap {
    #[inline]
    pub unsafe fn from_mut(heap: Ptr<heap::Heap>) -> Ptr<Self> {
        if heap.is_null() { Ptr::null() } else { heap.cast::<u8>().sub(offset_of!(Self, base_heap)).cast() }
    }

    #[inline]
    pub unsafe fn from(heap: Ptr<heap::Heap>) -> Ptr<Self> {
        if heap.is_null() { Ptr::null() } else { heap.cast::<u8>().sub(offset_of!(Self, base_heap)).cast() }
    }

    #[inline]
    pub unsafe fn as_base_mut(&self) -> Ptr<HeapBase> { self.p().cast() }

    #[inline]
    pub unsafe fn as_base(&self) -> Ptr<HeapBase> { self.p().cast() }

    #[inline]
    pub unsafe fn epoch(&self) -> usize { self.epoch }

    #[inline]
    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> { self.override_stack_state }

    #[inline]
    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {
        check!(!self.override_stack_state.to_bool(), c"!override_stack_state_");
        self.m().override_stack_state = optional_2::from_value_2(state);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(&self) { self.override_stack_state.reset(); }

    #[inline]
    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> { optional_2::from_nullopt_t(NULLOPT) }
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
    pub overridden_stack_state: unsafe fn(*const Heap) -> optional_2<EmbedderStackState>,
    pub update_allocation_timeout: unsafe fn(*mut Heap) -> optional_2<i32>,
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
            on_move: |p0, p1, p2, p3| unsafe { Ptr::new(p0 as *mut HeapBase).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            stack: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut HeapBase).stack();
                p_.raw()
            },
            set_override_stack_state: |p0, p1| unsafe {
                (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
            is_gc_forbidden: |p0| unsafe { Ptr::new(p0 as *mut HeapBase).is_gc_forbidden() },
            start_incremental_garbage_collection_for_testing: |p0| unsafe {
                (*p0).start_incremental_garbage_collection_for_testing()
            },
            finalize_incremental_garbage_collection_for_testing: |p0, p1| unsafe {
                (*p0).finalize_incremental_garbage_collection_for_testing(EmbedderStackState::from_raw(p1))
            },
            current_thread_is_heap_thread: |p0| unsafe {
                Ptr::new(p0 as *mut HeapBase).current_thread_is_heap_thread()
            },
            finalize_incremental_garbage_collection_if_needed: |p0, p1| unsafe {
                (*p0).finalize_incremental_garbage_collection_if_needed(EmbedderStackState::from_raw(p1))
            },
            is_gc_allowed: |p0| unsafe { Ptr::new(p0 as *mut HeapBase).is_gc_allowed() },
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
            start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
            retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
            epoch: |p0| unsafe { (*p0).epoch() },
            overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
            update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_heap) as isize),
        type_info: ptr::null(),
        slots: heap::HeapVtable {
            destroy: |p0| unsafe { Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_heap)).cast::<Heap>().destroy() },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_heap)).cast::<Heap>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_heap)).cast::<rt::c_void>());
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Heap, base_garbage_collector) as isize),
        type_info: ptr::null(),
        slots: GarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)).cast::<Heap>().collect_garbage(p1)
            },
            start_incremental_garbage_collection: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .start_incremental_garbage_collection(p1)
            },
            retry_allocate: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)).cast::<Heap>().retry_allocate(p1)
            },
            epoch: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Heap, base_garbage_collector)).cast::<Heap>().epoch()
            },
            overridden_stack_state: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .overridden_stack_state()
            },
            set_override_stack_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .clear_overridden_stack_state()
            },
            update_allocation_timeout: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Heap, base_garbage_collector))
                    .cast::<Heap>()
                    .update_allocation_timeout()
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
        options: Ptr<HeapOptions>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _platform = rt::guard(platform.p());
        // DCHECK(platform.get());
        unique_ptr::from_unique_ptr_2::<_, HeapBase>(Ptr::to(
            &mut rt::scoped(make_unique_with_args_heap(platform.p(), options)).0,
        ))
    }

    /// Forces garbage collection.
    ///
    /// \param source String specifying the source (or caller) triggering a
    ///  forced garbage collection.
    /// \param reason String specifying the reason for the forced garbage
    ///  collection.
    /// \param stack_state The embedder stack state, see StackState.
    pub unsafe fn force_garbage_collection_slow(
        &self,
        source: Ptr<i8>,
        reason: Ptr<i8>,
        stack_state: EmbedderStackState,
    ) {
        Heap::from_mut(self.p()).collect_garbage(GCConfig {
            collection_type: CollectionType::Major,
            stack_state,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::ReleaseMemory,
            is_forced_gc: IsForcedGC::Forced,
        });
    }

    /// \returns the opaque handle for allocating objects using
    /// `make_garbage_collected()`.
    pub unsafe fn get_allocation_handle(&self) -> Ptr<AllocationHandle> {
        Heap::from_mut(self.p()).object_allocator().cast()
    }

    /// \returns the opaque heap handle which may be used to refer to this heap in
    ///  other APIs. Valid as long as the underlying `Heap` is alive.
    pub unsafe fn get_heap_handle(&self) -> Ptr<HeapHandle> { Heap::from_mut(self.p()).base_heap_handle.p() }
}

pub unsafe fn check_config(config: GCConfig, marking_support: HeapMarkingType, sweeping_support: HeapSweepingType) {
    check_le!(
        config.marking_type as i32,
        marking_support as i32,
        c"static_cast<int>(config.marking_type) <= static_cast<int>(marking_support)"
    );
    check_le!(
        config.sweeping_type as i32,
        sweeping_support as i32,
        c"static_cast<int>(config.sweeping_type) <= static_cast<int>(sweeping_support)"
    );
}

impl Heap {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, mut platform: shared_ptr<Platform>, options: Ptr<HeapOptions>) {
        let _platform = rt::guard(platform.p());
        self.m().vptr = Ptr::new(rt::table!(HEAP_VTABLE));
        self.m().base_heap.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 1));
        self.m().base_garbage_collector.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 2));
        HeapBase::construct(
            self,
            shared_ptr::new_copy(platform),
            options.custom_spaces.p(),
            options.stack_support,
            options.marking_support,
            options.sweeping_support,
            self.gc_invoker.base.p(),
            options.stack_start_marker,
            options.allocation_sampler,
        );
        *rt::base_after!(self.p(), HeapBase, heap::Heap).m() = heap::Heap::new();
        self.m().base_garbage_collector = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(HEAP_VTABLE));
        self.m().base_heap.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 1));
        self.m().base_garbage_collector.vptr = Ptr::new(rt::table!(HEAP_VTABLE, 2));
        self.m().config = GCConfig::new();
        self.gc_invoker.construct(self.base_garbage_collector.p(), self.platform.get(), options.stack_support);
        self.growing.construct(
            self.gc_invoker.p().cast(),
            self.stats_collector.get(),
            options.resource_constraints,
            options.marking_support,
            options.sweeping_support,
        );
        self.m().generational_gc_enabled = false;
        self.m().epoch = 0;
        self.m().override_stack_state = optional_2::<EmbedderStackState>::new();
        rt::check!(
            !!(!!matches!(options.marking_support, HeapMarkingType::Atomic) || {
                rt::scoped!(shared_ptr<TaskRunner>, t = self.platform.get_foreground_task_runner());
                t.to_bool()
            }),
            v8_fatal,
            c"options.marking_support != HeapBase::MarkingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        rt::check!(
            !!(!!matches!(options.sweeping_support, HeapSweepingType::Atomic) || {
                rt::scoped!(shared_ptr<TaskRunner>, t = self.platform.get_foreground_task_runner());
                t.to_bool()
            }),
            v8_fatal,
            c"options.sweeping_support != HeapBase::SweepingType::kAtomic implies platform_->GetForegroundTaskRunner()"
        );
        self.object_allocator().update_allocation_timeout();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        {
            // Gracefully finish already running GC if any, but don't finalize live
            // objects.
            self.finalize_incremental_garbage_collection_if_running(GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            });
            rt::object!(no_gc = NoGarbageCollectionScope::construct(self.base_heap_handle.p()));
            self.sweeper.finish_if_running();
        }
        self.growing.destroy();
        self.gc_invoker.destroy();
        rt::base_after!(self.p(), HeapBase, heap::Heap).destroy();
        HeapBase::destroy(self);
    }

    pub unsafe fn collect_garbage(&self, config: GCConfig) {
        rt::dcheck!(matches!(config.marking_type, HeapMarkingType::Atomic));
        check_config(config, self.marking_support, self.sweeping_support);
        if !self.is_gc_allowed() {
            return;
        }
        self.m().config = config;
        if !self.is_marking() {
            self.start_garbage_collection(config);
        }
        rt::dcheck!(HeapBase::is_marking(self));
        self.finalize_garbage_collection(config.stack_state);
    }

    pub unsafe fn start_incremental_garbage_collection(&self, config: GCConfig) {
        rt::dcheck!(!matches!(config.marking_type, HeapMarkingType::Atomic));
        rt::dcheck!(!matches!(self.marking_support, HeapMarkingType::Atomic));
        check_config(config, self.marking_support, self.sweeping_support);
        if self.is_marking() || self.in_no_gc_scope() {
            return;
        }
        self.m().config = config;
        self.start_garbage_collection(config);
    }

    pub unsafe fn retry_allocate(&self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool { unimplemented!() }

    pub unsafe fn finalize_incremental_garbage_collection_if_running(&self, config: GCConfig) {
        check_config(config, self.marking_support, self.sweeping_support);
        if !self.is_marking() {
            return;
        }
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        rt::dcheck!(!matches!(self.config.marking_type, HeapMarkingType::Atomic));
        self.m().config = config;
        self.finalize_garbage_collection(config.stack_state);
    }

    pub unsafe fn start_garbage_collection(&self, config: GCConfig) {
        rt::dcheck!(!HeapBase::is_marking(self));
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        // Finish sweeping in case it is still running.
        self.sweeper.finish_if_running();
        self.m().epoch = self.epoch.wrapping_add(1);
        if matches!(config.collection_type, CollectionType::Major) && self.generational_gc_supported() {
            self.stats_collector().notify_unmarking_started(config.collection_type);
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(self.stats_collector(), StatsCollectorScopeId::Unmark));
            rt::local!(unmarker = SequentialUnmarker::construct(self.raw_heap_mut()));
        }
        let marking_config = MarkingConfig {
            collection_type: config.collection_type,
            stack_state: config.stack_state,
            marking_type: config.marking_type,
            is_forced_gc: config.is_forced_gc,
        };
        self.marker.assign(Ptr::to(
            &mut rt::scoped(make_unique_marker(self.as_base_mut(), self.platform.get(), marking_config)).0,
        ));
        self.marker.start_marking();
    }

    pub unsafe fn finalize_garbage_collection(&self, stack_state: EmbedderStackState) {
        self.stack().set_marker_if_needed_and_callback(rt::function_ref!(move || {
            self.finalize_garbage_collection_impl(stack_state);
        }));
    }

    pub unsafe fn finalize_garbage_collection_impl(&self, stack_state: EmbedderStackState) {
        rt::dcheck!(HeapBase::is_marking(self));
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        check!(!self.is_gc_forbidden(), c"!IsGCForbidden()");
        self.m().config.stack_state = stack_state;
        self.m().in_atomic_pause = true;
        // Check if the young generation was enabled. We must enable young generation
        // before calling the custom weak callbacks to make sure that the callbacks
        // for old objects are registered in the remembered set.
        if self.generational_gc_enabled {
            HeapBase::enable_generational_gc(self);
        }
        {
            // This guards atomic pause marking, meaning that no internal method or
            // external callbacks are allowed to allocate new objects.
            rt::object!(no_gc_scope = DisallowGarbageCollectionScope::construct(self.base_heap_handle.p()));
            self.marker.finish_marking(self.config.stack_state);
        }
        self.marker.reset::<(), (), (), ()>(Ptr::null());
        self.execute_pre_finalizers();
        // DCHECK_EQ(0u, bytes_allocated_in_prefinalizers);
        self.reset_remembered_set();
        self.filter_sampled_objects();
        rt::object!(no_gc = NoGarbageCollectionScope::construct(self.base_heap_handle.p()));
        let sweeping_config = SweepingConfig {
            sweeping_type: self.config.sweeping_type,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: self.config.free_memory_handling,
        };
        self.sweeper.start(sweeping_config);
        if matches!(self.config.sweeping_type, HeapSweepingType::Atomic) {
            self.sweeper.finish_if_running();
        }
        self.m().in_atomic_pause = false;
    }

    pub unsafe fn enable_generational_gc(&self) {
        rt::dcheck!(!HeapBase::is_marking(self));
        rt::dcheck!(!self.generational_gc_enabled);
        self.m().generational_gc_enabled = true;
    }

    pub unsafe fn disable_heap_growing_for_testing(&self) { self.growing.disable_for_testing(); }

    pub unsafe fn finalize_incremental_garbage_collection_if_needed(&self, stack_state: EmbedderStackState) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.stats_collector(), StatsCollectorScopeId::MarkIncrementalFinalize
        ));
        self.finalize_garbage_collection(stack_state);
    }

    pub unsafe fn start_incremental_garbage_collection_for_testing(&self) {
        rt::dcheck!(!HeapBase::is_marking(self));
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        self.start_garbage_collection(GCConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::IncrementalAndConcurrent,
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        });
    }

    pub unsafe fn finalize_incremental_garbage_collection_for_testing(&self, stack_state: EmbedderStackState) {
        rt::dcheck!(!HeapBase::in_no_gc_scope(self));
        rt::dcheck!(HeapBase::is_marking(self));
        self.finalize_garbage_collection(stack_state);
        self.sweeper.finish_if_running();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
