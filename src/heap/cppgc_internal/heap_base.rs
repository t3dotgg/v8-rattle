// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-base.cc, src/heap/cppgc-internal/heap-base.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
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
    CrossThreadPersistentRegion, PersistentRegion, PersistentRegionBase, PersistentRegionLock,
};
use crate::include::cppgc::platform::{AllocationSampler, AllocationSamplerVtable, Platform, PlatformVtable};
use crate::include::v8_platform::PageAllocator;
use crate::lib::algorithm::remove;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrFatalOutOfMemoryHandler, UniquePtrMarkerBase, UniquePtrMetricRecorder, UniquePtrPageBackend,
    UniquePtrPreFinalizerHandler, UniquePtrStack, UniquePtrStatsCollector, make_unique, make_unique_3, make_unique_4,
    make_unique_5, shared_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseCheckedAllocationSampler, optional, optional_2};
use crate::lib::utility::IN_PLACE;
use crate::lib::vector::{VectorCustomSpaceBase, VectorMoveListener, VectorSpaceStatistics, VectorStringAllocator};
use crate::src::base::logging::{check, check_le, cmp_eq_impl_usize, v8_fatal};
use crate::src::base::platform::platform;
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::memory::make_unique_page_backend;
use crate::src::copies::third_party::abseil_cpp::absl::container::flat_hash_set::erase_if;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::collection_barrier::Construct;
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
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::{NormalPageMemoryPool, PageBackend};
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistrySubscription;
use crate::src::heap::cppgc_internal::process_heap_statistics::AllocationObserverImpl;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollectorAllocationObserver};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_internal::write_barrier::YoungGenerationEnabler;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetHeapObjectHeader_2, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2, ne, raw_hash_set,
};
use rt::offset_of;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StickyBits {
    Disabled,
    Enabled,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListener {
    pub vptr: *const rt::Table,
}

impl MoveListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const MOVE_LISTENER_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveListenerVtable {
    pub on_move: unsafe fn(*mut MoveListener, *mut u8, *mut u8, usize),
}

pub static MOVE_LISTENER_VTABLE: rt::Const<(rt::VTable<MoveListenerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveListenerVtable { on_move: |p0, p1, p2, p3| rt::pure_virtual() },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckedAllocationSampler {
    pub base: AllocationSampler,
    pub heap: *mut HeapBase,
    pub sampler: *mut AllocationSampler,
}

impl CheckedAllocationSampler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationSampler::destroy(this as *mut AllocationSampler); }
}

impl Destroy<(), (), (), 0, 0, 0> for CheckedAllocationSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CheckedAllocationSampler::destroy(this) }
}

