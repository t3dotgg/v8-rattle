// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/sweeper.cc, src/heap/sweeper.h

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, find_wrap_iter, sort_with_comp};
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic, atomic_ref,
};
use crate::lib::functional::equal_to;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapU32U32;
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{OptionalRwxMemoryWriteScope, optional};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_52_VALUE, SOURCE_LOCATION_IMPL_717_VALUE, SOURCE_LOCATION_IMPL_751_VALUE, source_location,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeU32U32;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{check, check_gt_3};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{
    AccessMode, AllocationSpace, ConcurrencyMode, HeapObjectReferenceType, TAGGED_SIZE, ThreadKind, TrustedPointerMode,
    ZAP_VALUE,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::free_list::FreeList;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{CodePageMemoryModificationScopeForDebugging, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, MaybeObjectSize, NewSpaceVisitor, VisitMapPointer};
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRangeIterator, ReadMapAndSize};
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_state::NonAtomicMarkingState;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{ConcurrentSweepingState, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::PagedNewSpace;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::spaces::Space;
use crate::src::heap::zapping::should_zap_garbage;
use crate::src::init::v8::V8;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase,
    ObjectHashTableBase,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::map::{Map, ObjectFields, VisitorId};
use crate::src::objects::objects::Object;
use crate::src::objects::objects_body_descriptors::{
    EphemeronHashTableBodyDescriptor, VisitPointer, VisitPointerCompressedMaybeObjectSlot, VisitPointers,
    VisitPointersCompressedMaybeObjectSlot,
};
use crate::src::objects::slots::{ExternalPointerSlot, SLOT_DATA_SIZE_U32, SlotBase, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::GarbageCollector, src::copies::base::macros::is_aligned_usize_i32,
    src::heap::incremental_marking::IncrementalMarking, src::heap::large_spaces::LargeObjectSpace,
};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FreeSpaceTreatmentMode {
    IgnoreFreeSpace,
    ZapFreeSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper {
    pub heap: *mut Heap,
    pub marking_state: *mut NonAtomicMarkingState,
    pub mutex: Mutex,
    pub cv_page_swept: ConditionVariable,
    pub swept_list: [vector<*mut NormalPage, allocator<*mut NormalPage>>; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub sweeping_list:
        [vector<*mut NormalPage, allocator<*mut NormalPage>>; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub has_sweeping_work: [AtomicBool; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub has_swept_pages: [AtomicBool; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub sweeping_list_for_promoted_page_iteration: vector<*mut MutablePage, allocator<*mut MutablePage>>,
    pub main_thread_local_sweeper: LocalSweeper,
    pub major_sweeping_state: SweeperSweepingState<{ SweepingScope::Major as i32 }>,
    pub minor_sweeping_state: SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>,
    /// The following fields are used for maintaining an order between iterating
    /// promoted pages and sweeping array buffer extensions.
    pub promoted_pages_for_iteration_count: usize,
    pub iterated_promoted_pages_count: atomic<usize, AtomicBaseTrue<usize>>,
    pub promoted_pages_iteration_notification_mutex: Mutex,
    pub promoted_pages_iteration_notification_variable: ConditionVariable,
    pub promoted_page_iteration_in_progress: AtomicBool,
}

/// When the scope is entered, the concurrent sweeping tasks
/// are preempted and are not looking at the heap objects, concurrent sweeping
/// is resumed when the scope is exited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseMajorSweepingScope {
    pub sweeper: *mut Sweeper,
    pub resume_on_exit: bool,
}

impl rt::Destroy for PauseMajorSweepingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseMajorSweepingScope) { PauseMajorSweepingScope::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SweepingMode {
    EagerDuringGC,
    LazyOrConcurrent,
}

/// LocalSweeper holds local data structures required for sweeping and is used
/// to initiate sweeping and promoted page iteration on multiple threads. Each
/// thread should holds its own LocalSweeper. Once sweeping is done, all
/// LocalSweepers should be finalized on the main thread.
///
/// LocalSweeper is not thread-safe and should not be concurrently by several
/// threads. The exceptions to this rule are allocations during parallel
/// evacuation and from concurrent allocators. In practice the data structures
/// in LocalSweeper are only actively used for new space sweeping. Since
/// parallel evacuators and concurrent allocators never try to allocate in new
/// space, they will never contribute to new space sweeping and thus can use
/// the main thread's local sweeper without risk of data races.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalSweeper {
    pub sweeper: *mut Sweeper,
}

impl LocalSweeper {
    #[inline]
    // DCHECK_NOT_NULL(sweeper);
    pub unsafe fn new(sweeper: *mut Sweeper) -> Self { Self { sweeper } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SweepingScope {
    Minor,
    Major,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperSweepingState<const SCOPE: i32, T = ConcurrentMajorSweeper> {
    pub sweeper: *mut Sweeper,
    /// Main thread can finalize sweeping, while background threads allocation
    /// slow path checks this flag to see whether it could support concurrent
    /// sweeping.
    pub in_progress: AtomicBool,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub concurrent_sweepers: vector<T, allocator<T>>,
    pub trace_id: usize,
    pub background_trace_id: usize,
    pub should_reduce_memory: bool,
}

impl<const SCOPE: i32, T: Copy> SweeperSweepingState<SCOPE, T> {
    #[inline]
    pub unsafe fn in_progress(this: *const Self) -> bool {
        __atomic_base::to_value(&raw const (*this).in_progress.base)
    }

    #[inline]
    pub unsafe fn concurrent_sweepers(this: *mut Self) -> *mut vector<T, allocator<T>> {
        &raw mut (*this).concurrent_sweepers
    }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> usize { (*this).trace_id }

    #[inline]
    pub unsafe fn background_trace_id(this: *const Self) -> usize { (*this).background_trace_id }

    pub unsafe fn construct(this: *mut Self, sweeper: *mut Sweeper) {
        (*this).sweeper = sweeper;
        (*this).in_progress = AtomicBool::from_value(false);
        (*this).job_handle = unique_ptr::new();
        (*this).concurrent_sweepers = vector::new();
        (*this).trace_id = 0;
        (*this).background_trace_id = 0;
        (*this).should_reduce_memory = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        // DCHECK(!in_progress);
        // DCHECK(concurrent_sweepers.empty());
        // DCHECK(!has_valid_job());
        vector::destroy(&raw mut (*this).concurrent_sweepers);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn has_valid_job(this: *const Self) -> bool {
        (*this).job_handle.to_bool() && JobHandle::is_valid((*this).job_handle.arrow())
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn has_active_job(this: *const Self) -> bool {
        Self::has_valid_job(this) && JobHandle::is_active((*this).job_handle.arrow())
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stop_concurrent_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            JobHandle::cancel((*this).job_handle.arrow());
        }
    }

    pub unsafe fn initialize_sweeping(this: *mut Self) {
        // DCHECK(!has_valid_job());
        // DCHECK(!in_progress);
        // DCHECK(concurrent_sweepers.empty());
        // DCHECK_IMPLIES(scope == Sweeper::SweepingScope::Minor, v8_flags.minor_ms);
        // DCHECK_IMPLIES(scope == Sweeper::SweepingScope::Minor, !sweeper->heap->should_reduce_memory());
        (*this).should_reduce_memory =
            SCOPE != SweepingScope::Minor as i32 && Heap::should_reduce_memory((*(*this).sweeper).heap);
        (*this).trace_id =
            ((*this).sweeper as usize ^ GCTracer::current_epoch(Heap::tracer((*(*this).sweeper).heap)) as usize) << 1;
        (*this).background_trace_id = (*this).trace_id.wrapping_add(1);
    }

    pub unsafe fn start_sweeping(this: *mut Self) {
        // DCHECK(!has_valid_job());
        // DCHECK(!in_progress);
        // DCHECK(concurrent_sweepers.empty());
        // DCHECK_NE(0, trace_id);
        // DCHECK_NE(0, background_trace_id);
        AtomicBool::assign(&raw mut (*this).in_progress, true);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn join_sweeping(this: *mut Self) {
        // DCHECK(in_progress);
        if Self::has_valid_job(this) {
            JobHandle::join((*this).job_handle.arrow());
        }
    }

    pub unsafe fn finish_sweeping(this: *mut Self) {
        // DCHECK(in_progress);
        // Sweeping jobs were already joined.
        // DCHECK(!has_valid_job());
        vector::clear(&raw mut (*this).concurrent_sweepers);
        AtomicBool::assign(&raw mut (*this).in_progress, false);
    }
}

impl SweeperSweepingState<{ SweepingScope::Major as i32 }> {
    #[inline]
    pub unsafe fn should_reduce_memory(this: *const Self) -> bool { (*this).should_reduce_memory }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_concurrent_sweeping(this: *mut Self) {
        // DCHECK(!has_valid_job());
        // DCHECK(in_progress);
        if V8_FLAGS.concurrent_sweeping.to_value() && !(*(*(*this).sweeper).heap).delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>, job = make_unique::<_, unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>>(MajorSweeperJob::new(Heap::isolate((*(*this).sweeper).heap), (*this).sweeper)));
            let scope_id: ScopeId = if SweepingScope::Major == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            // DCHECK_NE(GCTracer::Scope::MC_SWEEP, scope_id);
            // DCHECK_NE(GCTracer::Scope::MC_BACKGROUND_SWEEPING, scope_id);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).sweeper).heap),
                scope_id,
                ThreadKind::Main,
            ));
            // DCHECK_IMPLIES(v8_flags.minor_ms, concurrent_sweepers.empty());
            let max_concurrent_sweeper_count = MajorSweeperJob::MAX_TASKS
                .min(Platform::number_of_worker_threads(V8::get_current_platform()).wrapping_add(1));
            if vector::empty(&raw const (*this).concurrent_sweepers) {
                for _ in 0..max_concurrent_sweeper_count {
                    vector::emplace_back_with_arg(&raw mut (*this).concurrent_sweepers, (*this).sweeper);
                }
            }
            // DCHECK_EQ(max_concurrent_sweeper_count, concurrent_sweepers.size());
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn pause(this: *mut Self) {
        if !(*this).job_handle.to_bool() || !JobHandle::is_valid((*this).job_handle.arrow()) {
            return;
        }
        // DCHECK(v8_flags.concurrent_sweeping);
        JobHandle::cancel((*this).job_handle.arrow());
        unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).job_handle,
            ptr::null_mut(),
        );
    }

    pub unsafe fn resume(this: *mut Self) {
        // DCHECK(in_progress);
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(
                    &mut rt::scoped(make_unique::<_, unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>>(
                        MajorSweeperJob::new(Heap::isolate((*(*this).sweeper).heap), (*this).sweeper),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_717_VALUE.p() }),
            ))
            .0,
        );
    }
}

impl Sweeper {
    #[inline]
    pub unsafe fn major_sweeping_in_progress(this: *const Self) -> bool {
        SweeperSweepingState::in_progress(&raw const (*this).major_sweeping_state)
    }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(this: *const Self) -> bool {
        SweeperSweepingState::in_progress(&raw const (*this).minor_sweeping_state)
    }

    #[inline]
    pub unsafe fn sweeping_in_progress(this: *const Self) -> bool {
        Self::minor_sweeping_in_progress(this) || Self::major_sweeping_in_progress(this)
    }

    #[inline]
    pub unsafe fn sweeping_in_progress_for_space(this: *const Self, space: AllocationSpace) -> bool {
        if matches!(space, AllocationSpace::NEW_SPACE) {
            return Self::minor_sweeping_in_progress(this);
        }
        Self::major_sweeping_in_progress(this)
    }

    pub const NUMBER_OF_SWEEPING_SPACES: i32 =
        AllocationSpace::LAST_SWEEPABLE_SPACE as i32 - AllocationSpace::FIRST_SWEEPABLE_SPACE as i32 + 1;

    #[inline]
    pub unsafe fn for_all_sweeping_spaces(this: *const Self, callback: impl Fn(AllocationSpace) + Copy) {
        if V8_FLAGS.minor_ms.to_value() {
            callback(AllocationSpace::NEW_SPACE);
        }
        callback(AllocationSpace::OLD_SPACE);
        callback(AllocationSpace::CODE_SPACE);
        callback(AllocationSpace::SHARED_SPACE);
        callback(AllocationSpace::TRUSTED_SPACE);
        callback(AllocationSpace::SHARED_TRUSTED_SPACE);
    }

    #[inline]
    // DCHECK(IsValidSweepingSpace(space));
    pub unsafe fn get_sweep_space_index(space: AllocationSpace) -> i32 {
        (space as i32).wrapping_sub(AllocationSpace::FIRST_SWEEPABLE_SPACE as i32)
    }
}

impl SweepingScope {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Minor as i32 || number > Self::Major as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Atomically zap the specified area.
#[inline(always)]
pub unsafe fn atomic_zap_block(addr: usize, size_in_bytes: usize) {
    const { assert!(size_of::<u32>() == TAGGED_SIZE as usize) };
    rt::dcheck!(is_aligned_usize_i32(addr, TAGGED_SIZE));
    rt::dcheck!(is_aligned_usize_i32(size_in_bytes, TAGGED_SIZE));
    let size_in_tagged = size_in_bytes / TAGGED_SIZE as usize;
    let mut current_addr = addr as *mut u32;
    for _ in 0..size_in_tagged {
        atomic_ref::new::<4>(current_addr).base.store(ZAP_TAGGED, MEMORY_ORDER_RELAXED);
        current_addr = current_addr.add(1);
    }
}

pub const ZAP_TAGGED: u32 = ZAP_VALUE as u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMajorSweeper {
    pub sweeper: *mut Sweeper,
    pub local_sweeper: LocalSweeper,
}

impl ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn new(sweeper: *mut Sweeper) -> Self {
        let mut this = Self { sweeper, local_sweeper: rt::room!(LocalSweeper) };
        this.local_sweeper = LocalSweeper::new(this.sweeper);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn concurrent_sweep_space(
        this: *mut Self,
        identity: AllocationSpace,
        delegate: *mut JobDelegate,
        is_main_thread: bool,
    ) -> bool {
        // DCHECK(IsValidSweepingSpace(identity));
        rt::dcheck!(!matches!(identity, AllocationSpace::NEW_SPACE));
        while !JobDelegate::should_yield(delegate) {
            let page = Sweeper::get_sweeping_page_safe((*this).sweeper, identity);
            if page.is_null() {
                return true;
            }
            LocalSweeper::parallel_sweep_page(
                &raw mut (*this).local_sweeper,
                page,
                identity,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
            );
        }
        false
    }
}

rt::forward!(ConcurrentMajorSweeper as NewWithZone<*mut Sweeper, (), false, (), (), false>: new(sweeper: *mut Sweeper) -> Self = Self::new);

pub const NEW_SPACE: AllocationSpace = AllocationSpace::NEW_SPACE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMinorSweeper {
    pub sweeper: *mut Sweeper,
    pub local_sweeper: LocalSweeper,
}

impl ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn new(sweeper: *mut Sweeper) -> Self {
        let mut this = Self { sweeper, local_sweeper: rt::room!(LocalSweeper) };
        this.local_sweeper = LocalSweeper::new(this.sweeper);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn concurrent_sweep_space(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) -> bool {
        // DCHECK(IsValidSweepingSpace(NEW_SPACE));
        while !JobDelegate::should_yield(delegate) {
            let page = Sweeper::get_sweeping_page_safe((*this).sweeper, NEW_SPACE);
            if page.is_null() {
                return true;
            }
            LocalSweeper::parallel_sweep_page(
                &raw mut (*this).local_sweeper,
                page,
                NEW_SPACE,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
            );
        }
        false
    }

    #[inline]
    pub unsafe fn concurrent_sweep_promoted_pages(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        if LocalSweeper::parallel_iterate_promoted_pages_with_delegate(&raw mut (*this).local_sweeper, delegate) {
            return true;
        }
        false
    }
}

rt::forward!(ConcurrentMinorSweeper as NewWithZone<*mut Sweeper, (), false, (), (), false>: new(sweeper: *mut Sweeper) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MajorSweeperJob {
    pub base: JobTask,
    pub sweeper: *mut Sweeper,
    pub concurrent_sweepers: *mut vector<ConcurrentMajorSweeper, allocator<ConcurrentMajorSweeper>>,
    pub tracer: *mut GCTracer,
    pub trace_id: usize,
}

impl MajorSweeperJob {
    /// Major sweeping jobs don't sweep new space.
    pub const NUMBER_OF_MAJOR_SWEEPING_SPACES: i32 = Sweeper::NUMBER_OF_SWEEPING_SPACES - 1;

    pub const MAX_TASKS: i32 = Self::NUMBER_OF_MAJOR_SWEEPING_SPACES;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, sweeper: *mut Sweeper) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            sweeper,
            concurrent_sweepers: ptr::null_mut(),
            tracer: ptr::null_mut(),
            trace_id: 0,
        };
        this.base.vptr = rt::table!(MAJOR_SWEEPER_JOB_VTABLE);
        this.concurrent_sweepers =
            SweeperSweepingState::concurrent_sweepers(&raw mut (*this.sweeper).major_sweeping_state);
        this.tracer = Heap::tracer(Isolate::heap_mut(isolate));
        this.trace_id = SweeperSweepingState::background_trace_id(&raw const (*this.sweeper).major_sweeping_state);
        // DCHECK_LE(concurrent_sweepers.size(), MAX_TASKS);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MajorSweeperJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::dcheck!(
            !JobDelegate::is_joining_thread(delegate)
                || (Heap::is_main_thread((*(*this).sweeper).heap)
                    || (!Isolate::is_shared_space_isolate(Heap::isolate((*(*this).sweeper).heap))
                        && Heap::is_main_thread(Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(
                            (*(*this).sweeper).heap
                        ))))))
        );
        Self::run_impl(
            this,
            delegate,
            JobDelegate::is_joining_thread(delegate) && Heap::is_main_thread((*(*this).sweeper).heap),
        );
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        vector::size((*this).concurrent_sweepers).min(
            worker_count.wrapping_add(
                Sweeper::concurrent_major_sweeping_page_count((*this).sweeper)
                    .wrapping_add(PAGE_PER_TASK as usize)
                    .wrapping_sub(1)
                    / PAGE_PER_TASK as usize,
            ),
        )
    }
}

