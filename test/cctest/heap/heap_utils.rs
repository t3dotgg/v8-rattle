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
use crate::lib::iterator::{ReverseIteratorI32, __wrap_iter, ne_wrap_iter};
use crate::lib::memory::{
    Delete, allocator, default_delete, eq_unique_ptr, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::vector::{VectorI32Vector, VectorTask, vector};
use crate::src::base::flags::GCFlags;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_3, check_eq_2, unreachable};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::execution::isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::free_list::FreeListCategory;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{CompleteSweepingReason, GCFlag, Heap, SweepingForcedFinalizationMode};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, IsolateSafepointScope, SafepointScope};
use crate::src::heap::spaces::{PageIterator, Space};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::test_::cctest::cctest::{CcTest, TestPlatform};
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_10_VALUE, SOURCE_LOCATION_IMPL_133_VALUE, SOURCE_LOCATION_IMPL_95_VALUE,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualEvacuationCandidatesSelectionScope {
    pub _empty: u8,
}

impl ManualEvacuationCandidatesSelectionScope {
    /// Marking a page as an evacuation candidate update the page flags which may
    /// race with reading the page flag during concurrent marking.
    #[inline]
    pub unsafe fn new(p1: *mut ManualGCScope) -> Self {
        let this = Self { _empty: 0 };
        // DCHECK(!v8_flags.manual_evacuation_candidates_selection);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // DCHECK(v8_flags.manual_evacuation_candidates_selection);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, false);
    }
}

impl rt::Destroy for ManualEvacuationCandidatesSelectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualEvacuationCandidatesSelectionScope) {
        ManualEvacuationCandidatesSelectionScope::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: TestPlatform,
    pub taskrunner: shared_ptr<MockTaskRunner>,
    pub worker_tasks: VectorTask,
}