impl CheckedAllocationSampler {
    #[inline]
    pub unsafe fn new(heap: *mut HeapBase, sampler: *mut AllocationSampler) -> Self {
        let mut this = Self { base: AllocationSampler::new(), heap, sampler };
        this.base.vptr = &raw const CHECKED_ALLOCATION_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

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

pub static CHECKED_ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<CheckedAllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckedAllocationSamplerVtable {
            destroy: CheckedAllocationSampler::destroy,
            delete: |p0| unsafe {
                CheckedAllocationSampler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_sample_interval: CheckedAllocationSampler::get_sample_interval,
            on_allocated: CheckedAllocationSampler::on_allocated,
            on_freed: CheckedAllocationSampler::on_freed,
            on_move: CheckedAllocationSampler::on_move,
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
    pub oom_handler: UniquePtrFatalOutOfMemoryHandler,
    pub page_backend: UniquePtrPageBackend,
    /// HeapRegistry requires access to page_backend.
    pub heap_registry_subscription: HeapRegistrySubscription,
    pub stats_collector: UniquePtrStatsCollector,
    pub stack: UniquePtrStack,
    pub prefinalizer_handler: UniquePtrPreFinalizerHandler,
    pub marker: UniquePtrMarkerBase,
    pub allocation_sampler: optional_2<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>,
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
    pub stack_start_marker: optional<StackStartMarker>,
    pub in_atomic_pause: bool,
    pub marking_support: HeapMarkingType,
    pub sweeping_support: HeapSweepingType,
    pub name_for_unnamed_object: HeapObjectNameForUnnamedObject,
    pub move_listeners: VectorMoveListener,
    pub sampled_objects: FlatHashSetHeapObjectHeader_2,
}

impl HeapBase {
    #[inline]
    pub unsafe fn from(heap_handle: *mut HeapHandle) -> *mut Self {
        (heap_handle as *mut u8).sub(offset_of!(Self, base_heap_handle)) as *mut Self
    }

    #[inline]
    pub unsafe fn from_heap_handle(heap_handle: *const HeapHandle) -> *const Self {
        (heap_handle as *const u8).sub(offset_of!(Self, base_heap_handle)) as *const Self
    }

    #[inline]
    pub unsafe fn raw_heap(this: *mut Self) -> *mut RawHeap { &raw mut (*this).raw_heap }

    #[inline]
    pub unsafe fn raw_heap_const(this: *const Self) -> *const RawHeap { &raw const (*this).raw_heap }

    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut Platform { (*this).platform.get() }

    #[inline]
    pub unsafe fn oom_handler(this: *mut Self) -> *mut FatalOutOfMemoryHandler { (*this).oom_handler.get() }

    #[inline]
    pub unsafe fn page_backend(this: *mut Self) -> *mut PageBackend { (*this).page_backend.get() }

    #[inline]
    pub unsafe fn page_backend_const(this: *const Self) -> *const PageBackend { (*this).page_backend.get() }

    #[inline]
    pub unsafe fn stats_collector(this: *mut Self) -> *mut StatsCollector { (*this).stats_collector.get() }

    #[inline]
    pub unsafe fn prefinalizer_handler(this: *mut Self) -> *mut PreFinalizerHandler {
        (*this).prefinalizer_handler.get()
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut MarkerBase { (*this).marker.get() }

    #[inline]
    pub unsafe fn get_marker_ref_for_testing(this: *mut Self) -> *mut UniquePtrMarkerBase { &raw mut (*this).marker }

    #[inline]
    pub unsafe fn compactor(this: *mut Self) -> *mut Compactor { &raw mut (*this).compactor }

    #[inline]
    pub unsafe fn object_allocator(this: *mut Self) -> *mut ObjectAllocator { &raw mut (*this).object_allocator }

    #[inline]
    pub unsafe fn add_sampled_object(this: *mut Self, header: *mut HeapObjectHeader) {
        raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::insert_2(
            &raw mut (*this).sampled_objects.base,
            header,
        );
    }

    #[inline]
    pub unsafe fn sweeper(this: *mut Self) -> *mut Sweeper { &raw mut (*this).sweeper }

    #[inline]
    pub unsafe fn sweeper_const(this: *const Self) -> *const Sweeper { &raw const (*this).sweeper }

    #[inline]
    pub unsafe fn get_strong_persistent_region(this: *mut Self) -> *mut PersistentRegion {
        &raw mut (*this).strong_persistent_region
    }

    #[inline]
    pub unsafe fn get_weak_persistent_region(this: *mut Self) -> *mut PersistentRegion {
        &raw mut (*this).weak_persistent_region
    }

    #[inline]
    pub unsafe fn get_strong_cross_thread_persistent_region(this: *mut Self) -> *mut CrossThreadPersistentRegion {
        &raw mut (*this).strong_cross_thread_persistent_region
    }

    #[inline]
    pub unsafe fn get_weak_cross_thread_persistent_region(this: *mut Self) -> *mut CrossThreadPersistentRegion {
        &raw mut (*this).weak_cross_thread_persistent_region
    }

    #[inline]
    pub unsafe fn remembered_set(this: *mut Self) -> *mut OldToNewRememberedSet { &raw mut (*this).remembered_set }

    #[inline]
    pub unsafe fn stack(this: *mut Self) -> *mut Stack { (*this).stack.get() }

    #[inline]
    pub unsafe fn in_atomic_pause(this: *const Self) -> bool { (*this).in_atomic_pause }

    #[inline]
    pub unsafe fn stack_state_of_prev_gc(this: *const Self) -> EmbedderStackState { (*this).stack_state_of_prev_gc }

    #[inline]
    pub unsafe fn set_stack_state_of_prev_gc(this: *mut Self, stack_state: EmbedderStackState) {
        (*this).stack_state_of_prev_gc = stack_state;
    }

    #[inline]
    pub unsafe fn set_in_atomic_pause_for_testing(this: *mut Self, value: bool) { (*this).in_atomic_pause = value; }

    #[inline]
    pub unsafe fn set_metric_recorder(this: *mut Self, mut histogram_recorder: UniquePtrMetricRecorder) {
        let _histogram_recorder = rt::guard(&raw mut histogram_recorder);
        StatsCollector::set_metric_recorder(
            (*this).stats_collector.arrow(),
            UniquePtrMetricRecorder::new_move(&raw mut histogram_recorder),
        );
    }

    #[inline]
    pub unsafe fn marking_support(this: *const Self) -> HeapMarkingType { (*this).marking_support }

    #[inline]
    pub unsafe fn sweeping_support(this: *const Self) -> HeapSweepingType { (*this).sweeping_support }

    #[inline]
    pub unsafe fn incremental_marking_supported(this: *const Self) -> bool {
        !matches!((*this).marking_support, HeapMarkingType::Atomic)
    }

    #[inline]
    pub unsafe fn generational_gc_supported(this: *const Self) -> bool {
        let supported = HeapHandle::is_young_generation_enabled(&raw const (*this).base_heap_handle);
        supported
    }

    #[inline]
    pub unsafe fn sticky_bits(this: *const Self) -> StickyBits {
        if Self::generational_gc_supported(this) { StickyBits::Enabled } else { StickyBits::Disabled }
    }

    /// Returns whether objects should derive their name from C++ class names. Also
    /// requires build-time support through `CPPGC_SUPPORTS_OBJECT_NAMES`.
    #[inline]
    pub unsafe fn name_of_unnamed_object(this: *const Self) -> HeapObjectNameForUnnamedObject {
        (*this).name_for_unnamed_object
    }

    #[inline]
    pub unsafe fn set_name_of_unnamed_object(this: *mut Self, value: HeapObjectNameForUnnamedObject) {
        (*this).name_for_unnamed_object = value;
    }

    /// Callback support so that other components can listen to when objects are
    /// moved.
    #[inline]
    pub unsafe fn has_move_listeners(this: *const Self) -> bool {
        !VectorMoveListener::empty(&raw const (*this).move_listeners)
    }

    #[inline]
    pub unsafe fn set_incremental_marking_in_progress(this: *mut Self, value: bool) {
        (*this).base_heap_handle.is_incremental_marking_in_progress = value;
    }

    #[inline]
    pub unsafe fn enter_no_gc_scope(this: *mut Self) { (*this).no_gc_scope = (*this).no_gc_scope.wrapping_add(1); }

    #[inline]
    pub unsafe fn leave_no_gc_scope(this: *mut Self) { (*this).no_gc_scope = (*this).no_gc_scope.wrapping_sub(1); }

    #[inline]
    pub unsafe fn enter_disallow_gc_scope(this: *mut Self) {
        (*this).disallow_gc_scope = (*this).disallow_gc_scope.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn leave_disallow_gc_scope(this: *mut Self) {
        (*this).disallow_gc_scope = (*this).disallow_gc_scope.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn in_no_gc_scope(this: *const Self) -> bool { (*this).no_gc_scope > 0 }

    #[inline]
    pub unsafe fn is_marking(this: *const Self) -> bool { !(*this).marker.get().is_null() }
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
    type_info: std::ptr::null(),
    slots: HeapBaseVtable {
        on_move: HeapBase::on_move,
        destroy: HeapBase::destroy,
        delete: |p0| unsafe {
            HeapBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        stack: HeapBase::stack,
        set_override_stack_state: |p0, p1| rt::pure_virtual(),
        clear_overridden_stack_state: |p0| rt::pure_virtual(),
        is_gc_forbidden: HeapBase::is_gc_forbidden,
        start_incremental_garbage_collection_for_testing: |p0| rt::pure_virtual(),
        finalize_incremental_garbage_collection_for_testing: |p0, p1| rt::pure_virtual(),
        current_thread_is_heap_thread: HeapBase::current_thread_is_heap_thread,
        finalize_incremental_garbage_collection_if_needed: |p0, p1| rt::pure_virtual(),
        is_gc_allowed: HeapBase::is_gc_allowed,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassNameAsHeapObjectNameScope {
    pub heap: *mut HeapBase,
    pub saved_heap_object_name_value: HeapObjectNameForUnnamedObject,
}

impl rt::Destroy for ClassNameAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassNameAsHeapObjectNameScope) { ClassNameAsHeapObjectNameScope::destroy(this) }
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
    pub unsafe fn get_size(this: *mut Self, heap: *mut RawHeap) -> usize {
        HeapVisitor::<Self>::traverse(this as *mut HeapVisitor<Self>, heap);
        (*this).accumulated_size
    }

    #[inline]
    pub unsafe fn object_size(header: *const HeapObjectHeader) -> usize {
        let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
        ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut t, header);
        ObjectView::<{ AccessMode::NonAtomic as u8 }>::size(&raw mut t)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        let v = Self::object_size(header);
        (*this).accumulated_size = (*this).accumulated_size.wrapping_add(v);
        true
    }
}

pub trait VisitHeapObjectHeader: Sized {
    unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool;
}

impl VisitHeapObjectHeader for ObjectSizeCounter {
    #[inline(always)]
    unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        ObjectSizeCounter::visit_heap_object_header(this, header)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgeTableResetter {
    pub age_table: *mut AgeTable,
}

impl AgeTableResetter {
    #[inline]
    pub unsafe fn new() -> Self { Self { age_table: &raw mut (*CagedHeapLocalData::get()).age_table } }

    #[inline]
    pub unsafe fn run(this: *mut Self, raw_heap: *mut RawHeap) {
        HeapVisitor::<Self>::traverse(this as *mut HeapVisitor<Self>, raw_heap);
    }

    #[inline]
    pub unsafe fn visit_page(this: *mut Self, page: *mut BasePage) -> bool {
        if !BasePage::contains_young_objects(page) {
            return true;
        }
        // Mark the entire page as old in the age-table.
        // TODO(chromium:1029379): Consider decommitting pages once in a while.
        AgeTable::set_age_for_range(
            (*this).age_table,
            CagedHeap::offset_from_address(BasePage::payload_start(page) as *const rt::c_void),
            CagedHeap::offset_from_address(BasePage::payload_end(page) as *const rt::c_void),
            AgeTableAge::Old,
            AdjacentCardsPolicy::Ignore,
        );
        // Promote page.
        BasePage::set_as_containing_young_objects(page, false);
        true
    }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::visit_page(this, page as *mut BasePage)
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        Self::visit_page(this, page as *mut BasePage)
    }
}

pub trait VisitNormalPage: Sized {
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool;
}

impl VisitNormalPage for AgeTableResetter {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        AgeTableResetter::visit_normal_page(this, page)
    }
}

pub trait VisitLargePage: Sized {
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool;
}

impl VisitLargePage for AgeTableResetter {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        AgeTableResetter::visit_large_page(this, page)
    }
}

impl CheckedAllocationSampler {
    pub unsafe fn get_sample_interval(this: *const Self) -> usize {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).get_sample_interval)((*this).sampler)
    }

    pub unsafe fn on_allocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_allocated)((*this).sampler, address, size)
    }