pub const PAGE_PER_TASK: i32 = 2;

#[cfg(not(feature = "libv8.so"))]
impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper).heap)));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MajorSweeperMainThread")
            } else {
                string_view::of(c"MajorSweeperBgThread")
            })
        );
        rt::dcheck!(Sweeper::major_sweeping_in_progress((*this).sweeper));
        let offset = JobDelegate::get_task_id(delegate) as i32;
        // DCHECK_LT(offset, concurrent_sweepers.size());
        let concurrent_sweeper = vector::index_mut((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            Sweeper::get_tracing_scope((*this).sweeper, AllocationSpace::OLD_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        for i in 0..Self::NUMBER_OF_MAJOR_SWEEPING_SPACES {
            let space_id = AllocationSpace::from_raw(
                (AllocationSpace::FIRST_SWEEPABLE_SPACE as i32
                    + 1
                    + (offset + i) % Self::NUMBER_OF_MAJOR_SWEEPING_SPACES) as u32,
            );
            rt::dcheck!(AllocationSpace::FIRST_SWEEPABLE_SPACE as i32 <= space_id as i32);
            rt::dcheck!(space_id as i32 <= AllocationSpace::LAST_SWEEPABLE_SPACE as i32);
            rt::dcheck!(!matches!(space_id, AllocationSpace::NEW_SPACE));
            if !ConcurrentMajorSweeper::concurrent_sweep_space(concurrent_sweeper, space_id, delegate, is_main_thread) {
                return;
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MajorSweeperJobVtable {
    pub destroy: unsafe fn(*mut MajorSweeperJob),
    pub delete: unsafe fn(*mut MajorSweeperJob),
    pub run: unsafe fn(*mut MajorSweeperJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const MajorSweeperJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static MAJOR_SWEEPER_JOB_VTABLE: rt::Const<(rt::VTable<MajorSweeperJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MajorSweeperJobVtable {
        destroy: MajorSweeperJob::destroy,
        delete: |p0| unsafe {
            MajorSweeperJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MajorSweeperJob::run,
        get_max_concurrency: MajorSweeperJob::get_max_concurrency,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(MajorSweeperJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorSweeperJob {
    pub base: JobTask,
    pub sweeper: *mut Sweeper,
    pub concurrent_sweepers: *mut vector<ConcurrentMinorSweeper, allocator<ConcurrentMinorSweeper>>,
    pub tracer: *mut GCTracer,
    pub trace_id: usize,
}

impl MinorSweeperJob {
    pub const MAX_TASKS: i32 = 1;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, sweeper: *mut Sweeper) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            sweeper,
            concurrent_sweepers: ptr::null_mut(),
            tracer: ptr::null_mut(),
            trace_id: 0,
        };
        this.base.vptr = rt::table!(MINOR_SWEEPER_JOB_VTABLE);
        this.concurrent_sweepers =
            SweeperSweepingState::concurrent_sweepers(&raw mut (*this.sweeper).minor_sweeping_state);
        this.tracer = Heap::tracer(Isolate::heap_mut(isolate));
        this.trace_id = SweeperSweepingState::background_trace_id(&raw const (*this.sweeper).minor_sweeping_state);
        // DCHECK_LE(concurrent_sweepers.size(), MAX_TASKS);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MinorSweeperJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::dcheck!(
            !JobDelegate::is_joining_thread(delegate)
                || (Heap::is_main_thread((*(*this).sweeper).heap)
                    || (!Isolate::is_shared_space_isolate(Heap::isolate((*(*this).sweeper).heap))
                        && Heap::is_main_thread(Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(
                            (*(*this).sweeper).heap
                        ))))))
        );
        Self::run_impl(
            this,
            delegate,
            JobDelegate::is_joining_thread(delegate) && Heap::is_main_thread((*(*this).sweeper).heap),
        );
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        vector::size((*this).concurrent_sweepers).min(
            worker_count.wrapping_add(
                Sweeper::concurrent_minor_sweeping_page_count((*this).sweeper)
                    .wrapping_add(GET_MAX_CONCURRENCY_PAGE_PER_TASK as usize)
                    .wrapping_sub(1)
                    / GET_MAX_CONCURRENCY_PAGE_PER_TASK as usize,
            ),
        )
    }
}

pub const GET_MAX_CONCURRENCY_PAGE_PER_TASK: i32 = 2;

#[cfg(not(feature = "libv8.so"))]
impl MinorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        rt::dcheck!(Sweeper::minor_sweeping_in_progress((*this).sweeper));
        let offset = JobDelegate::get_task_id(delegate) as i32;
        // DCHECK_LT(offset, concurrent_sweepers.size());
        let concurrent_sweeper = vector::index_mut((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            Sweeper::get_tracing_scope((*this).sweeper, AllocationSpace::NEW_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper).heap)));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MinorSweeperMainThread")
            } else {
                string_view::of(c"MinorSweeperBgThread")
            })
        );
        if !ConcurrentMinorSweeper::concurrent_sweep_space(concurrent_sweeper, delegate, is_main_thread) {
            return;
        }
        ConcurrentMinorSweeper::concurrent_sweep_promoted_pages(concurrent_sweeper, delegate);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorSweeperJobVtable {
    pub destroy: unsafe fn(*mut MinorSweeperJob),
    pub delete: unsafe fn(*mut MinorSweeperJob),
    pub run: unsafe fn(*mut MinorSweeperJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const MinorSweeperJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static MINOR_SWEEPER_JOB_VTABLE: rt::Const<(rt::VTable<MinorSweeperJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorSweeperJobVtable {
        destroy: MinorSweeperJob::destroy,
        delete: |p0| unsafe {
            MinorSweeperJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MinorSweeperJob::run,
        get_max_concurrency: MinorSweeperJob::get_max_concurrency,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(MinorSweeperJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
impl SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper> {
    pub unsafe fn start_concurrent_sweeping(this: *mut Self) {
        // DCHECK(!has_valid_job());
        // DCHECK(in_progress);
        if V8_FLAGS.concurrent_sweeping.to_value() && !(*(*(*this).sweeper).heap).delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>, job = make_unique::<_, unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>>(MinorSweeperJob::new(Heap::isolate((*(*this).sweeper).heap), (*this).sweeper)));
            let scope_id: ScopeId = if SweepingScope::Minor == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            // DCHECK_NE(GCTracer::Scope::MC_SWEEP, scope_id);
            // DCHECK_NE(GCTracer::Scope::MC_BACKGROUND_SWEEPING, scope_id);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).sweeper).heap),
                scope_id,
                ThreadKind::Main,
            ));
            // DCHECK_IMPLIES(v8_flags.minor_ms, concurrent_sweepers.empty());
            let max_concurrent_sweeper_count = MinorSweeperJob::MAX_TASKS
                .min(Platform::number_of_worker_threads(V8::get_current_platform()).wrapping_add(1));
            if vector::empty(&raw const (*this).concurrent_sweepers) {
                for _ in 0..max_concurrent_sweeper_count {
                    vector::emplace_back_with_arg(&raw mut (*this).concurrent_sweepers, (*this).sweeper);
                }
            }
            // DCHECK_EQ(max_concurrent_sweeper_count, concurrent_sweepers.size());
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_751_VALUE.p() }),
                ))
                .0,
            );
        }
    }
}