impl MockPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MOCK_PLATFORM_VTABLE);
        for task in rt::each(
            VectorTask::begin_mut(&raw mut (*this).worker_tasks).__i,
            VectorTask::end_mut(&raw mut (*this).worker_tasks).__i,
        ) {
            Platform::post_task_on_worker_thread(
                CcTest::default_platform(),
                TaskPriority::UserVisible,
                unique_ptr::new_move(task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_10_VALUE.p() }),
            );
        }
        VectorTask::clear_2(&raw mut (*this).worker_tasks);
        VectorTask::destroy_2(&raw mut (*this).worker_tasks);
        shared_ptr::destroy(&raw mut (*this).taskrunner);
        TestPlatform::destroy(this as *mut TestPlatform);
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        VectorTask::push_back_move(&raw mut (*this).worker_tasks, &raw mut task);
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut Isolate) -> bool { false }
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
        destroy: MockPlatform::destroy,
        delete: |p0| unsafe {
            MockPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: |p0| unsafe { TestPlatform::get_page_allocator(p0 as *mut TestPlatform) },
        get_thread_isolated_allocator: |p0| unsafe {
            TestPlatform::get_thread_isolated_allocator(p0 as *mut TestPlatform)
        },
        get_zero_segment_size: |p0| unsafe { Platform::get_zero_segment_size(p0 as *mut Platform) },
        on_critical_memory_pressure: |p0| unsafe { TestPlatform::on_critical_memory_pressure(p0 as *mut TestPlatform) },
        number_of_worker_threads: |p0| unsafe { TestPlatform::number_of_worker_threads(p0 as *mut TestPlatform) },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            MockPlatform::get_foreground_task_runner(p0, p1, TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: MockPlatform::idle_tasks_enabled,
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe {
            TestPlatform::monotonically_increasing_time(p0 as *mut TestPlatform)
        },
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: |p0| unsafe { TestPlatform::current_clock_time_millis(p0 as *mut TestPlatform) },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
        get_tracing_controller: |p0| unsafe { TestPlatform::get_tracing_controller(p0 as *mut TestPlatform) },
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            TestPlatform::create_job_impl(p0 as *mut TestPlatform, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            MockPlatform::post_task_on_worker_thread_impl(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            TestPlatform::post_delayed_task_on_worker_thread_impl(
                p0 as *mut TestPlatform,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                p4,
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
    pub isolate: *mut isolate::Isolate,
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
    unsafe fn destroy(this: *mut ManualGCScope) { ManualGCScope::destroy(this) }
}

pub unsafe fn seal_current_objects(heap: *mut Heap) {
    // If you see this check failing, disable the flag at the start of your test:
    // v8_flags.stress_concurrent_allocation.Set(false);
    // Background thread allocating concurrently interferes with this function.
    check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
    invoke_major_gc(heap);
    invoke_major_gc(heap);
    Heap::ensure_sweeping_completed(heap, SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
    Heap::free_main_thread_linear_allocation_areas(heap);
    let range = Heap::old_space(heap);
    let mut begin = PagedSpaceBase::begin_mut(range as *mut PagedSpaceBase);
    let end = PagedSpaceBase::end_mut(range as *mut PagedSpaceBase);
    while begin.ne(end) {
        let page = PageIterator::deref(&raw mut begin);
        NormalPage::mark_never_allocate_for_testing(page);
        PageIterator::inc(&raw mut begin);
    }
}

pub unsafe fn fixed_array_len_from_size(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE)
        .min(FixedArray::MAX_REGULAR_LENGTH)
}

pub unsafe fn create_padding(
    heap: *mut Heap,
    padding_size: i32,
    allocation: AllocationType,
    out_handles: *mut DirectHandleVector<FixedArray>,
    object_size: i32,
) {
    let isolate = Heap::isolate(heap);
    let mut allocate_memory: i32 = 0;
    let mut length: i32 = 0;
    let mut free_memory = padding_size;
    Heap::free_main_thread_linear_allocation_areas(heap);
    if matches!(allocation, AllocationType::Old) {
        let overall_free_memory = PagedSpaceBase::available(Heap::old_space(heap) as *const PagedSpaceBase) as i32;
        check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    } else {
        let overall_free_memory = Space::available(Heap::new_space(heap) as *const Space) as i32;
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
                    let old_space =
                        IsolateData::old_allocation_info(isolate::Isolate::isolate_data_mut(Heap::isolate(heap)));
                    Heap::create_filler_object_at(
                        heap,
                        LinearAllocationArea::top(old_space),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional::<AllocationType>::new_allocation_type(),
                    );
                } else {
                    let new_space =
                        IsolateData::new_allocation_info(isolate::Isolate::isolate_data_mut(Heap::isolate(heap)));
                    Heap::create_filler_object_at(
                        heap,
                        LinearAllocationArea::top(new_space),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional::<AllocationType>::new_allocation_type(),
                    );
                }
                break;
            }
        }
        let array = FactoryBase::<Factory>::new_fixed_array(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation,
            AllocationHint::new(),
        );
        if !out_handles.is_null() {
            DirectHandleVector::push_back(out_handles, DirectHandle::from_handle(array));
        }
        check!((matches!(allocation, AllocationType::Young) && NewSpace::contains(Heap::new_space(heap), array.deref().base)) || (matches!(allocation, AllocationType::Old) && Heap::in_old_space(heap, TaggedObject::from_tagged_impl(array.deref().base.base))) || FlagValues::SINGLE_GENERATION.to_value(), c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*array)) || (allocation == AllocationType::kOld && heap->InOldSpace(*array)) || v8_flags.single_generation");
        free_memory = free_memory.wrapping_sub(HeapObject::size(array.arrow().arrow() as *const HeapObject));
    }
    Heap::free_main_thread_linear_allocation_areas(heap);
}