    pub unsafe fn on_freed(this: *mut Self, address: *mut rt::c_void) {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_freed)((*this).sampler, address);
    }

    pub unsafe fn on_move(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        rt::object!(no_gc = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle));
        ((**((*this).sampler as *const *const AllocationSamplerVtable)).on_move)((*this).sampler, from, to, size)
    }
}

impl HeapBase {
    pub unsafe fn construct(
        this: *mut Self,
        mut platform: shared_ptr<Platform>,
        custom_spaces: *const VectorCustomSpaceBase,
        stack_support: StackSupport,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
        garbage_collector: *mut GarbageCollector,
        mut stack_start_marker: optional<StackStartMarker>,
        allocation_sampler: *mut AllocationSampler,
    ) {
        let _platform = rt::guard(&raw mut platform);
        (*this).base_heap_handle = HeapHandle::new();
        *(this as *mut MoveListener) = MoveListener::new();
        (*this).base_move_listener.vptr = &raw const HEAP_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_thread_id = OS::get_current_thread_id();
        RawHeap::construct(&raw mut (*this).raw_heap, this, custom_spaces);
        (*this).platform = <shared_ptr<Platform>>::new_move(&raw mut platform);
        (*this).oom_handler = make_unique::<FatalOutOfMemoryHandler>(FatalOutOfMemoryHandler::with_heap(this));
        (*this).page_backend = Self::initialize_page_backend(Self::page_allocator(this));
        HeapRegistrySubscription::construct(&raw mut (*this).heap_registry_subscription, this);
        (*this).stats_collector =
            make_unique_5::<*mut Platform, UniquePtrStatsCollector, StatsCollector>((*this).platform.get());
        (*this).stack = make_unique_3::<Stack>();
        (*this).prefinalizer_handler = make_unique_4::<Self, PreFinalizerHandler>(this);
        (*this).marker = UniquePtrMarkerBase::new();
        (*this).allocation_sampler = if !allocation_sampler.is_null() {
            optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::with_in_place_t(
                IN_PLACE,
                this,
                allocation_sampler,
            )
        } else {
            optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::from_nullopt_t(NULLOPT)
        };
        Compactor::construct(&raw mut (*this).compactor, &raw mut (*this).raw_heap);
        ObjectAllocator::construct(
            &raw mut (*this).object_allocator,
            &raw mut (*this).raw_heap,
            (*this).page_backend.deref(),
            (*this).stats_collector.deref(),
            (*this).prefinalizer_handler.deref(),
            (*this).oom_handler.deref(),
            garbage_collector,
            if optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::to_bool(
                &raw const (*this).allocation_sampler,
            ) {
                optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::value_mut(
                    &raw mut (*this).allocation_sampler,
                )
            } else {
                std::ptr::null_mut::<CheckedAllocationSampler>()
            } as *mut AllocationSampler,
        );
        Sweeper::construct(&raw mut (*this).sweeper, this);
        PersistentRegion::construct(&raw mut (*this).strong_persistent_region, this, (*this).oom_handler.deref());
        PersistentRegion::construct(&raw mut (*this).weak_persistent_region, this, (*this).oom_handler.deref());
        CrossThreadPersistentRegion::construct(
            &raw mut (*this).strong_cross_thread_persistent_region,
            (*this).oom_handler.deref(),
        );
        CrossThreadPersistentRegion::construct(
            &raw mut (*this).weak_cross_thread_persistent_region,
            (*this).oom_handler.deref(),
        );
        (*this).allocation_observer_for_process_heap_statistics = AllocationObserverImpl::new();
        OldToNewRememberedSet::construct(&raw mut (*this).remembered_set, this);
        (*this).no_gc_scope = 0;
        (*this).disallow_gc_scope = 0;
        (*this).stack_support = stack_support;
        (*this).stack_state_of_prev_gc = EmbedderStackState::NoHeapPointers;
        (*this).stack_start_marker = stack_start_marker;
        (*this).in_atomic_pause = false;
        (*this).marking_support = marking_support;
        (*this).sweeping_support = sweeping_support;
        (*this).name_for_unnamed_object = HeapObjectNameForUnnamedObject::UseHiddenName;
        (*this).move_listeners = VectorMoveListener::new();
        (*this).sampled_objects = FlatHashSetHeapObjectHeader_2::new();
        StatsCollector::register_observer(
            (*this).stats_collector.arrow(),
            &raw mut (*this).allocation_observer_for_process_heap_statistics as *mut StatsCollectorAllocationObserver,
        );
        let check_for_tls = Self::should_check_for_tls_on_stack(this);
        if stack_start_marker.to_bool() {
            Stack::set_stack_start(
                (*this).stack.arrow(),
                (*optional::<StackStartMarker>::arrow_mut_2(&raw mut stack_start_marker)).stack_start(),
                check_for_tls,
            );
        } else {
            Stack::set_stack_start(
                (*this).stack.arrow(),
                platform::Stack::get_effective_stack_start().to_void_ptr(),
                check_for_tls,
            );
        }
        if optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::to_bool(
            &raw const (*this).allocation_sampler,
        ) {
            Self::register_move_listener(this, this as *mut MoveListener);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_move_listener.vptr = &raw const HEAP_BASE_VTABLE.0.0.slots as *const rt::Table;
        if optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::to_bool(
            &raw const (*this).allocation_sampler,
        ) {
            Self::unregister_move_listener(this, this as *mut MoveListener);
            let mut begin = raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::begin::<*mut HeapObjectHeader>(
                &raw mut (*this).sampled_objects.base,
            );
            let end = raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<*mut HeapObjectHeader>(
                &raw mut (*this).sampled_objects.base,
            );
            while ne::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(
                &raw const begin,
                &raw const end,
            ) {
                let header = *RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2::deref(&raw const begin);
                CheckedAllocationSampler::on_freed(
                    optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::arrow_mut_2(
                        &raw mut (*this).allocation_sampler,
                    ),
                    HeapObjectHeader::object_start(header) as *mut rt::c_void,
                );
                RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2::inc(&raw mut begin);
            }
        }
        FlatHashSetHeapObjectHeader_2::destroy(&raw mut (*this).sampled_objects);
        VectorMoveListener::destroy(&raw mut (*this).move_listeners);
        OldToNewRememberedSet::destroy(&raw mut (*this).remembered_set);
        CrossThreadPersistentRegion::destroy(&raw mut (*this).weak_cross_thread_persistent_region);
        CrossThreadPersistentRegion::destroy(&raw mut (*this).strong_cross_thread_persistent_region);
        PersistentRegion::destroy(&raw mut (*this).weak_persistent_region);
        PersistentRegion::destroy(&raw mut (*this).strong_persistent_region);
        Sweeper::destroy(&raw mut (*this).sweeper);
        Compactor::destroy(&raw mut (*this).compactor);
        optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::destroy(
            &raw mut (*this).allocation_sampler,
        );
        UniquePtrMarkerBase::destroy::<(), (), ()>(&raw mut (*this).marker);
        UniquePtrPreFinalizerHandler::destroy_2::<()>(&raw mut (*this).prefinalizer_handler);
        UniquePtrStack::destroy_2::<()>(&raw mut (*this).stack);
        UniquePtrStatsCollector::destroy_2::<()>(&raw mut (*this).stats_collector);
        HeapRegistrySubscription::destroy(&raw mut (*this).heap_registry_subscription);
        UniquePtrPageBackend::destroy_2::<()>(&raw mut (*this).page_backend);
        UniquePtrFatalOutOfMemoryHandler::destroy_3(&raw mut (*this).oom_handler);
        <shared_ptr<Platform>>::destroy(&raw mut (*this).platform);
        RawHeap::destroy(&raw mut (*this).raw_heap);
    }

    pub unsafe fn remove_sampled_object(this: *mut Self, header: *mut HeapObjectHeader) {
        if optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::to_bool(
            &raw const (*this).allocation_sampler,
        ) && raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::erase::<
            *mut HeapObjectHeader,
            *mut HeapObjectHeader,
            (),
            (),
            HashEqHash<*mut HeapObjectHeader>,
        >(&raw mut (*this).sampled_objects.base, &raw const header)
            != 0
        {
            CheckedAllocationSampler::on_freed(
                optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::arrow_mut_2(
                    &raw mut (*this).allocation_sampler,
                ),
                HeapObjectHeader::object_start(header) as *mut rt::c_void,
            );
        }
    }

    pub unsafe fn filter_sampled_objects(this: *mut Self) {
        if optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::to_bool(
            &raw const (*this).allocation_sampler,
        ) {
            erase_if(&raw mut (*this).sampled_objects, FilterSampledObjectsClosure { this_: this });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterSampledObjectsClosure {
    pub this_: *mut HeapBase,
}

impl FilterSampledObjectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) -> bool {
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
            CheckedAllocationSampler::on_freed(
                optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::arrow_mut_2(
                    &raw mut (*(*this).this_).allocation_sampler,
                ),
                HeapObjectHeader::object_start(header) as *mut rt::c_void,
            );
            return true;
        }
        false
    }
}

impl HeapBase {
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator {
        let object = (*this).platform.arrow();
        ((**(object as *const *const PlatformVtable)).get_page_allocator)(object)
    }