impl LocalSweeper {
    /// Returns true if any swept pages can be allocated on.
    pub unsafe fn parallel_sweep_space(
        this: *mut Self,
        identity: AllocationSpace,
        sweeping_mode: SweepingMode,
        is_main_thread: bool,
        max_pages: u32,
    ) -> bool {
        let mut pages_swept: u32 = 0;
        let mut found_usable_pages = false;
        let mut page: *mut NormalPage = ptr::null_mut();
        while !({
            page = Sweeper::get_sweeping_page_safe((*this).sweeper, identity);
            page
        })
        .is_null()
        {
            Self::parallel_sweep_page(this, page, identity, sweeping_mode, is_main_thread);
            if !BasePage::never_allocate_on_chunk(page as *const BasePage) {
                found_usable_pages = true;
            }
            pages_swept = pages_swept.wrapping_add(1);
            if pages_swept >= max_pages {
                break;
            }
        }
        found_usable_pages
    }

    pub unsafe fn parallel_sweep_page(
        this: *mut Self,
        page: *mut NormalPage,
        identity: AllocationSpace,
        sweeping_mode: SweepingMode,
        is_main_thread: bool,
    ) {
        // DCHECK(IsValidSweepingSpace(identity));
        rt::dcheck!(!MutablePage::sweeping_done(page as *const MutablePage));
        {
            let _guard = rt::scoped(MutexGuard::from_mutex(MutablePage::mutex(page as *mut MutablePage)));
            rt::dcheck!(!MutablePage::sweeping_done(page as *const MutablePage));
            rt::dcheck!(matches!(
                MutablePage::concurrent_sweeping_state(page as *mut MutablePage),
                ConcurrentSweepingState::PendingSweeping
            ));
            MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::InProgress);
            let free_space_treatment_mode: FreeSpaceTreatmentMode = if should_zap_garbage() {
                FreeSpaceTreatmentMode::ZapFreeSpace
            } else {
                FreeSpaceTreatmentMode::IgnoreFreeSpace
            };
            // DCHECK_IMPLIES(identity == NEW_SPACE, !sweeper->minor_sweeping_state.should_reduce_memory());
            Sweeper::raw_sweep(
                (*this).sweeper,
                page,
                free_space_treatment_mode,
                sweeping_mode,
                if matches!(identity, AllocationSpace::NEW_SPACE) {
                    false
                } else {
                    <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::should_reduce_memory(
                        &raw const (*(*this).sweeper).major_sweeping_state,
                    )
                },
                is_main_thread,
            );
            Sweeper::add_swept_page((*this).sweeper, page, identity);
            rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
        }
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_impl(
        this: *mut Self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        if !Sweeper::sweeping_in_progress((*this).sweeper) {
            return true;
        }
        if !Sweeper::is_iterating_promoted_pages((*this).sweeper) {
            return true;
        }
        if !Self::parallel_iterate_promoted_pages_impl(this, should_yield_callback) {
            return false;
        }
        let _guard =
            rt::scoped(MutexGuard::new(&raw mut (*(*this).sweeper).promoted_pages_iteration_notification_mutex));
        // Check again that iteration is not yet finished.
        if !Sweeper::is_iterating_promoted_pages((*this).sweeper) {
            return true;
        }
        if should_yield_callback() {
            return false;
        }
        ConditionVariable::wait(
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_variable,
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_mutex,
        );
        true
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_impl_2(
        this: *mut Self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        if !Sweeper::sweeping_in_progress((*this).sweeper) {
            return true;
        }
        if !Sweeper::is_iterating_promoted_pages((*this).sweeper) {
            return true;
        }
        if !Self::parallel_iterate_promoted_pages_impl_2(this, should_yield_callback) {
            return false;
        }
        let _guard =
            rt::scoped(MutexGuard::new(&raw mut (*(*this).sweeper).promoted_pages_iteration_notification_mutex));
        // Check again that iteration is not yet finished.
        if !Sweeper::is_iterating_promoted_pages((*this).sweeper) {
            return true;
        }
        if should_yield_callback() {
            return false;
        }
        ConditionVariable::wait(
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_variable,
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_mutex,
        );
        true
    }

    pub unsafe fn parallel_iterate_promoted_pages_impl(
        this: *mut Self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        while !should_yield_callback() {
            let chunk = Sweeper::get_promoted_page_safe((*this).sweeper);
            if chunk.is_null() {
                return true;
            }
            Self::parallel_iterate_promoted_page(this, chunk);
        }
        false
    }

    pub unsafe fn parallel_iterate_promoted_pages_impl_2(
        this: *mut Self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        loop {
            let chunk = Sweeper::get_promoted_page_safe((*this).sweeper);
            if chunk.is_null() {
                return true;
            }
            Self::parallel_iterate_promoted_page(this, chunk);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Intended to be called either with a JobDelegate from a job. Returns true
    /// if iteration is finished.
    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_with_delegate(
        this: *mut Self,
        delegate: *mut JobDelegate,
    ) -> bool {
        Self::contribute_and_wait_for_promoted_pages_iteration_impl(this, move || JobDelegate::should_yield(delegate))
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration(this: *mut Self) -> bool {
        Self::contribute_and_wait_for_promoted_pages_iteration_impl_2(this, || -> bool { false })
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn parallel_iterate_promoted_pages_with_delegate(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        Self::parallel_iterate_promoted_pages_impl(this, move || JobDelegate::should_yield(delegate))
    }

    pub unsafe fn parallel_iterate_promoted_pages(this: *mut Self) -> bool {
        Self::parallel_iterate_promoted_pages_impl_2(this, || -> bool { false })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromotedPageRecordMigratedSlotVisitor {
    pub base: NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
    pub host_chunk: *mut MemoryChunk,
    pub host_page: *mut MutablePage,
    pub ephemeron_remembered_set: *mut EphemeronRememberedSet,
}

impl PromotedPageRecordMigratedSlotVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NewSpaceVisitor::<Self>::destroy_promoted_page_record_migrated_slot_visitor(this as *mut NewSpaceVisitor<Self>);
    }

    #[inline]
    pub unsafe fn new(host_page: *mut MutablePage) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<Self>::from_promoted_page_record_migrated_slot_visitor(Heap::isolate(
                BasePage::heap(host_page as *const BasePage),
            )),
            host_chunk: BasePage::chunk_mut(host_page as *mut BasePage),
            host_page,
            ephemeron_remembered_set: Heap::ephemeron_remembered_set(BasePage::heap(host_page as *const BasePage)),
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(PROMOTED_PAGE_RECORD_MIGRATED_SLOT_VISITOR_VTABLE);
        rt::dcheck!(
            matches!(BasePage::owner_identity(host_page as *const BasePage), AllocationSpace::OLD_SPACE)
                || matches!(BasePage::owner_identity(host_page as *const BasePage), AllocationSpace::LO_SPACE)
        );
        this
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, object: TaggedHeapObject) {
        let map = HeapObject::map(object.arrow());
        if matches!(Map::object_fields_from(Map::visitor_id(map.arrow())), ObjectFields::DataOnly) {
            return;
        }
        HeapVisitor::<Self>::visit_map_promoted_page_record_migrated_slot_visitor(
            &raw mut (*this).base.base.base,
            map,
            object,
        );
    }

    #[inline(always)]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        Self::visit_object_impl_map(
            this,
            host,
            HeapObject::map(host.arrow()),
            HeapObject::map_slot(host.arrow()).base.address(),
        );
    }

    #[inline(always)]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::visit_pointers_impl_compressed_object_slot(this, host, p, p.base.add::<{ SLOT_DATA_SIZE_U32 }>(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::visit_pointers_impl_compressed_maybe_object_slot(this, host, p, p.base.add::<{ SLOT_DATA_SIZE_U32 }>(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers_impl_compressed_object_slot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::visit_pointers_impl_compressed_maybe_object_slot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_js_array_buffer(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<JSArrayBuffer>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let extension = JSArrayBuffer::extension(object.arrow());
        if !extension.is_null() {
            ArrayBufferExtension::young_mark_promoted(extension);
        }
        HeapVisitor::<Self>::visit_js_array_buffer(
            &raw mut (*(this as *mut NewSpaceVisitor<Self>)).base.base,
            map,
            object,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        this: *mut Self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        HeapVisitor::visit_map_pointer_if_needed_3::<{ VisitorId::VisitEphemeronHashTable as u32 }, Self>(
            &raw mut (*(this as *mut NewSpaceVisitor<Self>)).base.base,
            table.base,
        );
        rt::scoped!(FlatHashSetI32Allocator, indices = FlatHashSetI32Allocator::new());
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let value_slot = TaggedArrayBase::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                    table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i) as u32,
                );
                Self::visit_pointer(this, table.base, value_slot);
                let key_slot = TaggedArrayBase::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                    table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                        { ENTRY_SIZE },
                        { ELEMENTS_START_INDEX },
                    >(i) as u32,
                );
                let key = key_slot.acquire_load();
                let mut key_object = TaggedHeapObject::new();
                if !key.base.get_heap_object_with_result_strong(&raw mut key_object) {
                    break 'next;
                }
                // With sticky mark-bits we don't need to update the remembered set for
                // just promoted objects, since everything is promoted.
                if !FlagValues::STICKY_MARK_BITS.to_value() && HeapLayout::in_young_generation_heap_object(key_object) {
                    raw_hash_set_2::<FlatHashSetPolicy<i32>>::insert(&raw mut indices.base, i.as_int());
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        if !raw_hash_set_2::empty(&raw const indices.base) {
            EphemeronRememberedSet::record_ephemeron_key_writes(
                (*this).ephemeron_remembered_set,
                table,
                &mut rt::scoped(FlatHashSetI32Allocator::new_move::<true, i32, Hash<i32>, equal_to<i32>, true>(
                    &raw mut indices,
                ))
                .0,
            );
        }
        EphemeronHashTableBodyDescriptor::size_of(map, table.base) as usize
    }