pub unsafe fn fill_page_in_paged_space(page: *mut NormalPage, out_handles: *mut DirectHandleVector<FixedArray>) {
    let heap = BasePage::heap(page as *const BasePage);
    let isolate = Heap::isolate(heap);
    rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            isolate,
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    let paged_space = MutablePage::owner(page as *const MutablePage) as *mut PagedSpaceBase;
    Heap::free_linear_allocation_areas(heap);
    rt::object!(no_observers_scope = PauseAllocationObserversScope::construct(heap));
    let epoch = GCTracer::current_epoch(Heap::tracer(heap));
    let mut begin = PagedSpaceBase::begin_mut(paged_space);
    let end = PagedSpaceBase::end_mut(paged_space);
    while begin.ne(end) {
        let p = PageIterator::deref(&raw mut begin);
        if p != page {
            PagedSpaceBase::unlink_free_list_categories(paged_space, p);
        }
        PageIterator::inc(&raw mut begin);
    }
    // If min_block_size is larger than OFFSET_OF_DATA_START(FixedArray), all
    // blocks in the free list can be used to allocate a fixed array. This
    // guarantees that we can fill the whole page.
    // DCHECK_LT(OFFSET_OF_DATA_START(FixedArray), paged_space->free_list()->min_block_size());
    rt::scoped!(vector<i32, allocator<i32>>, available_sizes = vector::<i32, allocator<i32>>::new());
    // Collect all free list block sizes
    NormalPage::for_all_free_list_categories(page, {
        let available_sizes = &raw mut available_sizes;
        move |category: *mut FreeListCategory| {
            FreeListCategory::iterate_nodes_for_testing(category, move |node: Tagged<FreeSpace>| {
                let node_size = FreeSpace::size(node.arrow());
                if node_size >= MAX_REGULAR_HEAP_OBJECT_SIZE {
                    vector::push_back_copy(available_sizes, node_size);
                }
            });
        }
    });
    // Allocate as many max size arrays as possible, while making sure not to
    // leave behind a block too small to fit a FixedArray.
    let max_array_length = fixed_array_len_from_size(MAX_REGULAR_HEAP_OBJECT_SIZE);
    let mut i: usize = 0;
    while i < vector::size(&raw const available_sizes) {
        let mut available_size = *vector::index_mut(&raw mut available_sizes, i);
        while available_size > MAX_REGULAR_HEAP_OBJECT_SIZE {
            let fixed_array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                max_array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            if !out_handles.is_null() {
                DirectHandleVector::push_back(out_handles, fixed_array);
            }
            available_size -= MAX_REGULAR_HEAP_OBJECT_SIZE;
        }
        i += 1;
    }
    Heap::free_linear_allocation_areas(heap);
    // Allocate FixedArrays in remaining free list blocks, from largest
    // category to smallest.
    rt::scoped!(VectorI32Vector, remaining_sizes = VectorI32Vector::new());
    NormalPage::for_all_free_list_categories(page, {
        let remaining_sizes = &raw mut remaining_sizes;
        move |category: *mut FreeListCategory| {
            VectorI32Vector::push_back_move(remaining_sizes, &mut rt::scoped(vector::<i32, allocator<i32>>::new()).0);
            let sizes_in_category =
                VectorI32Vector::index_mut(remaining_sizes, VectorI32Vector::size(remaining_sizes).wrapping_sub(1));
            FreeListCategory::iterate_nodes_for_testing(category, move |node: Tagged<FreeSpace>| {
                let node_size = FreeSpace::size(node.arrow());
                rt::dcheck!(0 < fixed_array_len_from_size(node_size));
                vector::push_back_copy(sizes_in_category, node_size);
            });
        }
    });
    let range = reversed::<_, __wrap_iter<*mut vector<i32, allocator<i32>>>, _>(&raw mut remaining_sizes);
    let mut begin_2 = range.begin();
    let end_2 = range.end();
    while ne_wrap_iter(begin_2, end_2) {
        let sizes_in_category =
            begin_2.deref_2::<*mut vector<i32, allocator<i32>>, 0>() as *const vector<i32, allocator<i32>>;
        for size in rt::values(vector::begin(sizes_in_category).__i, vector::end(sizes_in_category).__i) {
            rt::dcheck!(size <= MAX_REGULAR_HEAP_OBJECT_SIZE);
            let array_length = fixed_array_len_from_size(size);
            rt::dcheck!(0 < array_length);
            let fixed_array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            if !out_handles.is_null() {
                DirectHandleVector::push_back(out_handles, fixed_array);
            }
        }
        ReverseIteratorI32::inc(&raw mut begin_2);
    }
    rt::dcheck!(0 == NormalPage::available_in_free_list(page));
    // DCHECK_EQ(0, page->AvailableInFreeListFromAllocatedBytes());
    let mut begin_3 = PagedSpaceBase::begin_mut(paged_space);
    let end_3 = PagedSpaceBase::end_mut(paged_space);
    while begin_3.ne(end_3) {
        let p = PageIterator::deref(&raw mut begin_3);
        if p != page {
            PagedSpaceBase::relink_free_list_categories(paged_space, p);
        }
        PageIterator::inc(&raw mut begin_3);
    }
    // Allocations in this method should not require a GC.
    check_eq_2!(epoch, GCTracer::current_epoch(Heap::tracer(heap)), c"epoch == heap->tracer()->CurrentEpoch()");
    Heap::free_linear_allocation_areas(heap);
}

