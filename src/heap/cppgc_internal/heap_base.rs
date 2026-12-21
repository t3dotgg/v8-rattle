// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-base.cc, src/heap/cppgc-internal/heap-base.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType, StackStartMarker, StackSupport};
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_statistics::{DetailLevel, HeapStatistics};
use crate::include::cppgc::internal::caged_heap_local_data::{
    AdjacentCardsPolicy, AgeTable, AgeTableAge, CagedHeapLocalData,
};
use crate::include::cppgc::internal::name_trait::HeapObjectNameForUnnamedObject;
use crate::include::cppgc::internal::persistent_node::{
    CrossThreadPersistentRegion, PersistentRegion, PersistentRegionLock,
};
use crate::include::cppgc::platform::{AllocationSampler, Platform};
use crate::include::v8_platform::PageAllocator;
use crate::lib::algorithm::remove;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalCheckedAllocationSampler, optional_3};
use crate::lib::utility::IN_PLACE;
use crate::lib::vector::{VectorCustomSpaceBase, vector};
use crate::src::base::logging::{check, check_eq, check_le};
use crate::src::base::platform::platform;
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::memory::{
    make_unique_page_backend, make_unique_pre_finalizer_handler, make_unique_stack, make_unique_stats_collector,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::flat_hash_set::erase_if;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_statistics_collector::HeapStatisticsCollector;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::metric_recorder::MetricRecorder;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistrySubscription;
use crate::src::heap::cppgc_internal::process_heap_statistics::AllocationObserverImpl;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_internal::write_barrier::YoungGenerationEnabler;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetHeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne_2;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StickyBits {
    Disabled,
    Enabled,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListener {
    pub vptr: Ptr<rt::Table>,
}

impl MoveListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(MOVE_LISTENER_VTABLE)) } }

    /// This function may be called simultaneously on multiple threads.
    /// Implementations must not attempt to allocate or do any other actions
    /// which could trigger reentrant GC.
    #[inline(always)]
    pub unsafe fn on_move(&self, from: Ptr<u8>, to: Ptr<u8>, size_including_header: usize) {
        ((*self.p().cast::<Ptr<MoveListenerVtable>>()).on_move)(
            self.p().raw(),
            from.raw(),
            to.raw(),
            size_including_header,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerVtable {
    pub on_move: unsafe fn(*mut MoveListener, *mut u8, *mut u8, usize),
}

pub static MOVE_LISTENER_VTABLE: rt::Const<(rt::VTable<MoveListenerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveListenerVtable { on_move: |p0, p1, p2, p3| rt::pure_virtual() },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSampler {
    pub base: AllocationSampler,
    pub heap: Ptr<HeapBase>,
    pub sampler: Ptr<AllocationSampler>,
}

rt::derives!(CheckedAllocationSampler, base: AllocationSampler);

impl CheckedAllocationSampler {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationSampler::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<HeapBase>, sampler: Ptr<AllocationSampler>) -> Self {
        let mut this = Self { base: AllocationSampler::new(), heap, sampler };
        this.vptr = Ptr::new(rt::table!(CHECKED_ALLOCATION_SAMPLER_VTABLE));
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSamplerVtable {
    pub destroy: unsafe fn(*mut CheckedAllocationSampler),
    pub delete: unsafe fn(*mut CheckedAllocationSampler),
    pub get_sample_interval: unsafe fn(*const CheckedAllocationSampler) -> usize,
    pub on_allocated: unsafe fn(*mut CheckedAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe fn(*mut CheckedAllocationSampler, *mut rt::c_void),
    pub on_move: unsafe fn(*mut CheckedAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static CHECKED_ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<CheckedAllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckedAllocationSamplerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_sample_interval: |p0| unsafe { (*p0).get_sample_interval() },
            on_allocated: |p0, p1, p2| unsafe { (*p0).on_allocated(Ptr::new(p1), p2) },
            on_freed: |p0, p1| unsafe { (*p0).on_freed(Ptr::new(p1)) },
            on_move: |p0, p1, p2, p3| unsafe { (*p0).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
        },
    },));

/// Base class for heap implementations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBase {
    pub base_move_listener: MoveListener,
    pub base_heap_handle: HeapHandle,
    /// This field should be first so that it is initialized first at heap creation
    /// and is available upon initialization of other fields.
    pub heap_thread_id: i32,
    pub raw_heap: RawHeap,
    pub platform: shared_ptr<Platform>,
    pub oom_handler: unique_ptr<FatalOutOfMemoryHandler, default_delete<FatalOutOfMemoryHandler>>,
    pub page_backend: unique_ptr<PageBackend, default_delete<PageBackend>>,
    /// HeapRegistry requires access to page_backend.
    pub heap_registry_subscription: HeapRegistrySubscription,
    pub stats_collector: unique_ptr<StatsCollector, default_delete<StatsCollector>>,
    pub stack: unique_ptr<Stack, default_delete<Stack>>,
    pub prefinalizer_handler: unique_ptr<PreFinalizerHandler, default_delete<PreFinalizerHandler>>,
    pub marker: unique_ptr<MarkerBase, default_delete<MarkerBase>>,
    pub allocation_sampler: OptionalCheckedAllocationSampler,
    pub compactor: Compactor,
    pub object_allocator: ObjectAllocator,
    pub sweeper: Sweeper,
    pub strong_persistent_region: PersistentRegion,
    pub weak_persistent_region: PersistentRegion,
    pub strong_cross_thread_persistent_region: CrossThreadPersistentRegion,
    pub weak_cross_thread_persistent_region: CrossThreadPersistentRegion,
    pub allocation_observer_for_process_heap_statistics: AllocationObserverImpl,
    pub remembered_set: OldToNewRememberedSet,
    pub no_gc_scope: usize,
    pub disallow_gc_scope: usize,
    pub stack_support: StackSupport,
    pub stack_state_of_prev_gc: EmbedderStackState,
    pub stack_start_marker: optional_3<StackStartMarker>,
    pub in_atomic_pause: bool,
    pub marking_support: HeapMarkingType,
    pub sweeping_support: HeapSweepingType,
    pub name_for_unnamed_object: HeapObjectNameForUnnamedObject,
    pub move_listeners: vector<Ptr<MoveListener>, allocator<Ptr<MoveListener>>>,
    pub sampled_objects: FlatHashSetHeapObjectHeader,
}

rt::derives!(HeapBase, base_move_listener: MoveListener);

impl HeapBase {
    #[inline]
    pub unsafe fn from_mut(heap_handle: Ptr<HeapHandle>) -> Ptr<Self> {
        heap_handle.cast::<u8>().sub(offset_of!(Self, base_heap_handle)).cast()
    }

    #[inline]
    pub unsafe fn from(heap_handle: Ptr<HeapHandle>) -> Ptr<Self> {
        heap_handle.cast::<u8>().sub(offset_of!(Self, base_heap_handle)).cast()
    }

    #[inline]
    pub unsafe fn raw_heap_mut(&self) -> Ptr<RawHeap> { self.raw_heap.p() }

    #[inline]
    pub unsafe fn raw_heap(&self) -> Ptr<RawHeap> { self.raw_heap.p() }

    #[inline]
    pub unsafe fn platform(&self) -> Ptr<Platform> { self.platform.get() }

    #[inline]
    pub unsafe fn oom_handler(&self) -> Ptr<FatalOutOfMemoryHandler> { self.oom_handler.get() }

    #[inline]
    pub unsafe fn page_backend_mut(&self) -> Ptr<PageBackend> { self.page_backend.get() }

    #[inline]
    pub unsafe fn page_backend(&self) -> Ptr<PageBackend> { self.page_backend.get() }

    #[inline]
    pub unsafe fn stats_collector(&self) -> Ptr<StatsCollector> { self.stats_collector.get() }

    #[inline]
    pub unsafe fn prefinalizer_handler(&self) -> Ptr<PreFinalizerHandler> { self.prefinalizer_handler.get() }

    #[inline]
    pub unsafe fn marker(&self) -> Ptr<MarkerBase> { self.marker.get() }

    #[inline]
    pub unsafe fn get_marker_ref_for_testing(&self) -> Ptr<unique_ptr<MarkerBase, default_delete<MarkerBase>>> {
        self.marker.p()
    }

    #[inline]
    pub unsafe fn compactor(&self) -> Ptr<Compactor> { self.compactor.p() }

    #[inline]
    pub unsafe fn object_allocator(&self) -> Ptr<ObjectAllocator> { self.object_allocator.p() }

    #[inline]
    pub unsafe fn add_sampled_object(&self, header: Ptr<HeapObjectHeader>) {
        self.sampled_objects.insert_heap_object_header(header);
    }

    #[inline]
    pub unsafe fn sweeper_mut(&self) -> Ptr<Sweeper> { self.sweeper.p() }

    #[inline]
    pub unsafe fn sweeper(&self) -> Ptr<Sweeper> { self.sweeper.p() }

    #[inline]
    pub unsafe fn get_strong_persistent_region(&self) -> Ptr<PersistentRegion> { self.strong_persistent_region.p() }

    #[inline]
    pub unsafe fn get_weak_persistent_region(&self) -> Ptr<PersistentRegion> { self.weak_persistent_region.p() }

    #[inline]
    pub unsafe fn get_strong_cross_thread_persistent_region(&self) -> Ptr<CrossThreadPersistentRegion> {
        self.strong_cross_thread_persistent_region.p()
    }

    #[inline]
    pub unsafe fn get_weak_cross_thread_persistent_region(&self) -> Ptr<CrossThreadPersistentRegion> {
        self.weak_cross_thread_persistent_region.p()
    }

    #[inline]
    pub unsafe fn remembered_set(&self) -> Ptr<OldToNewRememberedSet> { self.remembered_set.p() }

    #[inline(always)]
    pub unsafe fn dyn_stack(&self) -> Ptr<Stack> {
        Ptr::new(((*self.p().cast::<Ptr<HeapBaseVtable>>()).stack)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn stack(&self) -> Ptr<Stack> { self.stack.get() }

    /// These virtual methods are also present in class GarbageCollector.
    #[inline(always)]
    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {
        ((*self.p().cast::<Ptr<HeapBaseVtable>>()).set_override_stack_state)(self.p().raw(), state as i32)
    }

    #[inline(always)]
    pub unsafe fn clear_overridden_stack_state(&self) {
        ((*self.p().cast::<Ptr<HeapBaseVtable>>()).clear_overridden_stack_state)(self.p().raw())
    }

    #[inline]
    pub unsafe fn in_atomic_pause(&self) -> bool { self.in_atomic_pause }

    #[inline]
    pub unsafe fn stack_state_of_prev_gc(&self) -> EmbedderStackState { self.stack_state_of_prev_gc }

    #[inline]
    pub unsafe fn set_stack_state_of_prev_gc(&self, stack_state: EmbedderStackState) {
        self.m().stack_state_of_prev_gc = stack_state;
    }

    #[inline]
    pub unsafe fn set_in_atomic_pause_for_testing(&self, value: bool) { self.m().in_atomic_pause = value; }

    #[inline(always)]
    pub unsafe fn start_incremental_garbage_collection_for_testing(&self) {
        ((*self.p().cast::<Ptr<HeapBaseVtable>>()).start_incremental_garbage_collection_for_testing)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn finalize_incremental_garbage_collection_for_testing(&self, p1: EmbedderStackState) {
        ((*self.p().cast::<Ptr<HeapBaseVtable>>()).finalize_incremental_garbage_collection_for_testing)(
            self.p().raw(),
            p1 as i32,
        )
    }

    #[inline]
    pub unsafe fn set_metric_recorder(
        &self,
        mut histogram_recorder: unique_ptr<MetricRecorder, default_delete<MetricRecorder>>,
    ) {
        let _histogram_recorder = rt::guard(histogram_recorder.p());
        self.stats_collector.set_metric_recorder(unique_ptr::new_move(histogram_recorder.p()));
    }

    #[inline(always)]
    pub unsafe fn dyn_current_thread_is_heap_thread(&self) -> bool {
        ((*self.p().cast::<Ptr<HeapBaseVtable>>()).current_thread_is_heap_thread)(self.p().raw())
    }

    #[inline]
    pub unsafe fn marking_support(&self) -> HeapMarkingType { self.marking_support }

    #[inline]
    pub unsafe fn sweeping_support(&self) -> HeapSweepingType { self.sweeping_support }

    #[inline]
    pub unsafe fn incremental_marking_supported(&self) -> bool {
        !matches!(self.marking_support, HeapMarkingType::Atomic)
    }

    #[inline]
    pub unsafe fn generational_gc_supported(&self) -> bool {
        let supported = self.base_heap_handle.is_young_generation_enabled();
        rt::dcheck!(!supported || YoungGenerationEnabler::is_enabled());
        supported
    }

    #[inline]
    pub unsafe fn sticky_bits(&self) -> StickyBits {
        if self.generational_gc_supported() { StickyBits::Enabled } else { StickyBits::Disabled }
    }

    /// Returns whether objects should derive their name from C++ class names. Also
    /// requires build-time support through `CPPGC_SUPPORTS_OBJECT_NAMES`.
    #[inline]
    pub unsafe fn name_of_unnamed_object(&self) -> HeapObjectNameForUnnamedObject { self.name_for_unnamed_object }

    #[inline]
    pub unsafe fn set_name_of_unnamed_object(&self, value: HeapObjectNameForUnnamedObject) {
        self.m().name_for_unnamed_object = value;
    }

    /// Callback support so that other components can listen to when objects are
    /// moved.
    #[inline]
    pub unsafe fn has_move_listeners(&self) -> bool { !self.move_listeners.empty() }

    #[inline]
    pub unsafe fn set_incremental_marking_in_progress(&self, value: bool) {
        self.m().base_heap_handle.is_incremental_marking_in_progress = value;
    }

    #[inline]
    pub unsafe fn enter_no_gc_scope(&self) { self.m().no_gc_scope = self.no_gc_scope.wrapping_add(1); }

    #[inline]
    pub unsafe fn leave_no_gc_scope(&self) {
        rt::dcheck!(self.no_gc_scope > 0);
        self.m().no_gc_scope = self.no_gc_scope.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn enter_disallow_gc_scope(&self) {
        self.m().disallow_gc_scope = self.disallow_gc_scope.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn leave_disallow_gc_scope(&self) {
        rt::dcheck!(self.disallow_gc_scope > 0);
        self.m().disallow_gc_scope = self.disallow_gc_scope.wrapping_sub(1);
    }

    /// Used by the incremental scheduler to finalize a GC if supported.
    #[inline(always)]
    pub unsafe fn finalize_incremental_garbage_collection_if_needed(&self, p1: EmbedderStackState) {
        ((*self.p().cast::<Ptr<HeapBaseVtable>>()).finalize_incremental_garbage_collection_if_needed)(
            self.p().raw(),
            p1 as i32,
        )
    }

    #[inline]
    pub unsafe fn in_no_gc_scope(&self) -> bool { self.no_gc_scope > 0 }

    #[inline]
    pub unsafe fn is_marking(&self) -> bool { !self.marker.get().is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBaseVtable {
    pub on_move: unsafe fn(*mut HeapBase, *mut u8, *mut u8, usize),
    pub destroy: unsafe fn(*mut HeapBase),
    pub delete: unsafe fn(*mut HeapBase),
    pub stack: unsafe fn(*mut HeapBase) -> *mut Stack,
    pub set_override_stack_state: unsafe fn(*mut HeapBase, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut HeapBase),
    pub is_gc_forbidden: unsafe fn(*const HeapBase) -> bool,
    pub start_incremental_garbage_collection_for_testing: unsafe fn(*mut HeapBase),
    pub finalize_incremental_garbage_collection_for_testing: unsafe fn(*mut HeapBase, i32),
    pub current_thread_is_heap_thread: unsafe fn(*const HeapBase) -> bool,
    pub finalize_incremental_garbage_collection_if_needed: unsafe fn(*mut HeapBase, i32),
    pub is_gc_allowed: unsafe fn(*const HeapBase) -> bool,
}

pub static HEAP_BASE_VTABLE: rt::Const<(rt::VTable<HeapBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapBaseVtable {
        on_move: |p0, p1, p2, p3| unsafe { (*p0).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        stack: |p0| unsafe {
            let p_ = (*p0).stack();
            p_.raw()
        },
        set_override_stack_state: |p0, p1| rt::pure_virtual(),
        clear_overridden_stack_state: |p0| rt::pure_virtual(),
        is_gc_forbidden: |p0| unsafe { (*p0).is_gc_forbidden() },
        start_incremental_garbage_collection_for_testing: |p0| rt::pure_virtual(),
        finalize_incremental_garbage_collection_for_testing: |p0, p1| rt::pure_virtual(),
        current_thread_is_heap_thread: |p0| unsafe { (*p0).current_thread_is_heap_thread() },
        finalize_incremental_garbage_collection_if_needed: |p0, p1| rt::pure_virtual(),
        is_gc_allowed: |p0| unsafe { (*p0).is_gc_allowed() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassNameAsHeapObjectNameScope {
    pub heap: Ptr<HeapBase>,
    pub saved_heap_object_name_value: HeapObjectNameForUnnamedObject,
}

impl rt::Destroy for ClassNameAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassNameAsHeapObjectNameScope) { ClassNameAsHeapObjectNameScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeCounter {
    pub accumulated_size: usize,
}

impl ObjectSizeCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { accumulated_size: 0 } }

    #[inline]
    pub unsafe fn get_size(&self, heap: Ptr<RawHeap>) -> usize {
        self.traverse_raw_heap(heap);
        self.accumulated_size
    }

    #[inline]
    pub unsafe fn object_size(header: Ptr<HeapObjectHeader>) -> usize {
        let t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
        t.construct(header);
        t.size()
    }

    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        let v = Self::object_size(header);
        self.m().accumulated_size = self.accumulated_size.wrapping_add(v);
        true
    }
}

rt::derives!(ObjectSizeCounter as HeapVisitor<ObjectSizeCounter>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgeTableResetter {
    pub age_table: Ptr<AgeTable>,
}

impl AgeTableResetter {
    #[inline]
    pub unsafe fn new() -> Self { Self { age_table: CagedHeapLocalData::get().age_table.p() } }

    #[inline]
    pub unsafe fn run(&self, raw_heap: Ptr<RawHeap>) { self.traverse(raw_heap); }

    #[inline]
    pub unsafe fn visit_page(&self, page: Ptr<BasePage>) -> bool {
        if !page.contains_young_objects() {
            return true;
        }
        // Mark the entire page as old in the age-table.
        // TODO(chromium:1029379): Consider decommitting pages once in a while.
        self.age_table.set_age_for_range(
            CagedHeap::offset_from_address(page.payload_start_mut().cast()),
            CagedHeap::offset_from_address(page.payload_end_mut().cast()),
            AgeTableAge::Old,
            AdjacentCardsPolicy::Ignore,
        );
        // Promote page.
        page.set_as_containing_young_objects(false);
        true
    }

    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool { self.visit_page(page.cast()) }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool { self.visit_page(page.cast()) }
}

rt::derives!(AgeTableResetter as HeapVisitor<AgeTableResetter>);

#[cfg(not(feature = "libv8.so"))]
impl CheckedAllocationSampler {
    pub unsafe fn get_sample_interval(&self) -> usize {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        self.sampler.dyn_get_sample_interval()
    }

    pub unsafe fn on_allocated(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        self.sampler.on_allocated(address, size)
    }

    pub unsafe fn on_freed(&self, address: Ptr<rt::c_void>) {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        self.sampler.on_freed(address);
    }

    pub unsafe fn on_move(&self, from: Ptr<rt::c_void>, to: Ptr<rt::c_void>, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        self.sampler.on_move(from, to, size)
    }
}

impl HeapBase {
    pub unsafe fn construct(
        &self,
        mut platform: shared_ptr<Platform>,
        custom_spaces: Ptr<VectorCustomSpaceBase>,
        stack_support: StackSupport,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
        garbage_collector: Ptr<GarbageCollector>,
        stack_start_marker: optional_3<StackStartMarker>,
        allocation_sampler: Ptr<AllocationSampler>,
    ) {
        let _platform = rt::guard(platform.p());
        self.m().base_heap_handle = HeapHandle::new();
        *self.p().cast::<MoveListener>().m() = MoveListener::new();
        self.m().vptr = Ptr::new(rt::table!(HEAP_BASE_VTABLE));
        self.m().heap_thread_id = OS::get_current_thread_id();
        self.raw_heap.construct(self.p(), custom_spaces);
        self.m().platform = shared_ptr::new_move(platform.p());
        self.m().oom_handler = make_unique::<
            _,
            unique_ptr<FatalOutOfMemoryHandler, default_delete<FatalOutOfMemoryHandler>>,
        >(FatalOutOfMemoryHandler::with_heap(self.p()));
        self.m().page_backend = Self::initialize_page_backend(self.page_allocator());
        self.heap_registry_subscription.construct(self.p());
        self.m().stats_collector = make_unique_stats_collector(self.platform.get());
        self.m().stack = make_unique_stack();
        self.m().prefinalizer_handler = make_unique_pre_finalizer_handler(self.p());
        self.m().marker = unique_ptr::<MarkerBase, default_delete<MarkerBase>>::new();
        self.m().allocation_sampler = if !allocation_sampler.is_null() {
            OptionalCheckedAllocationSampler::with_in_place_t(IN_PLACE, self.p(), allocation_sampler)
        } else {
            OptionalCheckedAllocationSampler::from_nullopt_t(NULLOPT)
        };
        self.compactor.construct(self.raw_heap.p());
        self.object_allocator.construct(
            self.raw_heap.p(),
            self.page_backend.deref(),
            self.stats_collector.deref(),
            self.prefinalizer_handler.deref(),
            self.oom_handler.deref(),
            garbage_collector,
            (if self.allocation_sampler.to_bool() {
                self.allocation_sampler.value_mut()
            } else {
                Ptr::<CheckedAllocationSampler>::null()
            })
            .cast(),
        );
        self.sweeper.construct(self.p());
        self.strong_persistent_region.construct(self.p(), self.oom_handler.deref());
        self.weak_persistent_region.construct(self.p(), self.oom_handler.deref());
        self.strong_cross_thread_persistent_region.construct(self.oom_handler.deref());
        self.weak_cross_thread_persistent_region.construct(self.oom_handler.deref());
        self.m().allocation_observer_for_process_heap_statistics = AllocationObserverImpl::new();
        self.remembered_set.construct(self.p());
        self.m().no_gc_scope = 0;
        self.m().disallow_gc_scope = 0;
        self.m().stack_support = stack_support;
        self.m().stack_state_of_prev_gc = EmbedderStackState::NoHeapPointers;
        self.m().stack_start_marker = stack_start_marker;
        self.m().in_atomic_pause = false;
        self.m().marking_support = marking_support;
        self.m().sweeping_support = sweeping_support;
        self.m().name_for_unnamed_object = HeapObjectNameForUnnamedObject::UseHiddenName;
        self.m().move_listeners = vector::<Ptr<MoveListener>, allocator<Ptr<MoveListener>>>::new();
        self.m().sampled_objects = FlatHashSetHeapObjectHeader::new();
        self.stats_collector.register_observer(self.allocation_observer_for_process_heap_statistics.p().cast());
        let check_for_tls = self.should_check_for_tls_on_stack();
        if stack_start_marker.to_bool() {
            self.stack.set_stack_start(stack_start_marker.arrow_mut().stack_start(), check_for_tls);
        } else {
            self.stack.set_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), check_for_tls);
        }
        if self.allocation_sampler.to_bool() {
            self.register_move_listener(self.p().cast());
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(HEAP_BASE_VTABLE));
        if self.allocation_sampler.to_bool() {
            self.unregister_move_listener(self.p().cast());
            let begin = self.sampled_objects.begin_mut::<Ptr<HeapObjectHeader>>();
            let end = self.sampled_objects.end_mut::<Ptr<HeapObjectHeader>>();
            while ne_2(begin.p(), end.p()) {
                let header = *begin.deref::<Ptr<HeapObjectHeader>>();
                self.allocation_sampler.arrow_mut_2().on_freed(header.object_start().cast());
                begin.inc();
            }
        }
        self.sampled_objects.destroy();
        self.move_listeners.destroy();
        self.remembered_set.destroy();
        self.weak_cross_thread_persistent_region.destroy();
        self.strong_cross_thread_persistent_region.destroy();
        self.weak_persistent_region.destroy();
        self.strong_persistent_region.destroy();
        self.sweeper.destroy();
        self.compactor.destroy();
        self.allocation_sampler.destroy();
        self.marker.destroy::<(), (), (), ()>();
        self.prefinalizer_handler.destroy::<(), (), (), ()>();
        self.stack.destroy::<(), (), (), ()>();
        self.stats_collector.destroy::<(), (), (), ()>();
        self.heap_registry_subscription.destroy();
        self.page_backend.destroy::<(), (), (), ()>();
        self.oom_handler.destroy_2();
        self.platform.destroy();
        self.raw_heap.destroy();
    }

    pub unsafe fn remove_sampled_object(&self, header: Ptr<HeapObjectHeader>) {
        if self.allocation_sampler.to_bool()
            && self
                .sampled_objects
                .erase::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, HashEqHash<Ptr<HeapObjectHeader>>>(header.p())
                != 0
        {
            self.allocation_sampler.arrow_mut_2().on_freed(header.object_start().cast());
        }
    }

    pub unsafe fn filter_sampled_objects(&self) {
        if self.allocation_sampler.to_bool() {
            erase_if(self.sampled_objects.p(), FilterSampledObjectsClosure { this_: self.p() });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterSampledObjectsClosure {
    pub this_: Ptr<HeapBase>,
}

impl FilterSampledObjectsClosure {
    #[inline]
    pub unsafe fn call(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if !header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            self.this_.allocation_sampler.arrow_mut_2().on_freed(header.object_start().cast());
            return true;
        }
        false
    }
}

impl HeapBase {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn page_allocator(&self) -> Ptr<PageAllocator> { self.platform.get_page_allocator() }

    pub unsafe fn object_payload_size(&self) -> usize {
        Ptr::to(&mut ObjectSizeCounter::new()).get_size(self.raw_heap())
    }

    pub unsafe fn initialize_page_backend(
        allocator: Ptr<PageAllocator>,
    ) -> unique_ptr<PageBackend, default_delete<PageBackend>> {
        let caged_heap = CagedHeap::instance();
        make_unique_page_backend(caged_heap.page_allocator().cast(), caged_heap.page_allocator().cast())
    }

    /// Returns amount of bytes allocated while executing prefinalizers.
    pub unsafe fn execute_pre_finalizers(&self) -> usize {
        // Pre finalizers are forbidden from allocating objects.
        rt::object!(no_gc_scope = DisallowGarbageCollectionScope::construct(self.base_heap_handle.p()));
        self.prefinalizer_handler.invoke_pre_finalizers();
        self.prefinalizer_handler.extract_bytes_allocated_in_prefinalizers()
    }

    pub unsafe fn enable_generational_gc(&self) {
        rt::dcheck!(self.in_atomic_pause());
        if self.base_heap_handle.is_young_generation_enabled {
            return;
        }
        // Commit storage for the age table.
        CagedHeap::commit_age_table(self.page_allocator());
        // Notify the global flag that the write barrier must always be enabled.
        YoungGenerationEnabler::enable();
        // Enable young generation for the current heap.
        self.m().base_heap_handle.is_young_generation_enabled = true;
        // Assume everything that has so far been allocated is young.
        self.object_allocator.mark_all_pages_as_young();
    }

    pub unsafe fn reset_remembered_set(&self) {
        rt::dcheck!(self.in_atomic_pause());
        // DCHECK(AllLABsAreEmpty(raw_heap()).value());
        if !self.generational_gc_supported() {
            rt::dcheck!(self.remembered_set.is_empty());
            return;
        }
        let age_table_resetter = AgeTableResetter::new();
        age_table_resetter.run(self.raw_heap_mut());
        self.remembered_set.reset();
    }

    /// Termination drops all roots (clears them out) and runs garbage collections
    /// in a bounded fixed point loop  until no new objects are created in
    /// destructors. Exceeding the loop bound results in a crash.
    pub unsafe fn terminate(&self) {
        check!(!self.is_marking(), c"!IsMarking()");
        check!(!self.is_gc_forbidden(), c"!IsGCForbidden()");
        // Cannot use is_gc_allowed() as `terminate()` will be invoked after detaching
        // which implies GC is prohibited at this point.
        check!(!self.sweeper_mut().is_sweeping_on_mutator_thread(), c"!sweeper().IsSweepingOnMutatorThread()");
        self.sweeper_mut().finish_if_running();
        if self.generational_gc_supported() {
            rt::dcheck!(self.base_heap_handle.is_young_generation_enabled());
            self.m().base_heap_handle.is_young_generation_enabled = false;
            YoungGenerationEnabler::disable();
        }
        let max_termination_gcs: usize = 20;
        let mut gc_count: usize = 0;
        let mut more_termination_gcs_needed = false;
        loop {
            // Clear root sets.
            self.strong_persistent_region.clear_all_used_nodes();
            self.weak_persistent_region.clear_all_used_nodes();
            {
                rt::object!(guard = PersistentRegionLock::construct());
                self.strong_cross_thread_persistent_region.clear_all_used_nodes();
                self.weak_cross_thread_persistent_region.clear_all_used_nodes();
            }
            if self.generational_gc_supported() {
                // Unmark the heap so that the sweeper destructs all objects.
                // TODO(chromium:1029379): Merge two heap iterations (unmarking +
                // sweeping) into forced finalization.
                rt::local!(unmarker = SequentialUnmarker::construct(self.raw_heap_mut()));
            }
            self.m().in_atomic_pause = true;
            self.stats_collector().notify_marking_started(
                CollectionType::Major,
                HeapMarkingType::Atomic,
                IsForcedGC::Forced,
            );
            self.object_allocator().reset_linear_allocation_buffers();
            self.stats_collector().notify_marking_completed(0);
            self.execute_pre_finalizers();
            self.filter_sampled_objects();
            // TODO(chromium:1029379): Prefinalizers may black-allocate objects (under a
            // compile-time option). Run sweeping with forced finalization here.
            self.sweeper_mut().start(SweepingConfig {
                sweeping_type: HeapSweepingType::Atomic,
                compactable_space_handling: CompactableSpaceHandling::Sweep,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
            });
            self.m().in_atomic_pause = false;
            self.sweeper_mut().finish_if_running();
            more_termination_gcs_needed = self.strong_persistent_region.nodes_in_use() != 0
                || self.weak_persistent_region.nodes_in_use() != 0
                || {
                    rt::object!(guard = PersistentRegionLock::construct());
                    self.strong_cross_thread_persistent_region.nodes_in_use() != 0
                        || self.weak_cross_thread_persistent_region.nodes_in_use() != 0
                };
            gc_count = gc_count.wrapping_add(1);
            if !(more_termination_gcs_needed && gc_count < max_termination_gcs) {
                break;
            }
        }
        check_eq!(0, self.strong_persistent_region.nodes_in_use(), c"0u == strong_persistent_region_.NodesInUse()");
        check_eq!(0, self.weak_persistent_region.nodes_in_use(), c"0u == weak_persistent_region_.NodesInUse()");
        {
            rt::object!(guard = PersistentRegionLock::construct());
            check_eq!(
                0,
                self.strong_cross_thread_persistent_region.nodes_in_use(),
                c"0u == strong_cross_thread_persistent_region_.NodesInUse()"
            );
            check_eq!(
                0,
                self.weak_cross_thread_persistent_region.nodes_in_use(),
                c"0u == weak_cross_thread_persistent_region_.NodesInUse()"
            );
        }
        check_le!(gc_count, max_termination_gcs, c"gc_count <= kMaxTerminationGCs");
        self.object_allocator().reset_linear_allocation_buffers();
        self.m().disallow_gc_scope = self.disallow_gc_scope.wrapping_add(1);
    }

    pub unsafe fn collect_statistics(&self, ret: Ptr<HeapStatistics>, detail_level: DetailLevel) {
        if matches!(detail_level, DetailLevel::Brief) {
            let pooled_memory = self.page_backend.page_pool().pooled_memory();
            let committed_memory = self.stats_collector.allocated_memory_size().wrapping_add(pooled_memory);
            let resident_memory = self.stats_collector.resident_memory_size().wrapping_add(pooled_memory);
            *ret.m() = HeapStatistics {
                committed_size_bytes: committed_memory,
                resident_size_bytes: resident_memory,
                used_size_bytes: self.stats_collector.allocated_object_size(),
                pooled_memory_size_bytes: pooled_memory,
                detail_level: DetailLevel::Brief,
                space_stats: vector::new(),
                type_names: vector::new(),
            };
            return;
        }
        self.sweeper.finish_if_running();
        self.object_allocator.reset_linear_allocation_buffers();
        Ptr::to(&mut rt::scoped(HeapStatisticsCollector::new()).0).collect_detailed_statistics(ret, self.p());
    }

    /// MoveListener implementation:
    pub unsafe fn on_move(&self, from: Ptr<u8>, to: Ptr<u8>, size_including_header: usize) {
        // DCHECK(allocation_sampler);
        let header_from = from.cast::<HeapObjectHeader>();
        let it = self
            .sampled_objects
            .find_mut::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, HashEqHash<Ptr<HeapObjectHeader>>>(
                header_from.p(),
            );
        if ne_2(it.p(), Ptr::to(&mut self.sampled_objects.end_mut::<Ptr<HeapObjectHeader>>())) {
            self.sampled_objects.erase_raw_hash_set_iterator::<Ptr<HeapObjectHeader>>(it);
            let header_to = to.cast::<HeapObjectHeader>();
            if self.allocation_sampler.arrow_mut_2().on_move(
                header_from.object_start().cast(),
                header_to.object_start().cast(),
                size_including_header,
            ) {
                self.sampled_objects.insert_heap_object_header(header_to);
            }
        }
    }

    pub unsafe fn call_move_listeners(&self, from: Ptr<u8>, to: Ptr<u8>, size_including_header: usize) {
        for listener in rt::each(self.move_listeners.begin_mut().__i, self.move_listeners.end_mut().__i) {
            (*listener).on_move(from, to, size_including_header);
        }
    }

    pub unsafe fn register_move_listener(&self, listener: Ptr<MoveListener>) {
        // Registering the same listener multiple times would work, but probably
        // indicates a mistake in the component requesting the registration.
        // DCHECK_EQ(std::find(move_listeners.begin(), move_listeners.end(), listener), move_listeners.end());
        self.move_listeners.push_back_copy(listener);
    }

    pub unsafe fn unregister_move_listener(&self, listener: Ptr<MoveListener>) {
        let it = remove(self.move_listeners.begin_mut(), self.move_listeners.end_mut(), listener.p());
        self.move_listeners
            .erase_wrap_iter(__wrap_iter::from_ptr(it), __wrap_iter::from_ptr(self.move_listeners.end_mut()));
    }

    pub unsafe fn is_gc_forbidden(&self) -> bool { self.disallow_gc_scope > 0 }

    pub unsafe fn is_gc_allowed(&self) -> bool {
        // GC is prohibited in a GC forbidden scope, or when currently sweeping an
        // object.
        !self.sweeper().is_sweeping_on_mutator_thread() && !self.in_no_gc_scope()
    }

    pub unsafe fn current_thread_is_heap_thread(&self) -> bool { self.heap_thread_id == OS::get_current_thread_id() }

    pub unsafe fn stack_start_marker(&self) -> optional_3<StackStartMarker> { self.stack_start_marker }

    pub unsafe fn should_check_for_tls_on_stack(&self) -> bool {
        // TODO(540324230):
        // 1. Remove `!stack_start_marker_` once embedders migrate to
        //    StackStartScope.
        // 2. Remove this method entirely and always check for TLS, once Blink
        //    correctly sets the stack start for all non-main threads.
        if !self.stack_start_marker.to_bool() && !platform::Stack::has_custom_current_thread_stack_start() {
            return false;
        }
        true
    }
}

impl ClassNameAsHeapObjectNameScope {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().heap = heap;
        self.m().saved_heap_object_name_value = self.heap.name_of_unnamed_object();
        self.heap.set_name_of_unnamed_object(HeapObjectNameForUnnamedObject::UseClassNameIfSupported);
    }

    pub unsafe fn destroy(&self) { self.heap.set_name_of_unnamed_object(self.saved_heap_object_name_value); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/heap_base.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