    /// Entries that are skipped for recording.
    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline(always)]
    pub unsafe fn visit_object_impl_map(this: *mut Self, host: TaggedHeapObject, object: Tagged<Map>, slot: usize) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.base.base.get_heap_object_with_result_strong(&raw mut value_heap_object) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_value() && (*value_chunk).in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        } else if MemoryChunk::in_writable_shared_space(value_chunk) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_impl_object(this: *mut Self, host: TaggedHeapObject, object: TaggedObject, slot: usize) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.base.get_heap_object_with_result_strong(&raw mut value_heap_object) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_value() && (*value_chunk).in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        } else if MemoryChunk::in_writable_shared_space(value_chunk) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_impl_maybe_object(
        this: *mut Self,
        host: TaggedHeapObject,
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot: usize,
    ) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.base.get_heap_object_with_result_weak(&raw mut value_heap_object) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_value() && (*value_chunk).in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        } else if MemoryChunk::in_writable_shared_space(value_chunk) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            let target =
                slot.relaxed_load(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base.base.base));
            Self::visit_object_impl_maybe_object(this, host, target, slot.base.address());
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot as *mut SlotBase<CompressedMaybeObjectSlot, u32, 4>);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            let target = slot.relaxed_load_with_cage_base(ObjectVisitorWithCageBases::cage_base(
                &raw const (*this).base.base.base.base,
            ));
            Self::visit_object_impl_object(this, host, target, slot.base.address());
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot as *mut SlotBase<CompressedObjectSlot, u32, 4>);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromotedPageRecordMigratedSlotVisitorVtable {
    pub destroy: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor),
    pub delete: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor),
    pub visit_pointers: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry:
        unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize),
}

pub static PROMOTED_PAGE_RECORD_MIGRATED_SLOT_VISITOR_VTABLE: rt::Const<(
    rt::VTable<PromotedPageRecordMigratedSlotVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PromotedPageRecordMigratedSlotVisitorVtable {
        destroy: PromotedPageRecordMigratedSlotVisitor::destroy,
        delete: |p0| unsafe {
            PromotedPageRecordMigratedSlotVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_pointers_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_custom_weak_pointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_pointer_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_code_target(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_embedded_pointer(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_external_reference(p0, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_internal_reference(p0, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_trusted_pointer(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            PromotedPageRecordMigratedSlotVisitor::visit_map_pointer(p0, rt::same_bytes(p1))
        },
    },
},));

rt::forward!(PromotedPageRecordMigratedSlotVisitor as VisitMapPointer: visit_map_pointer(this: *mut Self, host: TaggedHeapObject) = Self::visit_map_pointer);
rt::forward!(PromotedPageRecordMigratedSlotVisitor as VisitPointer: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) = Self::visit_pointer);
rt::forward!(PromotedPageRecordMigratedSlotVisitor as VisitPointerCompressedMaybeObjectSlot: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) = Self::visit_pointer_compressed_maybe_object_slot);
rt::forward!(PromotedPageRecordMigratedSlotVisitor as VisitPointers: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot) = Self::visit_pointers);
rt::forward!(PromotedPageRecordMigratedSlotVisitor as VisitPointersCompressedMaybeObjectSlot: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedMaybeObjectSlot, end: CompressedMaybeObjectSlot) = Self::visit_pointers_compressed_maybe_object_slot);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZappingMode {
    None,
    CreateFillers,
    CreateFillersAndZap,
}

pub unsafe fn should_zap_dead_objects_on_page() -> ZappingMode {
    if should_zap_garbage() || V8_FLAGS.track_gc_object_stats.to_value() {
        // We need to zap and create fillers on promoted pages when
        // --track-gc-object-stats is enabled because it expects all dead objects to
        // still be valid objects. Dead object on promoted pages may otherwise
        // contain invalid old-to-new references to pages that are gone or were
        // already reallocated.
        return ZappingMode::CreateFillersAndZap;
    }
    // Conservative stack scanning requires fillers over all dead objects
    // otherwise a false reference found on stack may result in resurrecting a
    // dead object.
    if V8_FLAGS.conservative_stack_scanning.to_value() { ZappingMode::CreateFillers } else { ZappingMode::None }
}

pub unsafe fn zap_dead_objects_in_range(
    heap: *mut Heap,
    dead_start: usize,
    dead_end: usize,
    zapping_mode: ZappingMode,
) {
    rt::dcheck!(!matches!(zapping_mode, ZappingMode::None));
    if dead_end != dead_start {
        let free_size = dead_end.wrapping_sub(dead_start);
        if matches!(zapping_mode, ZappingMode::CreateFillersAndZap) {
            atomic_zap_block(dead_start, free_size);
        }
        let mut free_space = rt::room!(WritableFreeSpace);
        WritableFreeSpace::for_non_executable_memory(&raw mut free_space, dead_start, free_size);
        Heap::create_filler_object_at_background(heap, &raw const free_space);
    }
}

impl LocalSweeper {
    pub unsafe fn parallel_iterate_promoted_page(this: *mut Self, page: *mut MutablePage) {
        // DCHECK(v8_flags.minor_ms);
        rt::dcheck!(!BasePage::is_black_allocated(page as *const BasePage));
        rt::dcheck!(!page.is_null());
        {
            let _guard = rt::scoped(MutexGuard::from_mutex(MutablePage::mutex(page)));
            rt::dcheck!(!MutablePage::sweeping_done(page));
            rt::dcheck!(matches!(
                MutablePage::concurrent_sweeping_state(page),
                ConcurrentSweepingState::PendingIteration
            ));
            MutablePage::set_concurrent_sweeping_state(page, ConcurrentSweepingState::InProgress);
            let mut record_visitor = PromotedPageRecordMigratedSlotVisitor::new(page);
            let is_large_page = BasePage::is_large(page as *const BasePage);
            if is_large_page {
                rt::dcheck!(matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::LO_SPACE));
                PromotedPageRecordMigratedSlotVisitor::process(
                    &raw mut record_visitor,
                    LargePage::get_object(sbx_cast_ptr::<LargePage, MutablePage, CastTraitsLargePage>(page)),
                );
                MutablePage::release_slot_set(page, RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
            } else {
                rt::dcheck!(matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::OLD_SPACE));
                rt::dcheck!(!BasePage::is_evacuation_candidate(page as *const BasePage));
                let zapping_mode = should_zap_dead_objects_on_page();
                let mut dead_start = BasePage::area_start(page as *const BasePage);
                let mut range =
                    LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::new(page as *const NormalPage);
                let mut begin = LiveObjectRange::begin(&raw mut range);
                let end = LiveObjectRange::end(&raw mut range);
                while LiveObjectRangeIterator::ne(&raw const begin, end) {
                    let pair { first: object, second: mut size } = LiveObjectRangeIterator::deref(&raw mut begin);
                    PromotedPageRecordMigratedSlotVisitor::process(&raw mut record_visitor, object);
                    if !matches!(zapping_mode, ZappingMode::None) {
                        let dead_end = object.address();
                        zap_dead_objects_in_range((*(*this).sweeper).heap, dead_start, dead_end, zapping_mode);
                        dead_start = dead_end.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut size) as usize);
                    }
                    LiveObjectRangeIterator::inc(&raw mut begin);
                }
                if !matches!(zapping_mode, ZappingMode::None) {
                    zap_dead_objects_in_range(
                        (*(*this).sweeper).heap,
                        dead_start,
                        BasePage::area_end(page as *const BasePage),
                        zapping_mode,
                    );
                }
            }
            MutablePage::clear_liveness(page);
            Sweeper::notify_promoted_page_iteration_finished((*this).sweeper, page);
            rt::dcheck!(MutablePage::sweeping_done(page));
        }
    }
}

impl Sweeper {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).marking_state = Heap::non_atomic_marking_state((*this).heap);
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).cv_page_swept);
        rt::construct_array(
            &raw mut (*this).swept_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>,
            rt::len(&raw const (*this).swept_list),
            |e_1| *e_1 = vector::<*mut NormalPage, allocator<*mut NormalPage>>::new(),
        );
        rt::construct_array(
            &raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>,
            rt::len(&raw const (*this).sweeping_list),
            |e_2| *e_2 = vector::<*mut NormalPage, allocator<*mut NormalPage>>::new(),
        );
        (*this).has_sweeping_work = [
            AtomicBool::from_value(false),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
        ];
        (*this).has_swept_pages = [
            AtomicBool::from_value(false),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
            AtomicBool::new_bool(),
        ];
        (*this).sweeping_list_for_promoted_page_iteration = vector::new();
        (*this).main_thread_local_sweeper = LocalSweeper::new(this);
        SweeperSweepingState::construct(&raw mut (*this).major_sweeping_state, this);
        SweeperSweepingState::construct(&raw mut (*this).minor_sweeping_state, this);
        (*this).promoted_pages_for_iteration_count = 0;
        (*this).iterated_promoted_pages_count = atomic::from_value(0);
        Mutex::construct(&raw mut (*this).promoted_pages_iteration_notification_mutex);
        ConditionVariable::construct(&raw mut (*this).promoted_pages_iteration_notification_variable);
        (*this).promoted_page_iteration_in_progress = AtomicBool::from_value(false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).promoted_pages_iteration_notification_variable);
        Mutex::destroy(&raw mut (*this).promoted_pages_iteration_notification_mutex);
        SweeperSweepingState::destroy(&raw mut (*this).minor_sweeping_state);
        SweeperSweepingState::destroy(&raw mut (*this).major_sweeping_state);
        vector::destroy(&raw mut (*this).sweeping_list_for_promoted_page_iteration);
        rt::destroy_array(
            &raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>,
            rt::len(&raw const (*this).sweeping_list),
        );
        rt::destroy_array(
            &raw mut (*this).swept_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>,
            rt::len(&raw const (*this).swept_list),
        );
        ConditionVariable::destroy(&raw mut (*this).cv_page_swept);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