pub unsafe fn fill_current_page_but_n_bytes(
    space: *mut SemiSpaceNewSpace,
    extra_bytes: i32,
    out_handles: *mut DirectHandleVector<FixedArray>,
) {
    Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
    rt::object!(pause_observers = PauseAllocationObserversScope::construct(BaseSpace::heap(space as *const BaseSpace)));
    // We cannot rely on `space->limit()` to point to the end of the current page
    // in the case where inline allocations are disabled, it actually points to
    // the current allocation pointer.
    rt::dcheck!(
        !!Heap::is_inline_allocation_enabled(BaseSpace::heap(space as *const BaseSpace))
            || Heap::new_space_top(BaseSpace::heap(space as *const BaseSpace))
                == Heap::new_space_limit(BaseSpace::heap(space as *const BaseSpace))
    );
    let space_remaining = SemiSpaceNewSpace::get_space_remaining_on_current_page_for_testing(space);
    check!(space_remaining >= extra_bytes, c"space_remaining >= extra_bytes");
    let new_linear_size = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    create_padding(
        BaseSpace::heap(space as *const BaseSpace),
        space_remaining,
        AllocationType::Young,
        out_handles,
        MAX_REGULAR_HEAP_OBJECT_SIZE,
    );
    Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
}

pub unsafe fn fill_current_page(space: *mut NewSpace, out_handles: *mut DirectHandleVector<FixedArray>) {
    if V8_FLAGS.minor_ms.to_value() {
        let top = Heap::new_space_top(BaseSpace::heap(space as *const BaseSpace));
        Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
        rt::object!(
            pause_observers = PauseAllocationObserversScope::construct(BaseSpace::heap(space as *const BaseSpace))
        );
        if top == NULL_ADDRESS {
            return;
        }
        let page = NormalPage::from_allocation_area_address(top);
        Heap::ensure_sweeping_completed(
            BaseSpace::heap(space as *const BaseSpace),
            SweepingForcedFinalizationMode::V8Only,
            CompleteSweepingReason::Testing,
        );
        fill_page_in_paged_space(page, out_handles);
        Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
    } else {
        fill_current_page_but_n_bytes(SemiSpaceNewSpace::from(space), 0, out_handles);
    }
}