    pub unsafe fn object_payload_size(this: *const Self) -> usize {
        ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), Self::raw_heap_const(this) as *mut RawHeap)
    }

    pub unsafe fn initialize_page_backend(allocator: *mut PageAllocator) -> UniquePtrPageBackend {
        let caged_heap = CagedHeap::instance();
        make_unique_page_backend(
            CagedHeap::page_allocator(caged_heap) as *mut PageAllocator,
            CagedHeap::page_allocator(caged_heap) as *mut PageAllocator,
        )
    }

    /// Returns amount of bytes allocated while executing prefinalizers.
    pub unsafe fn execute_pre_finalizers(this: *mut Self) -> usize {
        // Pre finalizers are forbidden from allocating objects.
        rt::object!(no_gc_scope = DisallowGarbageCollectionScope::construct(&raw mut (*this).base_heap_handle));
        PreFinalizerHandler::invoke_pre_finalizers((*this).prefinalizer_handler.arrow());
        PreFinalizerHandler::extract_bytes_allocated_in_prefinalizers((*this).prefinalizer_handler.arrow())
    }

    pub unsafe fn enable_generational_gc(this: *mut Self) {
        if (*this).base_heap_handle.is_young_generation_enabled {
            return;
        }
        // Commit storage for the age table.
        CagedHeap::commit_age_table(Self::page_allocator(this));
        // Notify the global flag that the write barrier must always be enabled.
        YoungGenerationEnabler::enable();
        // Enable young generation for the current heap.
        (*this).base_heap_handle.is_young_generation_enabled = true;
        // Assume everything that has so far been allocated is young.
        ObjectAllocator::mark_all_pages_as_young(&raw mut (*this).object_allocator);
    }

    pub unsafe fn reset_remembered_set(this: *mut Self) {
        if !Self::generational_gc_supported(this) {
            return;
        }
        let mut age_table_resetter = AgeTableResetter::new();
        AgeTableResetter::run(&raw mut age_table_resetter, Self::raw_heap(this));
        OldToNewRememberedSet::reset(&raw mut (*this).remembered_set);
    }

    /// Termination drops all roots (clears them out) and runs garbage collections
    /// in a bounded fixed point loop  until no new objects are created in
    /// destructors. Exceeding the loop bound results in a crash.
    pub unsafe fn terminate(this: *mut Self) {
        check!(!Self::is_marking(this), c"!IsMarking()");
        check!(!Self::is_gc_forbidden(this), c"!IsGCForbidden()");
        // Cannot use is_gc_allowed() as `Terminate()` will be invoked after detaching
        // which implies GC is prohibited at this point.
        check!(!Sweeper::is_sweeping_on_mutator_thread(Self::sweeper(this)), c"!sweeper().IsSweepingOnMutatorThread()");
        Sweeper::finish_if_running(Self::sweeper(this));
        if Self::generational_gc_supported(this) {
            (*this).base_heap_handle.is_young_generation_enabled = false;
            YoungGenerationEnabler::disable();
        }
        let max_termination_gcs: usize = 20;
        let mut gc_count: usize = 0;
        let mut more_termination_gcs_needed = false;
        loop {
            // Clear root sets.
            PersistentRegionBase::clear_all_used_nodes_2(&raw mut (*this).strong_persistent_region.base);
            PersistentRegionBase::clear_all_used_nodes_2(&raw mut (*this).weak_persistent_region.base);
            {
                rt::object!(guard = PersistentRegionLock::construct());
                CrossThreadPersistentRegion::clear_all_used_nodes(
                    &raw mut (*this).strong_cross_thread_persistent_region,
                );
                CrossThreadPersistentRegion::clear_all_used_nodes(&raw mut (*this).weak_cross_thread_persistent_region);
            }
            if Self::generational_gc_supported(this) {
                // Unmark the heap so that the sweeper destructs all objects.
                // TODO(chromium:1029379): Merge two heap iterations (unmarking +
                // sweeping) into forced finalization.
                rt::local!(unmarker = SequentialUnmarker::construct(Self::raw_heap(this)));
            }
            (*this).in_atomic_pause = true;
            StatsCollector::notify_marking_started(
                Self::stats_collector(this),
                CollectionType::Major,
                HeapMarkingType::Atomic,
                IsForcedGC::Forced,
            );
            ObjectAllocator::reset_linear_allocation_buffers(Self::object_allocator(this));
            StatsCollector::notify_marking_completed(Self::stats_collector(this), 0);
            Self::execute_pre_finalizers(this);
            Self::filter_sampled_objects(this);
            // TODO(chromium:1029379): Prefinalizers may black-allocate objects (under a
            // compile-time option). Run sweeping with forced finalization here.
            Sweeper::start(
                Self::sweeper(this),
                SweepingConfig {
                    sweeping_type: HeapSweepingType::Atomic,
                    compactable_space_handling: CompactableSpaceHandling::Sweep,
                    free_memory_handling: FreeMemoryHandling::RetainMemory,
                },
            );
            (*this).in_atomic_pause = false;
            Sweeper::finish_if_running(Self::sweeper(this));
            more_termination_gcs_needed =
                PersistentRegionBase::nodes_in_use(&raw const (*this).strong_persistent_region.base) != 0
                    || PersistentRegionBase::nodes_in_use(&raw const (*this).weak_persistent_region.base) != 0
                    || TerminateClosure::call(&TerminateClosure { this_: this });
            gc_count = gc_count.wrapping_add(1);
            if !(more_termination_gcs_needed && gc_count < max_termination_gcs) {
                break;
            }
        }
        let _cmp =
            cmp_eq_impl_usize(0, PersistentRegionBase::nodes_in_use(&raw const (*this).strong_persistent_region.base));
        rt::check!(_cmp, v8_fatal, c"0u == strong_persistent_region_.NodesInUse()");
        let _cmp =
            cmp_eq_impl_usize(0, PersistentRegionBase::nodes_in_use(&raw const (*this).weak_persistent_region.base));
        rt::check!(_cmp, v8_fatal, c"0u == weak_persistent_region_.NodesInUse()");
        {
            rt::object!(guard = PersistentRegionLock::construct());
            let _cmp = cmp_eq_impl_usize(
                0,
                CrossThreadPersistentRegion::nodes_in_use(&raw const (*this).strong_cross_thread_persistent_region),
            );
            rt::check!(_cmp, v8_fatal, c"0u == strong_cross_thread_persistent_region_.NodesInUse()");
            let _cmp = cmp_eq_impl_usize(
                0,
                CrossThreadPersistentRegion::nodes_in_use(&raw const (*this).weak_cross_thread_persistent_region),
            );
            rt::check!(_cmp, v8_fatal, c"0u == weak_cross_thread_persistent_region_.NodesInUse()");
        }
        check_le!(gc_count, max_termination_gcs, c"gc_count <= kMaxTerminationGCs");
        ObjectAllocator::reset_linear_allocation_buffers(Self::object_allocator(this));
        (*this).disallow_gc_scope = (*this).disallow_gc_scope.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateClosure {
    pub this_: *mut HeapBase,
}

impl TerminateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        rt::object!(guard = PersistentRegionLock::construct());
        CrossThreadPersistentRegion::nodes_in_use(&raw const (*(*this).this_).strong_cross_thread_persistent_region)
            != 0
            || CrossThreadPersistentRegion::nodes_in_use(
                &raw const (*(*this).this_).weak_cross_thread_persistent_region,
            ) != 0
    }
}