rt::forward!(Sweeper as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl Sweeper {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn tear_down(this: *mut Self) {
        SweeperSweepingState::stop_concurrent_sweeping(&raw mut (*this).minor_sweeping_state);
        SweeperSweepingState::stop_concurrent_sweeping(&raw mut (*this).major_sweeping_state);
    }

    pub unsafe fn initialize_major_sweeping(this: *mut Self) {
        SweeperSweepingState::initialize_sweeping(&raw mut (*this).major_sweeping_state);
    }

    pub unsafe fn initialize_minor_sweeping(this: *mut Self) {
        SweeperSweepingState::initialize_sweeping(&raw mut (*this).minor_sweeping_state);
    }
}

#[inline(always)]
pub unsafe fn compare_pages_for_sweeping_order(a: *const NormalPage, b: *const NormalPage) -> bool {
    // Prioritize pages that can be allocated on.
    if BasePage::never_allocate_on_chunk(a as *const BasePage)
        != BasePage::never_allocate_on_chunk(b as *const BasePage)
    {
        return BasePage::never_allocate_on_chunk(a as *const BasePage);
    }
    // We sort in descending order of live bytes, i.e., ascending order of
    // free bytes, because get_sweeping_page_safe returns pages in reverse order.
    // This works automatically for black allocated pages, since we set live bytes
    // for them to the area size.
    MutablePage::live_bytes(a as *const MutablePage) > MutablePage::live_bytes(b as *const MutablePage)
}

impl Sweeper {
    /// After calling this function sweeping is considered to be in progress
    /// and the main thread can sweep lazily, but the background sweeper tasks
    /// are not running yet.
    pub unsafe fn start_major_sweeping(this: *mut Self) {
        rt::dcheck!(matches!(
            GCTracer::get_current_collector(Heap::tracer((*this).heap)),
            GarbageCollector::MARK_COMPACTOR
        ));
        rt::dcheck!(!Self::minor_sweeping_in_progress(this));
        SweeperSweepingState::start_sweeping(&raw mut (*this).major_sweeping_state);
        Self::for_all_sweeping_spaces(this, move |space: AllocationSpace| {
            // Sorting is done in order to make compaction more efficient: by sweeping
            // pages with the most free bytes first, we make it more likely that when
            // evacuating a page, already swept pages will have enough free bytes to
            // hold the objects to move (and therefore, we won't need to wait for more
            // pages to be swept in order to move those objects).
            let space_index = Self::get_sweep_space_index(space);
            // DCHECK_IMPLIES(space == NEW_SPACE, sweeping_list[space_index].empty());
            sort_with_comp::<
                _,
                Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
                *mut *mut NormalPage,
                _,
                _,
                __unwrap_iter_impl<__wrap_iter<*mut *mut NormalPage>>,
            >(
                vector::begin_mut(
                    (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                        .offset(space_index as isize),
                ),
                vector::end_mut(
                    (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                        .offset(space_index as isize),
                ),
                Some(compare_pages_for_sweeping_order),
            );
        });
    }

    pub unsafe fn start_minor_sweeping(this: *mut Self) {
        rt::dcheck!(matches!(
            GCTracer::get_current_collector(Heap::tracer((*this).heap)),
            GarbageCollector::MINOR_MARK_SWEEPER
        ));
        SweeperSweepingState::start_sweeping(&raw mut (*this).minor_sweeping_state);
        let new_space_index = Self::get_sweep_space_index(NEW_SPACE);
        sort_with_comp::<
            _,
            Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
            *mut *mut NormalPage,
            _,
            _,
            __unwrap_iter_impl<__wrap_iter<*mut *mut NormalPage>>,
        >(
            vector::begin_mut(
                (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                    .offset(new_space_index as isize),
            ),
            vector::end_mut(
                (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                    .offset(new_space_index as isize),
            ),
            Some(compare_pages_for_sweeping_order),
        );
    }
}

pub unsafe fn should_update_remembered_sets(heap: *mut Heap) -> bool {
    rt::dcheck!(0 == LargeObjectSpace::size(Heap::new_lo_space(heap) as *const LargeObjectSpace));
    if FlagValues::STICKY_MARK_BITS.to_value() {
        // TODO(333906585): Update OLD_TO_SHARED remembered set for promoted
        // objects.
        return false;
    }
    if BaseSpace::size(Heap::new_space(heap) as *const BaseSpace) > 0 {
        // Keep track of OLD_TO_NEW slots
        return true;
    }
    // TODO(v8:12612): OLD_TO_SHARED is not really needed on the main isolate and
    // this condition should only apply to client isolates.
    if Isolate::has_shared_space(Heap::isolate(heap)) {
        // Keep track of OLD_TO_SHARED slots
        return true;
    }
    false
}

impl Sweeper {
    pub unsafe fn start_major_sweeper_tasks(this: *mut Self) {
        // DCHECK_IMPLIES(v8_flags.minor_ms, GarbageCollector::MARK_COMPACTOR ==
        //     heap->tracer()->get_current_collector());
        rt::dcheck!(!Self::minor_sweeping_in_progress(this));
        // DCHECK(!promoted_page_iteration_in_progress);
        rt::dcheck!(0 == (*this).promoted_pages_for_iteration_count);
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::start_concurrent_sweeping(
            &raw mut (*this).major_sweeping_state,
        );
    }
}

pub unsafe fn zap_dead_objects_on_page(heap: *mut Heap, p: *mut NormalPage) {
    let zapping_mode = should_zap_dead_objects_on_page();
    if matches!(zapping_mode, ZappingMode::None) {
        return;
    }
    let mut dead_start = BasePage::area_start(p as *const BasePage);
    // Iterate over the page using the live objects.
    let mut range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p);
    let mut begin = LiveObjectRange::begin(&raw mut range);
    let end = LiveObjectRange::end(&raw mut range);
    while LiveObjectRangeIterator::ne(&raw const begin, end) {
        let pair { first: object, second: mut size } = LiveObjectRangeIterator::deref(&raw mut begin);
        let dead_end = object.address();
        zap_dead_objects_in_range(heap, dead_start, dead_end, zapping_mode);
        dead_start = dead_end.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut size) as usize);
        LiveObjectRangeIterator::inc(&raw mut begin);
    }
    zap_dead_objects_in_range(heap, dead_start, BasePage::area_end(p as *const BasePage), zapping_mode);
}

pub unsafe fn clear_promoted_pages(heap: *mut Heap, pages: *mut vector<*mut MutablePage, allocator<*mut MutablePage>>) {
    // DCHECK(v8_flags.minor_ms);
    for page in rt::values(vector::begin_mut(pages).__i, vector::end_mut(pages).__i) {
        rt::dcheck!(!MutablePage::sweeping_done(page));
        rt::dcheck!(matches!(MutablePage::concurrent_sweeping_state(page), ConcurrentSweepingState::PendingIteration));
        if !BasePage::is_large(page as *const BasePage) {
            zap_dead_objects_on_page(heap, page as *mut NormalPage);
        }
        MutablePage::clear_liveness(page);
        MutablePage::set_concurrent_sweeping_state(page, ConcurrentSweepingState::Done);
    }
}

impl Sweeper {
    pub unsafe fn start_minor_sweeper_tasks(this: *mut Self) {
        // DCHECK(v8_flags.minor_ms);
        rt::dcheck!(matches!(
            GCTracer::get_current_collector(Heap::tracer((*this).heap)),
            GarbageCollector::MINOR_MARK_SWEEPER
        ));
        // DCHECK(!promoted_page_iteration_in_progress);
        rt::scoped!(
            vector<*mut MutablePage, allocator<*mut MutablePage>>,
            promoted_pages_for_clearing = vector::<*mut MutablePage, allocator<*mut MutablePage>>::new()
        );
        if (*this).promoted_pages_for_iteration_count > 0 {
            if should_update_remembered_sets((*this).heap) {
                __atomic_base::store(
                    &raw mut (*this).promoted_page_iteration_in_progress.base,
                    true,
                    MEMORY_ORDER_RELEASE,
                );
            } else {
                vector::swap(
                    &raw mut promoted_pages_for_clearing,
                    &raw mut (*this).sweeping_list_for_promoted_page_iteration,
                );
                // DCHECK(sweeping_list_for_promoted_page_iteration.empty());
                (*this).promoted_pages_for_iteration_count = 0;
            }
        }
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::start_concurrent_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        clear_promoted_pages((*this).heap, &mut rt::scoped(vector::new_copy(&raw const promoted_pages_for_clearing)).0);
    }

    pub unsafe fn get_swept_page_safe(this: *mut Self, space: *mut PagedSpaceBase) -> *mut NormalPage {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let list = (&raw mut (*this).swept_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
            .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize);
        let mut page: *mut NormalPage = ptr::null_mut();
        if !vector::empty(list) {
            page = *vector::back_mut(list);
            vector::pop_back(list);
        }
        if vector::empty(list) {
            __atomic_base::store(
                (&raw mut (*this).has_swept_pages as *mut AtomicBool)
                    .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize)
                    as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        page
    }

    pub unsafe fn get_all_swept_pages_safe(
        ret: *mut vector<*mut NormalPage, allocator<*mut NormalPage>>,
        this: *mut Self,
        space: *mut PagedSpaceBase,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        *ret = vector::new();
        let _list = rt::guard(ret);
        vector::swap(
            ret,
            (&raw mut (*this).swept_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize),
        );
        __atomic_base::store(
            (&raw mut (*this).has_swept_pages as *mut AtomicBool)
                .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize)
                as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            false,
            MEMORY_ORDER_RELEASE,
        );
        core::mem::forget(_list);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Finishes all major sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_major_jobs(this: *mut Self) {
        if !Self::major_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::is_main_thread((*this).heap);
            rt::dcheck!(
                !!is_main_thread
                    || Heap::is_main_thread(Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(
                        (*this).heap
                    ))))
            );
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                if is_main_thread { ScopeId::MC_SWEEP } else { ScopeId::MC_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            Self::for_all_sweeping_spaces(this, move |space: AllocationSpace| {
                if matches!(space, AllocationSpace::NEW_SPACE) {
                    return;
                }
                LocalSweeper::parallel_sweep_space(
                    &raw mut (*this).main_thread_local_sweeper,
                    space,
                    SweepingMode::LazyOrConcurrent,
                    is_main_thread,
                    u32::MAX,
                );
            });
        }
        // Join all concurrent tasks.
        SweeperSweepingState::join_sweeping(&raw mut (*this).major_sweeping_state);
        // All jobs are done but we still remain in sweeping state here.
        rt::dcheck!(Self::major_sweeping_in_progress(this));
        Self::for_all_sweeping_spaces(this, move |space: AllocationSpace| {
            if matches!(space, AllocationSpace::NEW_SPACE) {
                return;
            }
            check!(
                vector::empty(
                    (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                        .offset(Self::get_sweep_space_index(space) as isize)
                ),
                c"sweeping_list_[GetSweepSpaceIndex(space)].empty()"
            );
            rt::dcheck!(Self::is_sweeping_done_for_space(this, space));
        });
    }

    /// Finishes all major sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn ensure_major_completed(this: *mut Self) {
        rt::dcheck!(Heap::is_main_thread((*this).heap));
        // If sweeping is not completed or not running at all, we try to complete it
        // here.

        if Self::minor_sweeping_in_progress(this) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MINOR_MS_COMPLETE_SWEEPING,
                ThreadKind::Main,
            ));
            // TODO(40096225): When finalizing sweeping for a starting a new major GC,
            // OLD_TO_NEW is no longer needed. If this is the main isolate, we could
            // cancel promoted page iteration instead of finishing it.
            Self::ensure_minor_completed(this);
        }
        if Self::major_sweeping_in_progress(this) {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_COMPLETE_SWEEPING,
                ThreadKind::Main,
            ));
            // Discard all pooled pages on memory-reducing GCs.
            if <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::should_reduce_memory(
                &raw const (*this).major_sweeping_state,
            ) {
                MemoryAllocator::release_pooled_chunks_immediately(Heap::memory_allocator_mut((*this).heap));
            }
            Self::finish_major_jobs(this);
            SweeperSweepingState::finish_sweeping(&raw mut (*this).major_sweeping_state);
            // Sweeping should not add pages to the pool.
            rt::dcheck!(
                !<SweeperSweepingState<{ SweepingScope::Major as i32 }>>::should_reduce_memory(
                    &raw const (*this).major_sweeping_state
                ) || MemoryAllocator::get_pooled_chunks_count(Heap::memory_allocator_mut((*this).heap)) == 0
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Finishes all minor sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_minor_jobs(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::is_main_thread((*this).heap);
            rt::dcheck!(
                !!is_main_thread
                    || Heap::is_main_thread(Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(
                        (*this).heap
                    ))))
            );
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                if is_main_thread { ScopeId::MINOR_MS_SWEEP } else { ScopeId::MINOR_MS_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            LocalSweeper::parallel_sweep_space(
                &raw mut (*this).main_thread_local_sweeper,
                NEW_SPACE,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
                u32::MAX,
            );
            // Array buffer sweeper may have grabbed a page for iteration to contribute.
            // Wait until it has finished iterating.
            LocalSweeper::contribute_and_wait_for_promoted_pages_iteration(&raw mut (*this).main_thread_local_sweeper);
        }
        // Join all concurrent tasks.
        SweeperSweepingState::join_sweeping(&raw mut (*this).minor_sweeping_state);
        // All jobs are done but we still remain in sweeping state here.
        rt::dcheck!(Self::minor_sweeping_in_progress(this));
        check!(
            vector::empty(
                (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                    .offset(Self::get_sweep_space_index(NEW_SPACE) as isize)
            ),
            c"sweeping_list_[GetSweepSpaceIndex(kNewSpace)].empty()"
        );
        rt::dcheck!(Self::is_sweeping_done_for_space(this, NEW_SPACE));
        rt::dcheck!(
            (*this).promoted_pages_for_iteration_count
                == __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).iterated_promoted_pages_count.base.base
                )
        );
        check!(
            vector::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration),
            c"sweeping_list_for_promoted_page_iteration_.empty()"
        );
    }

    /// Finishes all minor sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn ensure_minor_completed(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        // DCHECK(!minor_sweeping_state.should_reduce_memory());
        Self::finish_minor_jobs(this);
        SweeperSweepingState::finish_sweeping(&raw mut (*this).minor_sweeping_state);
        (*this).promoted_pages_for_iteration_count = 0;
        atomic::assign(&raw mut (*this).iterated_promoted_pages_count, 0);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn are_minor_sweeper_tasks_running(this: *const Self) -> bool {
        SweeperSweepingState::has_active_job(&raw const (*this).minor_sweeping_state)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn are_major_sweeper_tasks_running(this: *const Self) -> bool {
        SweeperSweepingState::has_active_job(&raw const (*this).major_sweeping_state)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn using_major_sweeper_tasks(this: *const Self) -> bool {
        SweeperSweepingState::has_valid_job(&raw const (*this).major_sweeping_state)
    }

    /// Helper function for raw_sweep. Depending on the FreeListRebuildingMode and
    /// FreeSpaceTreatmentMode this function may add the free memory to a free
    /// list, make the memory iterable, clear it, and return the free memory to
    /// the operating system.
    #[inline(always)]
    pub unsafe fn free_and_process_freed_memory(
        this: *mut Self,
        free_start: usize,
        free_end: usize,
        page: *mut NormalPage,
        space: *mut Space,
        free_space_treatment_mode: FreeSpaceTreatmentMode,
        should_reduce_memory: bool,
    ) -> usize {
        check_gt_3!(free_end, free_start, c"free_end > free_start");
        let size = free_end.wrapping_sub(free_start);
        if matches!(free_space_treatment_mode, FreeSpaceTreatmentMode::ZapFreeSpace) {
            rt::object!(
                memory_modification_scope =
                    CodePageMemoryModificationScopeForDebugging::construct(page as *mut BasePage)
            );
            atomic_zap_block(free_start, size);
        }
        let freed_bytes = PagedSpaceBase::free_during_sweep(space as *mut PagedSpaceBase, free_start, size);
        if should_reduce_memory {
            Self::zero_or_discard_unused_memory(this, page, free_start, size);
        }
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // Clear the bitmap, since fillers or slack may still be marked from black
            // allocation.
            MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
                MutablePage::marking_bitmap_mut(page as *mut MutablePage),
                MarkingBitmap::address_to_index(free_start),
                MarkingBitmap::address_to_index(free_end),
            );
        }
        freed_bytes
    }

    pub unsafe fn compute_discard_memory_area(start: usize, end: usize) -> optional<AddressRegion> {
        let page_size = MemoryAllocator::get_commit_page_size() as usize;
        let discard_start = round_up_usize(start, page_size as isize);
        let discard_end = round_down_usize(end, page_size as isize);
        if discard_start < discard_end {
            optional::from_value(AddressRegion::with_address(discard_start, discard_end.wrapping_sub(discard_start)))
        } else {
            optional::<AddressRegion>::new()
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn zero_or_discard_unused_memory(this: *mut Self, page: *mut NormalPage, addr: usize, size: usize) {
        if size < size_of::<FreeSpace>() {
            return;
        }
        let unused_start = addr.wrapping_add(size_of::<FreeSpace>());
        rt::dcheck!(BasePage::contains_limit(page as *const BasePage, unused_start));
        let unused_end = addr.wrapping_add(size);
        rt::dcheck!(BasePage::contains_limit(page as *const BasePage, unused_end));
        rt::scoped!(OptionalRwxMemoryWriteScope, scope = OptionalRwxMemoryWriteScope::new());
        if BasePage::is_executable(page as *const BasePage) {
            OptionalRwxMemoryWriteScope::emplace_i8(&raw mut scope, rt::literal(b"For zeroing unused memory.\0"));
        }
        let discard_area = Self::compute_discard_memory_area(unused_start, unused_end);
        let discard_empty_pages = true;
        if discard_empty_pages && optional::to_bool_2(&raw const discard_area) {
            let page_allocator = MemoryAllocator::page_allocator(
                Heap::memory_allocator_mut((*this).heap),
                BasePage::owner_identity(page as *const BasePage),
            );
            check!(PageAllocator::dyn_discard_system_pages(page_allocator, (*optional::arrow(&raw const discard_area)).begin() as *mut rt::c_void, (*optional::arrow(&raw const discard_area)).size()), c"page_allocator->DiscardSystemPages( reinterpret_cast<void*>(discard_area->begin()), discard_area->size())");
            if V8_FLAGS.zero_unused_memory.to_value() {
                // Now zero unused memory right before and after the discarded OS pages to
                // help with OS page compression.
                rt::memset(
                    unused_start as *mut rt::c_void,
                    0i32,
                    (*optional::arrow(&raw const discard_area)).begin().wrapping_sub(unused_start),
                );
                rt::memset(
                    (*optional::arrow(&raw const discard_area)).end() as *mut rt::c_void,
                    0i32,
                    unused_end.wrapping_sub((*optional::arrow(&raw const discard_area)).end()),
                );
            }
        } else if V8_FLAGS.zero_unused_memory.to_value() {
            // Unused memory does not span a full OS page. Simply clear all of the
            // unused memory. This helps with OS page compression.
            rt::memset(unused_start as *mut rt::c_void, 0i32, unused_end.wrapping_sub(unused_start));
        }
    }

    /// Helper function for raw_sweep. Handle remembered set entries in the freed
    /// memory which require clearing.
    #[inline(always)]
    pub unsafe fn cleanup_remembered_set_entries_for_freed_memory(
        this: *mut Self,
        free_start: usize,
        free_end: usize,
        page: *mut NormalPage,
        record_free_ranges: bool,
        free_ranges_map: *mut MapU32U32,
        sweeping_mode: SweepingMode,
    ) {
        rt::dcheck!(free_start <= free_end);
        if matches!(sweeping_mode, SweepingMode::EagerDuringGC) {
            // New space and in consequence the old-to-new remembered set is always
            // empty after a full GC, so we do not need to remove from it after the full
            // GC. However, we wouldn't even be allowed to do that, since the main
            // thread then owns the old-to-new remembered set. Removing from it from a
            // sweeper thread would race with the main thread.
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            // While we only add old-to-old slots on live objects, we can still end up
            // with old-to-old slots in free memory with e.g. right-trimming of objects.
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::remove_range(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            // DCHECK_NULL(page->slot_set<OLD_TO_OLD>());
            // DCHECK_NULL(page->slot_set<TRUSTED_TO_TRUSTED>());
        }
        // Old-to-shared isn't reset after a full GC, so needs to be cleaned both
        // during and after a full GC.
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
            page as *mut MutablePage,
            free_start,
            free_end,
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::remove_range(
            page as *mut MutablePage,
            free_start,
            free_end,
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        if record_free_ranges {
            let chunk = BasePage::chunk_mut(page as *mut BasePage);
            MapU32U32::insert_pair_pair_move::<TreeNodeU32U32, ()>(
                free_ranges_map,
                &mut pair::with_u1(
                    MemoryChunk::offset(chunk, free_start) as u32,
                    MemoryChunk::offset(chunk, free_end) as u32,
                ),
            );
        }
    }

    /// Helper function for raw_sweep. Clears invalid typed slots in the given free
    /// ranges.
    pub unsafe fn cleanup_typed_slots_in_free_memory(
        this: *mut Self,
        page: *mut NormalPage,
        free_ranges_map: *const MapU32U32,
        sweeping_mode: SweepingMode,
    ) {
        // No support for typed trusted-to-shared-trusted pointers.
        // DCHECK_NULL(page->typed_slot_set<TRUSTED_TO_SHARED_TRUSTED>());
        if matches!(sweeping_mode, SweepingMode::EagerDuringGC) {
            NormalPage::clear_typed_slots_in_free_memory::<{ RememberedSetType::OLD_TO_NEW as u32 }>(
                page,
                free_ranges_map,
            );
            // Typed old-to-old slot sets are only ever recorded in live code objects.
            // Also code objects are never right-trimmed, so there cannot be any slots
            // in a free range.
            NormalPage::clear_typed_slots_in_free_memory::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(
                page,
                free_ranges_map,
            );
            return;
        }
        rt::dcheck!(matches!(sweeping_mode, SweepingMode::LazyOrConcurrent));
        // After a full GC there are no old-to-new typed slots. The main thread
        // could create new slots but not in a free range.
        // DCHECK_NULL(page->typed_slot_set<OLD_TO_OLD>());
        NormalPage::clear_typed_slots_in_free_memory::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(
            page,
            free_ranges_map,
        );
    }

    /// Helper function for raw_sweep. Clears the mark bits and ensures consistency
    /// of live bytes.
    pub unsafe fn clear_mark_bits_and_handle_liveness_statistics(
        this: *mut Self,
        page: *mut NormalPage,
        live_bytes: usize,
    ) {
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            MarkingBitmap::clear_non_atomic(MutablePage::marking_bitmap_mut(page as *mut MutablePage));
        }
        // Keep the old live bytes counter of the page until refill_free_list, where
        // the space size is refined.
        // The allocated_bytes() counter is precisely the total size of objects.
        rt::dcheck!(live_bytes == BasePage::allocated_bytes(page as *const BasePage));
    }

    pub unsafe fn raw_sweep(
        this: *mut Self,
        mut p: *mut NormalPage,
        mut free_space_treatment_mode: FreeSpaceTreatmentMode,
        mut sweeping_mode: SweepingMode,
        mut should_reduce_memory: bool,
        mut is_main_thread: bool,
    ) {
        rt::dcheck!(!p.is_null());
        let mut space = MutablePage::owner(p as *const MutablePage);
        rt::dcheck!(!space.is_null());
        // DCHECK(space->identity() == OLD_SPACE || space->identity() == CODE_SPACE || space->identity() ==
        //     SHARED_SPACE || space->identity() == TRUSTED_SPACE || space->identity() == SHARED_TRUSTED_SPACE ||
        //     (space->identity() == NEW_SPACE && v8_flags.minor_ms));
        rt::dcheck!(!BasePage::is_evacuation_candidate(p as *const BasePage));
        rt::dcheck!(!MutablePage::sweeping_done(p as *const MutablePage));
        rt::dcheck!(!BasePage::is_black_allocated(p as *const BasePage));
        rt::dcheck!(
            !matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || !IncrementalMarking::is_minor_marking(Heap::incremental_marking((*this).heap))
        );
        rt::dcheck!(
            !!matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || !IncrementalMarking::is_major_marking(Heap::incremental_marking((*this).heap))
        );
        // Phase 1: Prepare the page for sweeping.

        let mut active_system_pages_after_sweeping = optional::<ActiveSystemPages>::new();
        if should_reduce_memory {
            // Only decrement counter when we discard unused system pages.
            optional::assign_value(&raw mut active_system_pages_after_sweeping, ActiveSystemPages::new());
            ActiveSystemPages::init(
                optional::arrow_mut_2(&raw mut active_system_pages_after_sweeping),
                size_of::<MemoryChunk>(),
                MemoryAllocator::get_commit_page_size_bits() as usize,
                NormalPage::PAGE_SIZE as usize,
            );
        }
        // Phase 2: Free the non-live memory and clean-up the regular remembered set
        // entires.

        // Liveness and freeing statistics.
        let mut live_bytes: usize = 0;
        // Promoted pages have no interesting remebered sets yet.
        let mut record_free_ranges =
            !MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(p as *mut MutablePage).is_null()
                || !MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>(p as *mut MutablePage)
                    .is_null()
                || !MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(p as *mut MutablePage)
                    .is_null();
        // The free ranges map is used for filtering typed slots.
        rt::object!(free_ranges_map = MapU32U32::construct());
        // Iterate over the page using the live objects and free the memory before
        // the given live object.
        let mut free_start = BasePage::area_start(p as *const BasePage);
        let sweep_live_objects = RawSweepClosure {
            is_main_thread: &raw mut is_main_thread,
            free_start: &raw mut free_start,
            this_: this,
            p: &raw mut p,
            space: &raw mut space,
            free_space_treatment_mode: &raw mut free_space_treatment_mode,
            should_reduce_memory: &raw mut should_reduce_memory,
            record_free_ranges: &raw mut record_free_ranges,
            free_ranges_map,
            sweeping_mode: &raw mut sweeping_mode,
            live_bytes: &raw mut live_bytes,
            active_system_pages_after_sweeping: &raw mut active_system_pages_after_sweeping,
        };
        if (is_main_thread || matches!(sweeping_mode, SweepingMode::EagerDuringGC))
            && !BasePage::is_writable_shared(p as *const BasePage)
        {
            RawSweepClosure::call(
                &raw const sweep_live_objects,
                LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p),
            );
        } else {
            RawSweepClosure::call(
                &raw const sweep_live_objects,
                LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::new(p),
            );
        }
        // If there is free memory after the last live object also free that.
        let free_end = BasePage::area_end(p as *const BasePage);
        if free_end != free_start {
            Self::free_and_process_freed_memory(
                this,
                free_start,
                free_end,
                p,
                space,
                free_space_treatment_mode,
                should_reduce_memory,
            );
            Self::cleanup_remembered_set_entries_for_freed_memory(
                this,
                free_start,
                free_end,
                p,
                record_free_ranges,
                free_ranges_map,
                sweeping_mode,
            );
        }
        // Phase 3: Post process the page.
        MutablePage::release_slot_set(p as *mut MutablePage, RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        Self::cleanup_typed_slots_in_free_memory(this, p, free_ranges_map, sweeping_mode);
        Self::clear_mark_bits_and_handle_liveness_statistics(this, p, live_bytes);
        if active_system_pages_after_sweeping.to_bool() {
            // Decrement accounted memory for discarded memory.
            let paged_space = MutablePage::owner(p as *const MutablePage) as *mut PagedSpaceBase;
            PagedSpaceBase::reduce_active_system_pages(
                paged_space,
                p,
                *optional::deref_mut(&raw mut active_system_pages_after_sweeping),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawSweepClosure {
    pub is_main_thread: *mut bool,
    pub free_start: *mut usize,
    pub this_: *mut Sweeper,
    pub p: *mut *mut NormalPage,
    pub space: *mut *mut Space,
    pub free_space_treatment_mode: *mut FreeSpaceTreatmentMode,
    pub should_reduce_memory: *mut bool,
    pub record_free_ranges: *mut bool,
    pub free_ranges_map: *mut MapU32U32,
    pub sweeping_mode: *mut SweepingMode,
    pub live_bytes: *mut usize,
    pub active_system_pages_after_sweeping: *mut optional<ActiveSystemPages>,
}

impl RawSweepClosure {
    #[inline]
    pub unsafe fn call<const N: u8>(this: *const Self, mut live_objects: LiveObjectRange<N>)
    where
        LiveObjectRangeIterator<N>: ReadMapAndSize,
    {
        let mut begin = LiveObjectRange::<N>::begin(&raw mut live_objects);
        let end = LiveObjectRange::end(&raw mut live_objects);
        while LiveObjectRangeIterator::ne(&raw const begin, end) {
            let pair { first: object, second: mut size } = LiveObjectRangeIterator::deref(&raw mut begin);
            synchronization_point_test_only!(
                (if *(*this).is_main_thread {
                    string_view::of(c"SweeperPerItemMainThread")
                } else {
                    string_view::of(c"SweeperPerItemBgThread")
                })
            );
            // DCHECK(marking_state->IsMarked(object));
            let free_end = object.address();
            if free_end != *(*this).free_start {
                Sweeper::free_and_process_freed_memory(
                    (*this).this_,
                    *(*this).free_start,
                    free_end,
                    *(*this).p,
                    *(*this).space,
                    *(*this).free_space_treatment_mode,
                    *(*this).should_reduce_memory,
                );
                Sweeper::cleanup_remembered_set_entries_for_freed_memory(
                    (*this).this_,
                    *(*this).free_start,
                    free_end,
                    *(*this).p,
                    *(*this).record_free_ranges,
                    (*this).free_ranges_map,
                    *(*this).sweeping_mode,
                );
            }
            *(*this).live_bytes =
                (*(*this).live_bytes).wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut size) as usize);
            *(*this).free_start = free_end.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut size) as usize);
            if (*(*this).active_system_pages_after_sweeping).to_bool() {
                let chunk = BasePage::chunk_mut(*(*this).p as *mut BasePage);
                ActiveSystemPages::add(
                    optional::arrow_mut_2((*this).active_system_pages_after_sweeping),
                    MemoryChunk::offset(chunk, free_end),
                    MemoryChunk::offset(chunk, *(*this).free_start),
                    MemoryAllocator::get_commit_page_size_bits() as usize,
                );
            }
            LiveObjectRangeIterator::<N>::inc(&raw mut begin);
        }
    }
}

impl Sweeper {
    pub unsafe fn is_iterating_promoted_pages(this: *const Self) -> bool {
        __atomic_base::load(&raw const (*this).promoted_page_iteration_in_progress.base, MEMORY_ORDER_ACQUIRE)
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration(this: *mut Self) {
        LocalSweeper::contribute_and_wait_for_promoted_pages_iteration(&raw mut (*this).main_thread_local_sweeper);
    }

    pub unsafe fn notify_promoted_page_iteration_finished(this: *mut Self, chunk: *mut MutablePage) {
        if AtomicBaseTrue::<usize>::inc(&raw mut (*this).iterated_promoted_pages_count.base)
            == (*this).promoted_pages_for_iteration_count
        {
            Self::notify_promoted_pages_iteration_finished(this);
        }
        MutablePage::set_concurrent_sweeping_state(chunk, ConcurrentSweepingState::Done);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        ConditionVariable::notify_all(&raw mut (*this).cv_page_swept);
    }

    pub unsafe fn notify_promoted_pages_iteration_finished(this: *mut Self) {
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                &raw const (*this).iterated_promoted_pages_count.base.base
            ) == (*this).promoted_pages_for_iteration_count
        );
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).promoted_pages_iteration_notification_mutex));
        __atomic_base::store(&raw mut (*this).promoted_page_iteration_in_progress.base, false, MEMORY_ORDER_RELEASE);
        ConditionVariable::notify_all(&raw mut (*this).promoted_pages_iteration_notification_variable);
    }

    pub unsafe fn concurrent_minor_sweeping_page_count(this: *mut Self) -> usize {
        rt::dcheck!(Self::minor_sweeping_in_progress(this));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        vector::size(&raw const (*this).sweeping_list_for_promoted_page_iteration).wrapping_add(vector::size(
            (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                .offset(Self::get_sweep_space_index(AllocationSpace::NEW_SPACE) as isize),
        ))
    }

    pub unsafe fn concurrent_major_sweeping_page_count(this: *mut Self) -> usize {
        rt::dcheck!(Self::major_sweeping_in_progress(this));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut count: usize = 0;
        for i in 0..Self::NUMBER_OF_SWEEPING_SPACES {
            if i == Self::get_sweep_space_index(AllocationSpace::NEW_SPACE) {
                continue;
            }
            count = count.wrapping_add(vector::size(
                (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                    .offset(i as isize),
            ));
        }
        count
    }

    /// Returns true if any swept pages can be allocated on.
    // DCHECK_IMPLIES(identity == NEW_SPACE, heap->is_main_thread());
    pub unsafe fn parallel_sweep_space(
        this: *mut Self,
        identity: AllocationSpace,
        sweeping_mode: SweepingMode,
        is_main_thread: bool,
        max_pages: u32,
    ) -> bool {
        LocalSweeper::parallel_sweep_space(
            &raw mut (*this).main_thread_local_sweeper,
            identity,
            sweeping_mode,
            is_main_thread,
            max_pages,
        )
    }

    pub unsafe fn ensure_page_is_swept(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(Heap::is_main_thread((*this).heap));
        let concurrent_sweeping_state = MutablePage::concurrent_sweeping_state(page as *mut MutablePage);
        rt::dcheck!(
            !!Self::sweeping_in_progress(this) || matches!(concurrent_sweeping_state, ConcurrentSweepingState::Done)
        );
        if matches!(concurrent_sweeping_state, ConcurrentSweepingState::Done) {
            rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
            return;
        }
        let space = BasePage::owner_identity(page as *const BasePage);
        // DCHECK(IsValidSweepingSpace(space));
        let scope_id = Self::get_tracing_scope(this, space, true);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), scope_id, ThreadKind::Main));
        if matches!(concurrent_sweeping_state, ConcurrentSweepingState::PendingSweeping)
            && Self::try_remove_sweeping_page_safe(this, space, page)
        {
            // Page was successfully removed and can now be swept.
            LocalSweeper::parallel_sweep_page(
                &raw mut (*this).main_thread_local_sweeper,
                page,
                space,
                SweepingMode::LazyOrConcurrent,
                /* is_main_thread= */ true,
            );
        } else if matches!(concurrent_sweeping_state, ConcurrentSweepingState::PendingIteration)
            && Self::try_remove_promoted_page_safe(this, page as *mut MutablePage)
        {
            // Page was successfully removed and can now be iterated.
            LocalSweeper::parallel_iterate_promoted_page(
                &raw mut (*this).main_thread_local_sweeper,
                page as *mut MutablePage,
            );
        } else {
            // Some sweeper task already took ownership of that page, wait until
            // sweeping is finished.
            Self::wait_for_page_to_be_swept(this, page);
        }
        check!(MutablePage::sweeping_done(page as *const MutablePage), c"page->SweepingDone()");
    }

    pub unsafe fn wait_for_page_to_be_swept(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(Heap::is_main_thread((*this).heap));
        rt::dcheck!(Self::sweeping_in_progress(this));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        while !MutablePage::sweeping_done(page as *const MutablePage) {
            ConditionVariable::wait(&raw mut (*this).cv_page_swept, &raw mut (*this).mutex);
        }
    }

    pub unsafe fn try_remove_sweeping_page_safe(
        this: *mut Self,
        space: AllocationSpace,
        page: *mut NormalPage,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // DCHECK(IsValidSweepingSpace(space));
        let space_index = Self::get_sweep_space_index(space);
        let sweeping_list = (&raw mut (*this).sweeping_list
            as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
            .offset(space_index as isize);
        let position =
            find_wrap_iter(vector::begin_mut(sweeping_list), vector::end_mut(sweeping_list), &raw const page);
        if eq_wrap_iter(position, vector::end_mut(sweeping_list)) {
            return false;
        }
        vector::erase_ptr(sweeping_list, __wrap_iter::from_ptr(position));
        if vector::empty(sweeping_list) {
            __atomic_base::store(
                (&raw mut (*this).has_sweeping_work as *mut AtomicBool)
                    .offset(Self::get_sweep_space_index(space) as isize)
                    as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        true
    }

    pub unsafe fn try_remove_promoted_page_safe(this: *mut Self, chunk: *mut MutablePage) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let position = find_wrap_iter(
            vector::begin_mut(&raw mut (*this).sweeping_list_for_promoted_page_iteration),
            vector::end_mut(&raw mut (*this).sweeping_list_for_promoted_page_iteration),
            &raw const chunk,
        );
        if eq_wrap_iter(position, vector::end_mut(&raw mut (*this).sweeping_list_for_promoted_page_iteration)) {
            return false;
        }
        vector::erase_ptr(&raw mut (*this).sweeping_list_for_promoted_page_iteration, __wrap_iter::from_ptr(position));
        true
    }

    pub unsafe fn add_page(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        rt::dcheck!(!matches!(space, AllocationSpace::NEW_SPACE));
        Self::add_page_impl(this, space, page);
    }

    pub unsafe fn add_new_space_page(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_SPACE));
        // DCHECK_LE(page->age_in_new_space(), v8_flags.minor_ms_max_page_age);
        let live_bytes = MutablePage::live_bytes(page as *const MutablePage);
        Heap::increment_new_space_surviving_object_size((*this).heap, live_bytes);
        Heap::increment_young_survivors_counter((*this).heap, live_bytes);
        Self::add_page_impl(this, AllocationSpace::NEW_SPACE, page);
        MutablePage::increment_age_in_new_space(page as *mut MutablePage);
    }

    pub unsafe fn add_page_impl(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        rt::dcheck!(Heap::is_main_thread((*this).heap));
        rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
        rt::dcheck!(!BasePage::is_black_allocated(page as *const BasePage));
        // DCHECK(IsValidSweepingSpace(space));
        // DCHECK_IMPLIES(v8_flags.concurrent_sweeping && (space != NEW_SPACE), !major_sweeping_state.has_valid_job());
        // DCHECK_IMPLIES(v8_flags.concurrent_sweeping, !minor_sweeping_state.has_valid_job());
        Self::prepare_to_be_swept_page(this, space, page);
        rt::dcheck!(matches!(
            MutablePage::concurrent_sweeping_state(page as *mut MutablePage),
            ConcurrentSweepingState::PendingSweeping
        ));
        vector::push_back_copy(
            (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                .offset(Self::get_sweep_space_index(space) as isize),
            page,
        );
        __atomic_base::store(
            (&raw mut (*this).has_sweeping_work as *mut AtomicBool).offset(Self::get_sweep_space_index(space) as isize)
                as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            true,
            MEMORY_ORDER_RELEASE,
        );
    }

    pub unsafe fn add_promoted_page(this: *mut Self, chunk: *mut MutablePage) {
        rt::dcheck!(Heap::is_main_thread((*this).heap));
        rt::dcheck!(
            matches!(BasePage::owner_identity(chunk as *const BasePage), AllocationSpace::OLD_SPACE)
                || matches!(BasePage::owner_identity(chunk as *const BasePage), AllocationSpace::LO_SPACE)
        );
        // DCHECK_IMPLIES(v8_flags.concurrent_sweeping, !minor_sweeping_state.has_valid_job());
        let live_bytes = MutablePage::live_bytes(chunk);
        rt::dcheck!(BasePage::area_size(chunk as *const BasePage) >= live_bytes);
        Heap::increment_promoted_objects_size((*this).heap, live_bytes);
        Heap::increment_young_survivors_counter((*this).heap, live_bytes);
        rt::dcheck!(matches!(MutablePage::concurrent_sweeping_state(chunk), ConcurrentSweepingState::Done));
        if !BasePage::is_large(chunk as *const BasePage) {
            Self::prepare_to_be_iterated_promoted_page(this, chunk as *mut NormalPage);
        } else {
            MutablePage::set_concurrent_sweeping_state(chunk, ConcurrentSweepingState::PendingIteration);
        }
        rt::dcheck!(matches!(MutablePage::concurrent_sweeping_state(chunk), ConcurrentSweepingState::PendingIteration));
        // This method is called only from the main thread while sweeping tasks have
        // not yet started, thus a mutex is not needed.
        vector::push_back_copy(&raw mut (*this).sweeping_list_for_promoted_page_iteration, chunk);
        (*this).promoted_pages_for_iteration_count = (*this).promoted_pages_for_iteration_count.wrapping_add(1);
    }

    pub unsafe fn prepare_to_be_swept_page(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::PendingSweeping);
        let paged_space: *mut PagedSpaceBase = if matches!(space, AllocationSpace::NEW_SPACE) {
            PagedNewSpace::paged_space_mut(Heap::paged_new_space((*this).heap)) as *mut PagedSpaceBase
        } else {
            Heap::paged_space((*this).heap, space as i32) as *mut PagedSpaceBase
        };
        PagedSpaceBase::increase_allocated_bytes(
            paged_space,
            MutablePage::live_bytes(page as *const MutablePage),
            page,
        );
        // Set the allocated_bytes counter to area_size and clear the wasted_memory
        // counter. The free operations during sweeping will decrease allocated_bytes
        // to actual live bytes and keep track of wasted_memory.
        MutablePage::reset_allocation_statistics(page as *mut MutablePage);
    }

    pub unsafe fn prepare_to_be_iterated_promoted_page(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(!BasePage::is_black_allocated(page as *const BasePage));
        rt::dcheck!(matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::OLD_SPACE));
        MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::PendingIteration);
        // Account the whole page as allocated since it won't be in the free list.
        // TODO(v8:12612): Consider accounting for wasted bytes when checking old gen
        // size against old gen allocation limit, and treat previously unallocated
        // memory as wasted rather than allocated.
        MutablePage::reset_allocation_statistics_for_promoted_page(page as *mut MutablePage);
        let space = MutablePage::owner(page as *const MutablePage) as *mut PagedSpace;
        PagedSpaceBase::increase_allocated_bytes(
            space as *mut PagedSpaceBase,
            BasePage::allocated_bytes(page as *const BasePage),
            page,
        );
        FreeList::increase_wasted_bytes(
            Space::free_list(space as *mut Space),
            BasePage::wasted_memory(page as *const BasePage),
        );
    }

    pub unsafe fn get_sweeping_page_safe(this: *mut Self, space: AllocationSpace) -> *mut NormalPage {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // DCHECK(IsValidSweepingSpace(space));
        let space_index = Self::get_sweep_space_index(space);
        let mut page: *mut NormalPage = ptr::null_mut();
        let sweeping_list = (&raw mut (*this).sweeping_list
            as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
            .offset(space_index as isize);
        if !vector::empty(sweeping_list) {
            page = *vector::back_mut(sweeping_list);
            vector::pop_back(sweeping_list);
        }
        if vector::empty(sweeping_list) {
            __atomic_base::store(
                (&raw mut (*this).has_sweeping_work as *mut AtomicBool)
                    .offset(Self::get_sweep_space_index(space) as isize)
                    as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        page
    }

    pub unsafe fn get_promoted_page_safe(this: *mut Self) -> *mut MutablePage {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut chunk: *mut MutablePage = ptr::null_mut();
        if !vector::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration) {
            chunk = *vector::back_mut(&raw mut (*this).sweeping_list_for_promoted_page_iteration);
            vector::pop_back(&raw mut (*this).sweeping_list_for_promoted_page_iteration);
        }
        chunk
    }

    pub unsafe fn get_tracing_scope(this: *mut Self, space: AllocationSpace, is_joining_thread: bool) -> ScopeId {
        if matches!(space, AllocationSpace::NEW_SPACE) {
            return if is_joining_thread { ScopeId::MINOR_MS_SWEEP } else { ScopeId::MINOR_MS_BACKGROUND_SWEEPING };
        }
        if is_joining_thread { ScopeId::MC_SWEEP } else { ScopeId::MC_BACKGROUND_SWEEPING }
    }

    pub unsafe fn is_sweeping_done_for_space(this: *const Self, space: AllocationSpace) -> bool {
        !__atomic_base::load(
            (&raw const (*this).has_sweeping_work as *const AtomicBool)
                .offset(Self::get_sweep_space_index(space) as isize)
                as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn add_swept_page(this: *mut Self, page: *mut NormalPage, identity: AllocationSpace) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::Done);
        vector::push_back_copy(
            (&raw mut (*this).swept_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                .offset(Self::get_sweep_space_index(identity) as isize),
            page,
        );
        __atomic_base::store(
            (&raw mut (*this).has_swept_pages as *mut AtomicBool).offset(Self::get_sweep_space_index(identity) as isize)
                as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            true,
            MEMORY_ORDER_RELEASE,
        );
        ConditionVariable::notify_all(&raw mut (*this).cv_page_swept);
    }

    // DCHECK_IMPLIES(space == NEW_SPACE, v8_flags.minor_ms);
    pub unsafe fn should_refill_freelist_for_space(this: *const Self, space: AllocationSpace) -> bool {
        __atomic_base::load(
            (&raw const (*this).has_swept_pages as *const AtomicBool)
                .offset(Self::get_sweep_space_index(space) as isize)
                as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn sweep_empty_new_space_page(this: *mut Self, page: *mut NormalPage) {
        // DCHECK(v8_flags.minor_ms);
        rt::dcheck!(NEW_SPACE == BasePage::owner_identity(page as *const BasePage));
        rt::dcheck!(0 == MutablePage::live_bytes(page as *const MutablePage));
        rt::dcheck!(MarkingBitmap::is_clean(MutablePage::marking_bitmap_mut(page as *mut MutablePage)));
        rt::dcheck!(Heap::is_main_thread((*this).heap));
        // DCHECK(heap->tracer()->is_in_atomic_pause());
        rt::dcheck!(matches!(
            MutablePage::concurrent_sweeping_state(page as *mut MutablePage),
            ConcurrentSweepingState::Done
        ));
        let paged_space: *mut PagedSpaceBase = if FlagValues::STICKY_MARK_BITS.to_value() {
            Heap::sticky_space((*this).heap) as *mut PagedSpaceBase
        } else {
            PagedNewSpace::paged_space_mut(PagedNewSpace::from(Heap::new_space((*this).heap))) as *mut PagedSpaceBase
        };
        let start = BasePage::area_start(page as *const BasePage);
        let size = BasePage::area_size(page as *const BasePage);
        if should_zap_garbage() {
            atomic_zap_block(start, size);
        }
        MutablePage::reset_allocation_statistics(page as *mut MutablePage);
        MutablePage::reset_age_in_new_space(page as *mut MutablePage);
        MutablePage::release_slot_set(page as *mut MutablePage, RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        BasePage::set_never_allocate_on_chunk(page as *mut BasePage, false);
        PagedSpaceBase::free_during_sweep(paged_space, start, size);
        PagedSpaceBase::increase_allocated_bytes(paged_space, 0, page);
        PagedSpaceBase::relink_free_list_categories(paged_space, page);
        if Heap::should_reduce_memory((*this).heap) {
            Self::zero_or_discard_unused_memory(this, page, start, size);
            // Only decrement counter when we discard unused system pages.
            let mut active_system_pages_after_sweeping = ActiveSystemPages::new();
            ActiveSystemPages::init(
                &raw mut active_system_pages_after_sweeping,
                size_of::<MemoryChunk>(),
                MemoryAllocator::get_commit_page_size_bits() as usize,
                NormalPage::PAGE_SIZE as usize,
            );
            // Decrement accounted memory for discarded memory.
            PagedSpaceBase::reduce_active_system_pages(paged_space, page, active_system_pages_after_sweeping);
        }
    }
}

impl PauseMajorSweepingScope {
    pub unsafe fn construct(this: *mut Self, sweeper: *mut Sweeper) {
        (*this).sweeper = sweeper;
        (*this).resume_on_exit = Sweeper::are_major_sweeper_tasks_running(sweeper);
        // DCHECK(v8_flags.minor_ms);
        // DCHECK_IMPLIES(resume_on_exit, v8_flags.concurrent_sweeping);
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::pause(
            &raw mut (*(*this).sweeper).major_sweeping_state,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).resume_on_exit {
            <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::resume(
                &raw mut (*(*this).sweeper).major_sweeping_state,
            );
        }
    }
}

impl Sweeper {
    pub unsafe fn get_trace_id_for_flow_event(this: *const Self, scope_id: ScopeId) -> usize {
        if GCTracerScope::needs_young_epoch(scope_id) {
            SweeperSweepingState::trace_id(&raw const (*this).minor_sweeping_state)
        } else {
            SweeperSweepingState::trace_id(&raw const (*this).major_sweeping_state)
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/sweeper.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