/// Helper function that simulates many incremental marking steps until
/// marking is completed.
pub unsafe fn simulate_incremental_marking(heap: *mut Heap, force_completion: bool) {
    check_3!(V8_FLAGS.incremental_marking, c"v8_flags.incremental_marking");
    let marking = Heap::incremental_marking(heap);
    if Heap::sweeping_in_progress(heap) {
        rt::object!(scope = IsolateSafepointScope::construct(heap));
        Heap::ensure_sweeping_completed(heap, SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
    }
    if IncrementalMarking::is_minor_marking(marking) {
        // If minor incremental marking is running, we need to finalize it first
        // because of the advance_for_testing call in this function which is currently
        // only possible for MajorMC.
        Heap::collect_garbage(
            heap,
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::FinalizeMinorMSForMajorGC,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
    if IncrementalMarking::is_stopped(marking) {
        Heap::start_incremental_marking(
            heap,
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
    }
    check!(IncrementalMarking::is_marking(marking), c"marking->IsMarking()");
    if !force_completion {
        return;
    }
    rt::object!(
        scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            Heap::isolate(heap),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    MarkingBarrier::publish_all(heap);
    IncrementalMarking::mark_roots_for_testing(marking);
    while !IncrementalMarking::is_major_marking_complete(marking) {
        IncrementalMarking::advance_for_testing(marking, STEP_SIZE, usize::MAX);
    }
}

pub const STEP_SIZE: TimeDelta = TimeDelta { delta: 100000 };

/// Helper function that simulates a full old-space in the heap.
pub unsafe fn simulate_full_space(space: *mut PagedSpace) {
    let heap = BaseSpace::heap(space as *const BaseSpace);
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            Heap::isolate(heap),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    Heap::free_linear_allocation_areas(heap);
    // If you see this check failing, disable the flag at the start of your test:
    // v8_flags.stress_concurrent_allocation.Set(false);
    // Background thread allocating concurrently interferes with this function.
    check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
    if Heap::sweeping_in_progress(BaseSpace::heap(space as *const BaseSpace)) {
        Heap::ensure_sweeping_completed(
            BaseSpace::heap(space as *const BaseSpace),
            SweepingForcedFinalizationMode::V8Only,
            CompleteSweepingReason::Testing,
        );
    }
    PagedSpaceBase::reset_free_list(space as *mut PagedSpaceBase);
}

pub unsafe fn abandon_currently_free_memory(space: *mut PagedSpace) {
    let heap = BaseSpace::heap(space as *const BaseSpace);
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            Heap::isolate(heap),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    Heap::free_linear_allocation_areas(heap);
    let mut begin = PagedSpaceBase::begin_mut(space as *mut PagedSpaceBase);
    let end = PagedSpaceBase::end_mut(space as *mut PagedSpaceBase);
    while begin.ne(end) {
        let page = PageIterator::deref(&raw mut begin);
        NormalPage::mark_never_allocate_for_testing(page);
        PageIterator::inc(&raw mut begin);
    }
}

pub unsafe fn invoke_major_gc(heap: *mut Heap) {
    Heap::collect_garbage(
        heap,
        AllocationSpace::OLD_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

pub unsafe fn invoke_major_gc_with_gc_flag(heap: *mut Heap, gc_flag: GCFlag) {
    Heap::collect_all_garbage(
        heap,
        GCFlags::from_flag_gc_flag(gc_flag),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
    );
}

pub unsafe fn invoke_minor_gc(heap: *mut Heap) {
    Heap::collect_garbage(
        heap,
        AllocationSpace::NEW_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

pub unsafe fn invoke_atomic_major_gc(heap: *mut Heap) {
    Heap::precise_collect_all_garbage(
        heap,
        GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
    );
    if Heap::sweeping_in_progress(heap) {
        Heap::ensure_sweeping_completed(
            heap,
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
    }
}

pub unsafe fn invoke_atomic_minor_gc(heap: *mut Heap) {
    invoke_minor_gc(heap);
    if Heap::sweeping_in_progress(heap) {
        Heap::ensure_sweeping_completed(
            heap,
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
    }
}

pub unsafe fn invoke_memory_reducing_major_gcs(heap: *mut Heap) {
    Heap::collect_all_available_garbage(heap, GarbageCollectionReason::Testing);
}

pub unsafe fn collect_shared_garbage(heap: *mut Heap) {
    Heap::collect_garbage_shared(heap, Heap::main_thread_local_heap(heap), GarbageCollectionReason::Testing);
}

pub unsafe fn empty_new_space_using_gc(heap: *mut Heap) { invoke_major_gc(heap); }

pub unsafe fn force_evacuation_candidate(page: *mut NormalPage) {
    let isolate = Heap::isolate(BaseSpace::heap(MutablePage::owner(page as *const MutablePage) as *const BaseSpace));
    rt::object!(
        safepoint = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            isolate,
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    check_3!(V8_FLAGS.manual_evacuation_candidates_selection, c"v8_flags.manual_evacuation_candidates_selection");
    BasePage::set_forced_evacuation_candidate_for_testing(page as *mut BasePage, true);
    Heap::free_linear_allocation_areas(BaseSpace::heap(
        MutablePage::owner(page as *const MutablePage) as *const BaseSpace
    ));
}

pub unsafe fn in_correct_generation(object: TaggedHeapObject) -> bool {
    if FlagValues::SINGLE_GENERATION.to_value() {
        !HeapLayout::in_young_generation_heap_object(object)
    } else {
        HeapLayout::in_young_generation_heap_object(object)
    }
}

pub unsafe fn grow_new_space_to_maximum_capacity(heap: *mut Heap) {
    rt::object!(scope = IsolateSafepointScope::construct(heap));
    NewSpace::grow_to_maximum_capacity_for_testing(Heap::new_space(heap));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
}

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay: -1.0, task: unique_ptr::new() };
        this.base.vptr = rt::table!(MOCK_TASK_RUNNER_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockTaskRunnerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_TASK_RUNNER_VTABLE);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).task);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

rt::forward!(MockTaskRunner as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unique_ptr::assign_move::<(), (), ()>(&raw mut (*this).task, &raw mut task);
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_95_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        (*this).delay = delay_in_seconds;
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_133_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Self::post_delayed_task_impl(this, unique_ptr::new_move(&raw mut task), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn pending_task(this: *mut Self) -> bool { !eq_unique_ptr((*this).task, ptr::null_mut()) }

    #[inline]
    pub unsafe fn delay(this: *mut Self) -> f64 { (*this).delay }

    #[inline]
    pub unsafe fn perform_task(this: *mut Self) {
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::new_move(&raw mut (*this).task));
        Task::run(task.arrow());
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
        idle_tasks_enabled: MockTaskRunner::idle_tasks_enabled,
        non_nestable_tasks_enabled: MockTaskRunner::non_nestable_tasks_enabled,
        non_nestable_delayed_tasks_enabled: MockTaskRunner::non_nestable_delayed_tasks_enabled,
        destroy: MockTaskRunner::destroy,
        delete: |p0| unsafe {
            MockTaskRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        post_task_impl: |p0, p1, p2| unsafe { MockTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2) },
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            MockTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
        },
        post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
        },
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { MockTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2) },
    },
},));

impl MockPlatform {
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TestPlatform) = TestPlatform::new();
        (*this).base.base.vptr = rt::table!(MOCK_PLATFORM_VTABLE);
        (*this).taskrunner = shared_ptr::with_ptr::<
            MockTaskRunner,
            unique_ptr<MockTaskRunner, default_delete<MockTaskRunner>>,
            shared_ptr_shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>,
        >(rt::new_at(
            rt::operator_new(size_of::<MockTaskRunner>()) as *mut MockTaskRunner,
            MockTaskRunner::new(),
        ));
        (*this).worker_tasks = VectorTask::new();
    }

    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_shared_ptr_copy((*this).taskrunner)
    }

    pub unsafe fn pending_task(this: *mut Self) -> bool { MockTaskRunner::pending_task((*this).taskrunner.arrow()) }

    pub unsafe fn perform_task(this: *mut Self) { MockTaskRunner::perform_task((*this).taskrunner.arrow()); }

    pub unsafe fn delay(this: *mut Self) -> f64 { MockTaskRunner::delay((*this).taskrunner.arrow()) }
}

impl ManualGCScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate) {
        (*this).isolate = isolate;
        (*this).flag_concurrent_marking = V8_FLAGS.concurrent_marking.to_value();
        (*this).flag_concurrent_sweeping = V8_FLAGS.concurrent_sweeping.to_value();
        (*this).flag_concurrent_minor_ms_marking = V8_FLAGS.concurrent_minor_ms_marking.to_value();
        (*this).flag_stress_concurrent_allocation = V8_FLAGS.stress_concurrent_allocation.to_value();
        (*this).flag_stress_incremental_marking = V8_FLAGS.stress_incremental_marking.to_value();
        (*this).flag_parallel_marking = V8_FLAGS.parallel_marking.to_value();
        (*this).flag_detect_ineffective_gcs_near_heap_limit =
            V8_FLAGS.detect_ineffective_gcs_near_heap_limit.to_value();
        (*this).flag_cppheap_concurrent_marking = V8_FLAGS.cppheap_concurrent_marking.to_value();
        // Some tests run threaded (back-to-back) and thus the GC may already be
        // running by the time a ManualGCScope is created. Finalizing existing marking
        // prevents any undefined/unexpected behavior.
        if !isolate.is_null() {
            let heap = isolate::Isolate::heap_mut(isolate);
            if IncrementalMarking::is_marking(Heap::incremental_marking(heap)) {
                invoke_atomic_major_gc(heap);
            }
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_sweeping, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_minor_ms_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        // Parallel marking has a dependency on concurrent marking.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit, false);
        // CppHeap concurrent marking has a dependency on concurrent marking.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).cppheap_concurrent_marking, false);
        if !(*this).isolate.is_null() {
            CppHeap::update_gc_capabilities_from_flags_for_testing(CppHeap::from(Heap::cpp_heap(
                isolate::Isolate::heap_mut((*this).isolate),
            )));
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_marking, (*this).flag_concurrent_marking);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_sweeping, (*this).flag_concurrent_sweeping);
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).concurrent_minor_ms_marking,
            (*this).flag_concurrent_minor_ms_marking,
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).stress_concurrent_allocation,
            (*this).flag_stress_concurrent_allocation,
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).stress_incremental_marking,
            (*this).flag_stress_incremental_marking,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_marking, (*this).flag_parallel_marking);
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit,
            (*this).flag_detect_ineffective_gcs_near_heap_limit,
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).cppheap_concurrent_marking,
            (*this).flag_cppheap_concurrent_marking,
        );
        if !(*this).isolate.is_null() {
            CppHeap::update_gc_capabilities_from_flags_for_testing(CppHeap::from(Heap::cpp_heap(
                isolate::Isolate::heap_mut((*this).isolate),
            )));
        }
    }
}