impl HeapBase {
    pub unsafe fn collect_statistics(ret: *mut HeapStatistics, this: *mut Self, detail_level: DetailLevel) {
        if matches!(detail_level, DetailLevel::Brief) {
            let pooled_memory =
                NormalPageMemoryPool::pooled_memory(PageBackend::page_pool((*this).page_backend.arrow()));
            let committed_memory =
                StatsCollector::allocated_memory_size((*this).stats_collector.arrow()).wrapping_add(pooled_memory);
            let resident_memory =
                StatsCollector::resident_memory_size((*this).stats_collector.arrow()).wrapping_add(pooled_memory);
            *ret = HeapStatistics {
                committed_size_bytes: committed_memory,
                resident_size_bytes: resident_memory,
                used_size_bytes: StatsCollector::allocated_object_size((*this).stats_collector.arrow()),
                pooled_memory_size_bytes: pooled_memory,
                detail_level: DetailLevel::Brief,
                space_stats: VectorSpaceStatistics::new(),
                type_names: VectorStringAllocator::new(),
            };
            return;
        }
        Sweeper::finish_if_running(&raw mut (*this).sweeper);
        ObjectAllocator::reset_linear_allocation_buffers(&raw mut (*this).object_allocator);
        HeapStatisticsCollector::collect_detailed_statistics(
            ret,
            &mut rt::scoped(HeapStatisticsCollector::new()).0,
            this,
        );
    }

