// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/heap/heap-utils.cc, test/cctest/heap/heap-utils.h

use std::ptr;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::memory::{
    allocator, default_delete, eq_unique_ptr, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::source_location::source_location;
use crate::lib::vector::{VectorI32Vector, VectorTask, vector};
use crate::src::base::flags::GCFlags;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_3, check_eq, unreachable};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::free_list::FreeListCategory;
use crate::src::heap::heap::{CompleteSweepingReason, GCFlag, Heap, SweepingForcedFinalizationMode};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::new_spaces::{NewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, IsolateSafepointScope, SafepointScope};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::test_::cctest::cctest::{CcTest, TestPlatform};
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_14_VALUE, SOURCE_LOCATION_IMPL_30_VALUE, SOURCE_LOCATION_IMPL_44_VALUE,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::base_space::BaseSpace, src::heap::mutable_page::MutablePage};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualEvacuationCandidatesSelectionScope {
    pub _empty: u8,
}

impl ManualEvacuationCandidatesSelectionScope {
    /// Marking a page as an evacuation candidate update the page flags which may
    /// race with reading the page flag during concurrent marking.
    #[inline]
    pub unsafe fn new(p1: Ptr<ManualGCScope>) -> Self {
        let this = Self { _empty: 0 };
        // DCHECK(!v8_flags.manual_evacuation_candidates_selection);
        V8_FLAGS.manual_evacuation_candidates_selection.set(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(v8_flags.manual_evacuation_candidates_selection);
        V8_FLAGS.manual_evacuation_candidates_selection.set(false);
    }
}

impl rt::Destroy for ManualEvacuationCandidatesSelectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualEvacuationCandidatesSelectionScope) {
        ManualEvacuationCandidatesSelectionScope::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: TestPlatform,
    pub taskrunner: shared_ptr<MockTaskRunner>,
    pub worker_tasks: VectorTask,
}

rt::derives!(MockPlatform, base: TestPlatform);

impl MockPlatform {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        for task in rt::each(self.worker_tasks.begin_mut().__i, self.worker_tasks.end_mut().__i) {
            CcTest::default_platform().post_task_on_worker_thread(
                TaskPriority::UserVisible,
                unique_ptr::new_move(task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_44_VALUE.p() }),
            );
        }
        self.worker_tasks.clear_2();
        self.worker_tasks.destroy_2();
        self.taskrunner.destroy();
        TestPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.worker_tasks.push_back(task.p());
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformVtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub get_page_allocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MockPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MockPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MockPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut MockPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut MockPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut MockPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MockPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, f64, *const SourceLocation),
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut TestPlatform).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut TestPlatform).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { (*p0).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe {
            Ptr::new(p0 as *mut TestPlatform).monotonically_increasing_time()
        },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut TestPlatform).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut TestPlatform).create_job_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut TestPlatform).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
            )
        },
    },
},));

/// ManualGCScope allows for disabling GC heuristics. This is useful for tests
/// that want to check specific corner cases around GC.
///
/// The scope will finalize any ongoing GC on the provided Isolate. If no Isolate
/// is manually provided, it is assumed that a CcTest setup (e.g.
/// CcTest::initialize_vm()) is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualGCScope {
    pub isolate: Ptr<isolate::Isolate>,
    pub flag_concurrent_marking: bool,
    pub flag_concurrent_sweeping: bool,
    pub flag_concurrent_minor_ms_marking: bool,
    pub flag_stress_concurrent_allocation: bool,
    pub flag_stress_incremental_marking: bool,
    pub flag_parallel_marking: bool,
    pub flag_detect_ineffective_gcs_near_heap_limit: bool,
    pub flag_cppheap_concurrent_marking: bool,
}

impl rt::Destroy for ManualGCScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualGCScope) { ManualGCScope::destroy(&*this) }
}

pub unsafe fn seal_current_objects(heap: Ptr<Heap>) {
    // If you see this check failing, disable the flag at the start of your test:
    // v8_flags.stress_concurrent_allocation.Set(false);
    // Background thread allocating concurrently interferes with this function.
    check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
    invoke_major_gc(heap);
    invoke_major_gc(heap);
    heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
    heap.free_main_thread_linear_allocation_areas();
    let range = heap.old_space();
    let begin = range.begin_mut();
    let end = range.end_mut();
    while begin.ne(end) {
        let page = begin.deref();
        page.mark_never_allocate_for_testing();
        begin.inc_normal_page();
    }
}

pub unsafe fn fixed_array_len_from_size(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE)
        .min(FixedArray::MAX_REGULAR_LENGTH)
}

pub unsafe fn create_padding(
    heap: Ptr<Heap>,
    padding_size: i32,
    allocation: AllocationType,
    out_handles: Ptr<DirectHandleVector<FixedArray>>,
    object_size: i32,
) {
    let isolate = heap.isolate();
    let mut allocate_memory: i32 = 0;
    let mut length: i32 = 0;
    let mut free_memory = padding_size;
    heap.free_main_thread_linear_allocation_areas();
    if matches!(allocation, AllocationType::Old) {
        let overall_free_memory = heap.old_space().available() as i32;
        check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    } else {
        let overall_free_memory = heap.new_space().available() as i32;
        check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    }
    while free_memory > 0 {
        if free_memory > object_size {
            allocate_memory = object_size;
            length = fixed_array_len_from_size(allocate_memory);
        } else {
            allocate_memory = free_memory;
            length = fixed_array_len_from_size(allocate_memory);
            if length <= 0 {
                // Not enough room to create another FixedArray, so create a filler.
                if matches!(allocation, AllocationType::Old) {
                    let old_space = heap.isolate().isolate_data_mut().old_allocation_info();
                    heap.create_filler_object_at(
                        old_space.top(),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional_2::new(),
                    );
                } else {
                    let new_space = heap.isolate().isolate_data_mut().new_allocation_info();
                    heap.create_filler_object_at(
                        new_space.top(),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional_2::new(),
                    );
                }
                break;
            }
        }
        let array = isolate.factory().new_fixed_array(length as u32, allocation, AllocationHint::new());
        if !out_handles.is_null() {
            out_handles.push_back(<DirectHandle<FixedArray>>::from_handle(array));
        }
        check!((matches!(allocation, AllocationType::Young) && heap.new_space().contains(array.deref().base)) || (matches!(allocation, AllocationType::Old) && heap.in_old_space(TaggedObject::from_tagged_impl(array.deref().base.base))) || FlagValues::SINGLE_GENERATION.to_value(), c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*array)) || (allocation == AllocationType::kOld && heap->InOldSpace(*array)) || v8_flags.single_generation");
        free_memory = free_memory.wrapping_sub(array.size());
    }
    heap.free_main_thread_linear_allocation_areas();
}

pub unsafe fn fill_page_in_paged_space(page: Ptr<NormalPage>, out_handles: Ptr<DirectHandleVector<FixedArray>>) {
    let heap = page.heap();
    let isolate = heap.isolate();
    rt::dcheck!(MutablePage::sweeping_done(&*page));
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            isolate,
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    let paged_space = page.owner().cast::<PagedSpaceBase>();
    heap.free_linear_allocation_areas();
    rt::object!(no_observers_scope = PauseAllocationObserversScope::construct(heap));
    let epoch = heap.tracer().current_epoch();
    let begin = paged_space.begin_mut();
    let end = paged_space.end_mut();
    while begin.ne(end) {
        let p = begin.deref();
        if p != page {
            paged_space.unlink_free_list_categories(p);
        }
        begin.inc_normal_page();
    }
    // If min_block_size is larger than OFFSET_OF_DATA_START(FixedArray), all
    // blocks in the free list can be used to allocate a fixed array. This
    // guarantees that we can fill the whole page.
    // DCHECK_LT(OFFSET_OF_DATA_START(FixedArray), paged_space->free_list()->min_block_size());
    rt::scoped!(vector<i32, allocator<i32>>, available_sizes = vector::<i32, allocator<i32>>::new());
    // Collect all free list block sizes
    page.for_all_free_list_categories({
        let available_sizes = available_sizes.p();
        move |category: Ptr<FreeListCategory>| {
            category.iterate_nodes_for_testing(move |node: Tagged<FreeSpace>| {
                let node_size = node.size();
                if node_size >= MAX_REGULAR_HEAP_OBJECT_SIZE {
                    available_sizes.push_back_copy(node_size);
                }
            });
        }
    });
    // Allocate as many max size arrays as possible, while making sure not to
    // leave behind a block too small to fit a FixedArray.
    let max_array_length = fixed_array_len_from_size(MAX_REGULAR_HEAP_OBJECT_SIZE);
    let mut i: usize = 0;
    while i < available_sizes.size() {
        let mut available_size = *available_sizes.index_mut(i);
        while available_size > MAX_REGULAR_HEAP_OBJECT_SIZE {
            let fixed_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                max_array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            if !out_handles.is_null() {
                out_handles.push_back(fixed_array);
            }
            available_size -= MAX_REGULAR_HEAP_OBJECT_SIZE;
        }
        i += 1;
    }
    heap.free_linear_allocation_areas();
    // Allocate FixedArrays in remaining free list blocks, from largest
    // category to smallest.
    rt::scoped!(VectorI32Vector, remaining_sizes = VectorI32Vector::new());
    page.for_all_free_list_categories({
        let remaining_sizes = remaining_sizes.p();
        move |category: Ptr<FreeListCategory>| {
            remaining_sizes.push_back(Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0));
            let sizes_in_category = remaining_sizes.index_mut(remaining_sizes.size().wrapping_sub(1));
            category.iterate_nodes_for_testing(move |node: Tagged<FreeSpace>| {
                let node_size = node.size();
                rt::dcheck!(0 < fixed_array_len_from_size(node_size));
                sizes_in_category.push_back_copy(node_size);
            });
        }
    });
    let range = reversed(remaining_sizes.p());
    let begin_2 = range.begin_2();
    let end_2 = range.end_2();
    while ne_ptr___wrap_iter(begin_2, end_2) {
        let sizes_in_category = begin_2.deref();
        for size in rt::values(sizes_in_category.begin().__i, sizes_in_category.end().__i) {
            rt::dcheck!(size <= MAX_REGULAR_HEAP_OBJECT_SIZE);
            let array_length = fixed_array_len_from_size(size);
            rt::dcheck!(0 < array_length);
            let fixed_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            if !out_handles.is_null() {
                out_handles.push_back(fixed_array);
            }
        }
        begin_2.inc();
    }
    rt::dcheck!(0 == page.available_in_free_list());
    // DCHECK_EQ(0, page->AvailableInFreeListFromAllocatedBytes());
    let begin_3 = paged_space.begin_mut();
    let end_3 = paged_space.end_mut();
    while begin_3.ne(end_3) {
        let p = begin_3.deref();
        if p != page {
            paged_space.relink_free_list_categories(p);
        }
        begin_3.inc_normal_page();
    }
    // Allocations in this method should not require a GC.
    check_eq!(epoch, heap.tracer().current_epoch(), c"epoch == heap->tracer()->CurrentEpoch()");
    heap.free_linear_allocation_areas();
}