    /// MoveListener implementation:
    pub unsafe fn on_move(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        let header_from = from as *mut HeapObjectHeader;
        let it = raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::find::<
            *mut HeapObjectHeader,
            *mut HeapObjectHeader,
            (),
            (),
            HashEqHash<*mut HeapObjectHeader>,
        >(&raw mut (*this).sampled_objects.base, &raw const header_from);
        if ne::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(
            &raw const it,
            &raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<*mut HeapObjectHeader>(
                &raw mut (*this).sampled_objects.base,
            ),
        ) {
            raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::erase_raw_hash_set_iterator::<
                *mut HeapObjectHeader,
            >(&raw mut (*this).sampled_objects.base, it);
            let header_to = to as *mut HeapObjectHeader;
            if CheckedAllocationSampler::on_move(
                optional_2::<CheckedAllocationSampler, OptionalMoveBaseCheckedAllocationSampler>::arrow_mut_2(
                    &raw mut (*this).allocation_sampler,
                ),
                HeapObjectHeader::object_start(header_from) as *mut rt::c_void,
                HeapObjectHeader::object_start(header_to) as *mut rt::c_void,
                size_including_header,
            ) {
                raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::insert_2(
                    &raw mut (*this).sampled_objects.base,
                    header_to,
                );
            }
        }
    }