pub unsafe fn fill_current_page_but_n_bytes(
    space: Ptr<SemiSpaceNewSpace>,
    extra_bytes: i32,
    out_handles: Ptr<DirectHandleVector<FixedArray>>,
) {
    space.heap().free_main_thread_linear_allocation_areas();
    rt::object!(pause_observers = PauseAllocationObserversScope::construct(space.heap()));
    // We cannot rely on `space->limit()` to point to the end of the current page
    // in the case where inline allocations are disabled, it actually points to
    // the current allocation pointer.
    rt::dcheck!(
        !!BaseSpace::heap(&*space).is_inline_allocation_enabled()
            || BaseSpace::heap(&*space).new_space_top() == BaseSpace::heap(&*space).new_space_limit()
    );
    let space_remaining = space.get_space_remaining_on_current_page_for_testing();
    check!(space_remaining >= extra_bytes, c"space_remaining >= extra_bytes");
    let new_linear_size = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    create_padding(space.heap(), space_remaining, AllocationType::Young, out_handles, MAX_REGULAR_HEAP_OBJECT_SIZE);
    space.heap().free_main_thread_linear_allocation_areas();
}

pub unsafe fn fill_current_page(space: Ptr<NewSpace>, out_handles: Ptr<DirectHandleVector<FixedArray>>) {
    if V8_FLAGS.minor_ms.to_value() {
        let top = space.heap().new_space_top();
        space.heap().free_main_thread_linear_allocation_areas();
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(space.heap()));
        if top == NULL_ADDRESS {
            return;
        }
        let page = NormalPage::from_allocation_area_address(top);
        space.heap().ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        fill_page_in_paged_space(page, out_handles);
        space.heap().free_main_thread_linear_allocation_areas();
    } else {
        fill_current_page_but_n_bytes(SemiSpaceNewSpace::from(space), 0, out_handles);
    }
}