    pub unsafe fn call_move_listeners(this: *mut Self, from: *mut u8, to: *mut u8, size_including_header: usize) {
        for listener in rt::each(
            VectorMoveListener::begin(&raw mut (*this).move_listeners).__i,
            VectorMoveListener::end(&raw mut (*this).move_listeners).__i,
        ) {
            ((**(*listener as *const *const MoveListenerVtable)).on_move)(*listener, from, to, size_including_header);
        }
    }

    pub unsafe fn register_move_listener(this: *mut Self, listener: *mut MoveListener) {
        // Registering the same listener multiple times would work, but probably
        // indicates a mistake in the component requesting the registration.
        VectorMoveListener::push_back(&raw mut (*this).move_listeners, listener);
    }

    pub unsafe fn unregister_move_listener(this: *mut Self, listener: *mut MoveListener) {
        let it = remove::<MoveListener>(
            VectorMoveListener::begin(&raw mut (*this).move_listeners),
            VectorMoveListener::end(&raw mut (*this).move_listeners),
            &raw const listener,
        );
        VectorMoveListener::erase_wrap_iter(
            &raw mut (*this).move_listeners,
            __wrap_iter::<*const *mut MoveListener>::from_ptr(it),
            __wrap_iter::<*const *mut MoveListener>::from_ptr(VectorMoveListener::end(&raw mut (*this).move_listeners)),
        );
    }