/// Helper function that simulates many incremental marking steps until
/// marking is completed.
pub unsafe fn simulate_incremental_marking(heap: Ptr<Heap>, force_completion: bool) {
    check_3!(V8_FLAGS.incremental_marking, c"v8_flags.incremental_marking");
    let marking = heap.incremental_marking();
    if heap.sweeping_in_progress() {
        rt::object!(scope = IsolateSafepointScope::construct(heap));
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
    }
    if marking.is_minor_marking() {
        // If minor incremental marking is running, we need to finalize it first
        // because of the advance_for_testing call in this function which is currently
        // only possible for MajorMC.
        heap.collect_garbage(
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::FinalizeMinorMSForMajorGC,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
    if marking.is_stopped() {
        heap.start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
    }
    check!(marking.is_marking(), c"marking->IsMarking()");
    if !force_completion {
        return;
    }
    rt::object!(
        scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            heap.isolate(),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    MarkingBarrier::publish_all(heap);
    marking.mark_roots_for_testing();
    while !marking.is_major_marking_complete() {
        marking.advance_for_testing(STEP_SIZE, usize::MAX);
    }
}

pub const STEP_SIZE: TimeDelta = TimeDelta { delta: 100000 };

/// Helper function that simulates a full old-space in the heap.
pub unsafe fn simulate_full_space(space: Ptr<PagedSpace>) {
    let heap = space.heap();
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            heap.isolate(),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    heap.free_linear_allocation_areas();
    // If you see this check failing, disable the flag at the start of your test:
    // v8_flags.stress_concurrent_allocation.Set(false);
    // Background thread allocating concurrently interferes with this function.
    check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
    if space.heap().sweeping_in_progress() {
        space.heap().ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
    }
    space.reset_free_list();
}

pub unsafe fn abandon_currently_free_memory(space: Ptr<PagedSpace>) {
    let heap = space.heap();
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            heap.isolate(),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    heap.free_linear_allocation_areas();
    let begin = space.begin_mut();
    let end = space.end_mut();
    while begin.ne(end) {
        let page = begin.deref();
        page.mark_never_allocate_for_testing();
        begin.inc_normal_page();
    }
}

pub unsafe fn invoke_major_gc(heap: Ptr<Heap>) {
    heap.collect_garbage(
        AllocationSpace::OLD_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

pub unsafe fn invoke_major_gc_with_gc_flag(heap: Ptr<Heap>, gc_flag: GCFlag) {
    heap.collect_all_garbage(
        GCFlags::from_flag_gc_flag(gc_flag),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
    );
}

pub unsafe fn invoke_minor_gc(heap: Ptr<Heap>) {
    heap.collect_garbage(
        AllocationSpace::NEW_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

pub unsafe fn invoke_atomic_major_gc(heap: Ptr<Heap>) {
    heap.precise_collect_all_garbage(
        GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
    );
    if heap.sweeping_in_progress() {
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
    }
}

pub unsafe fn invoke_atomic_minor_gc(heap: Ptr<Heap>) {
    invoke_minor_gc(heap);
    if heap.sweeping_in_progress() {
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
    }
}

pub unsafe fn invoke_memory_reducing_major_gcs(heap: Ptr<Heap>) {
    heap.collect_all_available_garbage(GarbageCollectionReason::Testing);
}

pub unsafe fn collect_shared_garbage(heap: Ptr<Heap>) {
    heap.collect_garbage_shared(heap.main_thread_local_heap(), GarbageCollectionReason::Testing);
}

pub unsafe fn empty_new_space_using_gc(heap: Ptr<Heap>) { invoke_major_gc(heap); }

pub unsafe fn force_evacuation_candidate(page: Ptr<NormalPage>) {
    let isolate = page.owner().heap().isolate();
    rt::object!(
        safepoint = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            isolate,
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    check_3!(V8_FLAGS.manual_evacuation_candidates_selection, c"v8_flags.manual_evacuation_candidates_selection");
    page.set_forced_evacuation_candidate_for_testing(true);
    page.owner().heap().free_linear_allocation_areas();
}

pub unsafe fn in_correct_generation(object: TaggedHeapObject) -> bool {
    if FlagValues::SINGLE_GENERATION.to_value() {
        !HeapLayout::in_young_generation_heap_object(object)
    } else {
        HeapLayout::in_young_generation_heap_object(object)
    }
}

pub unsafe fn grow_new_space_to_maximum_capacity(heap: Ptr<Heap>) {
    rt::object!(scope = IsolateSafepointScope::construct(heap));
    heap.new_space().grow_to_maximum_capacity_for_testing();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
}

rt::derives!(MockTaskRunner, base: TaskRunner);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay: -1.0, task: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockTaskRunnerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        self.task.destroy::<(), (), (), ()>();
        TaskRunner::destroy(self);
    }

    #[inline]
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task.assign_move::<(), (), ()>(task.p());
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.m().delay = delay_in_seconds;
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_14_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_delayed_task_impl(unique_ptr::new_move(task.p()), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn pending_task(&self) -> bool { !eq_unique_ptr(self.task, Ptr::null()) }

    #[inline]
    pub unsafe fn delay(&self) -> f64 { self.delay }

    #[inline]
    pub unsafe fn perform_task(&self) {
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::new_move(self.task.p()));
        task.run();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut MockTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockTaskRunner),
    pub delete: unsafe fn(*mut MockTaskRunner),
    pub post_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
}

pub static MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockTaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockTaskRunnerVtable {
        idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
        non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
        non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
        },
        post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
    },
},));

impl MockPlatform {
    pub unsafe fn construct(&self) {
        *self.p().cast::<TestPlatform>().m() = TestPlatform::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        self.m().taskrunner = <shared_ptr<MockTaskRunner>>::with_ptr::<
            shared_ptr_shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>,
        >(rt::new_at(
            rt::operator_new(size_of::<MockTaskRunner>()).cast::<MockTaskRunner>(),
            MockTaskRunner::new(),
        ));
        self.m().worker_tasks = VectorTask::new();
    }

    pub unsafe fn get_foreground_task_runner(&self, isolate: Ptr<Isolate>, p2: TaskPriority) -> shared_ptr<TaskRunner> {
        shared_ptr::from_shared_ptr_copy(self.taskrunner)
    }

    pub unsafe fn pending_task(&self) -> bool { self.taskrunner.pending_task() }

    pub unsafe fn perform_task(&self) { self.taskrunner.perform_task(); }

    pub unsafe fn delay(&self) -> f64 { self.taskrunner.delay() }
}

impl ManualGCScope {
    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>) {
        self.m().isolate = isolate;
        self.m().flag_concurrent_marking = V8_FLAGS.concurrent_marking.to_value();
        self.m().flag_concurrent_sweeping = V8_FLAGS.concurrent_sweeping.to_value();
        self.m().flag_concurrent_minor_ms_marking = V8_FLAGS.concurrent_minor_ms_marking.to_value();
        self.m().flag_stress_concurrent_allocation = V8_FLAGS.stress_concurrent_allocation.to_value();
        self.m().flag_stress_incremental_marking = V8_FLAGS.stress_incremental_marking.to_value();
        self.m().flag_parallel_marking = V8_FLAGS.parallel_marking.to_value();
        self.m().flag_detect_ineffective_gcs_near_heap_limit =
            V8_FLAGS.detect_ineffective_gcs_near_heap_limit.to_value();
        self.m().flag_cppheap_concurrent_marking = V8_FLAGS.cppheap_concurrent_marking.to_value();
        // Some tests run threaded (back-to-back) and thus the GC may already be
        // running by the time a ManualGCScope is created. Finalizing existing marking
        // prevents any undefined/unexpected behavior.
        if !isolate.is_null() {
            let heap = isolate.heap_mut();
            if heap.incremental_marking().is_marking() {
                invoke_atomic_major_gc(heap);
            }
        }
        V8_FLAGS.concurrent_marking.set(false);
        V8_FLAGS.concurrent_sweeping.set(false);
        V8_FLAGS.concurrent_minor_ms_marking.set(false);
        V8_FLAGS.stress_incremental_marking.set(false);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        // Parallel marking has a dependency on concurrent marking.
        V8_FLAGS.parallel_marking.set(false);
        V8_FLAGS.detect_ineffective_gcs_near_heap_limit.set(false);
        // CppHeap concurrent marking has a dependency on concurrent marking.
        V8_FLAGS.cppheap_concurrent_marking.set(false);
        if !self.isolate.is_null() {
            CppHeap::from(self.isolate.heap_mut().cpp_heap()).update_gc_capabilities_from_flags_for_testing();
        }
    }

    pub unsafe fn destroy(&self) {
        V8_FLAGS.concurrent_marking.set(self.flag_concurrent_marking);
        V8_FLAGS.concurrent_sweeping.set(self.flag_concurrent_sweeping);
        V8_FLAGS.concurrent_minor_ms_marking.set(self.flag_concurrent_minor_ms_marking);
        V8_FLAGS.stress_concurrent_allocation.set(self.flag_stress_concurrent_allocation);
        V8_FLAGS.stress_incremental_marking.set(self.flag_stress_incremental_marking);
        V8_FLAGS.parallel_marking.set(self.flag_parallel_marking);
        V8_FLAGS.detect_ineffective_gcs_near_heap_limit.set(self.flag_detect_ineffective_gcs_near_heap_limit);
        V8_FLAGS.cppheap_concurrent_marking.set(self.flag_cppheap_concurrent_marking);
        if !self.isolate.is_null() {
            CppHeap::from(self.isolate.heap_mut().cpp_heap()).update_gc_capabilities_from_flags_for_testing();
        }
    }
}