    pub unsafe fn is_gc_forbidden(this: *const Self) -> bool { (*this).disallow_gc_scope > 0 }

    pub unsafe fn is_gc_allowed(this: *const Self) -> bool {
        // GC is prohibited in a GC forbidden scope, or when currently sweeping an
        // object.
        !Sweeper::is_sweeping_on_mutator_thread(Self::sweeper_const(this)) && !Self::in_no_gc_scope(this)
    }

    pub unsafe fn current_thread_is_heap_thread(this: *const Self) -> bool {
        (*this).heap_thread_id == OS::get_current_thread_id()
    }

    pub unsafe fn stack_start_marker(this: *mut Self) -> optional<StackStartMarker> { (*this).stack_start_marker }

    pub unsafe fn should_check_for_tls_on_stack(this: *const Self) -> bool {
        // TODO(540324230):
        // 1. Remove `!stack_start_marker_` once embedders migrate to
        //    StackStartScope.
        // 2. Remove this method entirely and always check for TLS, once Blink
        //    correctly sets the stack start for all non-main threads.
        if !(*this).stack_start_marker.to_bool() && !platform::Stack::has_custom_current_thread_stack_start() {
            return false;
        }
        true
    }
}

impl ClassNameAsHeapObjectNameScope {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap = heap;
        (*this).saved_heap_object_name_value = HeapBase::name_of_unnamed_object((*this).heap);
        HeapBase::set_name_of_unnamed_object((*this).heap, HeapObjectNameForUnnamedObject::UseClassNameIfSupported);
    }
}

impl Construct<HeapBase> for ClassNameAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut HeapBase) { ClassNameAsHeapObjectNameScope::construct(this, heap) }
}

impl ClassNameAsHeapObjectNameScope {
    pub unsafe fn destroy(this: *mut Self) {
        HeapBase::set_name_of_unnamed_object((*this).heap, (*this).saved_heap_object_name_value);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ClassNameAsHeapObjectNameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ClassNameAsHeapObjectNameScope::destroy(this) }
}
