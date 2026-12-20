// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/sweeper.cc, src/heap/sweeper.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandle, JobHandleVtable, JobTask, PageAllocatorVtable, Platform, PlatformVtable,
    TaskPriority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, find_ptr___wrap_iter_2, sort_with_comp};
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseTrue, AtomicUsize, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
    atomic, atomic_ref,
};
use crate::lib::functional::equal_to;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapU32U32;
use crate::lib::memory::{
    UniquePtrJobHandle, UniquePtrJobTask, UniquePtrMajorSweeperJob, UniquePtrMinorSweeperJob, allocator, make_unique,
};
use crate::lib::optional::{OptionalMoveBaseRwxMemoryWriteScope, optional, optional_2};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_53_VALUE, SOURCE_LOCATION_IMPL_717_VALUE, SOURCE_LOCATION_IMPL_749_VALUE, source_location,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::TreeNodeU32U32;
use crate::lib::utility::{PairHeapObjectTagged, pair};
use crate::lib::vector::{
    VectorConcurrentMajorSweeper, VectorConcurrentMinorSweeper, VectorMutablePage, VectorNormalPage_2, vector,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{check, check_gt_2};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::{SynchronizationPointSupport, synchronization_point};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, WritableFreeSpace};
use crate::src::common::globals::{
    AccessMode, AllocationSpace, ConcurrencyMode, TAGGED_SIZE, ThreadKind, TrustedPointerMode, ZAP_VALUE,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpaceVtable};
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::free_list::FreeList;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{CodePageMemoryModificationScopeForDebugging, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitorVtable, MaybeObjectSize, NewSpaceVisitor, VisitMapPointer};
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRangeIterator, ReadMapAndSize};
use crate::src::heap::mark_compact::{VisitPointer, VisitPointer_2, VisitPointers, VisitPointers_2};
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
use crate::src::objects::objects_body_descriptors::EphemeronHashTableBodyDescriptor;
use crate::src::objects::slots::{
    ExternalPointerSlot, SlotBaseCompressedMaybeObjectSlot, SlotBaseCompressedObjectSlot, TrustedPointerSlot,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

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
    pub swept_list: [VectorNormalPage_2; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub sweeping_list: [VectorNormalPage_2; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub has_sweeping_work: [atomic<bool, AtomicBaseBool>; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub has_swept_pages: [atomic<bool, AtomicBaseBool>; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub sweeping_list_for_promoted_page_iteration: VectorMutablePage,
    pub main_thread_local_sweeper: LocalSweeper,
    pub major_sweeping_state: SweeperSweepingState<{ SweepingScope::Major as i32 }>,
    pub minor_sweeping_state: SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>,
    /// The following fields are used for maintaining an order between iterating
    /// promoted pages and sweeping array buffer extensions.
    pub promoted_pages_for_iteration_count: usize,
    pub iterated_promoted_pages_count: AtomicUsize,
    pub promoted_pages_iteration_notification_mutex: Mutex,
    pub promoted_pages_iteration_notification_variable: ConditionVariable,
    pub promoted_page_iteration_in_progress: atomic<bool, AtomicBaseBool>,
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
    pub in_progress: atomic<bool, AtomicBaseBool>,
    pub job_handle: UniquePtrJobHandle,
    pub concurrent_sweepers: vector<T, allocator<T>>,
    pub trace_id: usize,
    pub background_trace_id: usize,
    pub should_reduce_memory: bool,
}

impl<const SCOPE: i32, T: Copy> SweeperSweepingState<SCOPE, T> {
    #[inline]
    pub unsafe fn in_progress(this: *const Self) -> bool {
        AtomicBaseBool::to_bool(&raw const (*this).in_progress.base)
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
        (*this).in_progress = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).job_handle = UniquePtrJobHandle::new();
        (*this).concurrent_sweepers = vector::<T, allocator<T>>::new();
        (*this).trace_id = 0;
        (*this).background_trace_id = 0;
        (*this).should_reduce_memory = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::<T, allocator<T>>::destroy(&raw mut (*this).concurrent_sweepers);
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    pub unsafe fn has_valid_job(this: *const Self) -> bool {
        (*this).job_handle.to_bool() && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        }
    }

    pub unsafe fn has_active_job(this: *const Self) -> bool {
        Self::has_valid_job(this) && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_active)(object)
        }
    }

    pub unsafe fn stop_concurrent_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }

    pub unsafe fn initialize_sweeping(this: *mut Self) {
        (*this).should_reduce_memory =
            SCOPE != SweepingScope::Minor as i32 && Heap::should_reduce_memory((*(*this).sweeper).heap);
        (*this).trace_id =
            ((*this).sweeper as usize ^ GCTracer::current_epoch(Heap::tracer((*(*this).sweeper).heap)) as usize) << 1;
        (*this).background_trace_id = (*this).trace_id.wrapping_add(1);
    }

    pub unsafe fn start_sweeping(this: *mut Self) {
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*this).in_progress, true);
    }

    pub unsafe fn join_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }

    pub unsafe fn finish_sweeping(this: *mut Self) {
        // Sweeping jobs were already joined.
        vector::<T, allocator<T>>::clear(&raw mut (*this).concurrent_sweepers);
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*this).in_progress, false);
    }
}

impl SweeperSweepingState<{ SweepingScope::Major as i32 }> {
    #[inline]
    pub unsafe fn should_reduce_memory(this: *const Self) -> bool { (*this).should_reduce_memory }

    pub unsafe fn start_concurrent_sweeping(this: *mut Self) {
        if (*V8_FLAGS.p()).concurrent_sweeping.to_bool() && !(*(*(*this).sweeper).heap).delay_sweeper_tasks_for_testing
        {
            rt::scoped!(
                UniquePtrMajorSweeperJob,
                job = make_unique::<MajorSweeperJob>(MajorSweeperJob::new(
                    Heap::isolate((*(*this).sweeper).heap),
                    (*this).sweeper
                ))
            );
            let scope_id: ScopeId = if SweepingScope::Major == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).sweeper).heap),
                scope_id,
                ThreadKind::Main,
            ));
            let object = V8::get_current_platform();
            let max_concurrent_sweeper_count = MajorSweeperJob::MAX_TASKS
                .min(((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1));
            if VectorConcurrentMajorSweeper::empty(&raw const (*this).concurrent_sweepers) {
                for _ in 0..max_concurrent_sweeper_count {
                    VectorConcurrentMajorSweeper::emplace_back_13::<*mut Sweeper>(
                        &raw mut (*this).concurrent_sweepers,
                        (*this).sweeper,
                    );
                }
            }
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    UniquePtrJobTask::from_unique_ptr::<UniquePtrMajorSweeperJob, MajorSweeperJob>(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_53_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn pause(this: *mut Self) {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).cancel)(object);
        UniquePtrJobHandle::reset_job_handle(&raw mut (*this).job_handle, std::ptr::null_mut::<JobHandle>());
    }

    pub unsafe fn resume(this: *mut Self) {
        UniquePtrJobHandle::assign_move::<(), ()>(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrJobTask::from_unique_ptr::<UniquePtrMajorSweeperJob, MajorSweeperJob>(
                    &mut rt::scoped(make_unique::<MajorSweeperJob>(MajorSweeperJob::new(
                        Heap::isolate((*(*this).sweeper).heap),
                        (*this).sweeper,
                    )))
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
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::in_progress(&raw const (*this).major_sweeping_state)
    }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(this: *const Self) -> bool {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::in_progress(
            &raw const (*this).minor_sweeping_state,
        )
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
    pub unsafe fn for_all_sweeping_spaces<Callback: Copy>(this: *const Self, callback: Callback)
    where
        Callback: Call,
    {
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            <Callback as Call>::call(&raw const callback, AllocationSpace::NEW_SPACE);
        }
        <Callback as Call>::call(&raw const callback, AllocationSpace::OLD_SPACE);
        <Callback as Call>::call(&raw const callback, AllocationSpace::CODE_SPACE);
        <Callback as Call>::call(&raw const callback, AllocationSpace::SHARED_SPACE);
        <Callback as Call>::call(&raw const callback, AllocationSpace::TRUSTED_SPACE);
        <Callback as Call>::call(&raw const callback, AllocationSpace::SHARED_TRUSTED_SPACE);
    }

    #[inline]
    pub unsafe fn get_sweep_space_index(space: AllocationSpace) -> i32 {
        (space as i32).wrapping_sub(AllocationSpace::FIRST_SWEEPABLE_SPACE as i32)
    }
}

impl SweepingScope {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn sweeping_scope(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Atomically zap the specified area.
#[inline(always)]
pub unsafe fn atomic_zap_block(addr: usize, size_in_bytes: usize) {
    const { assert!(size_of::<u32>() == TAGGED_SIZE as usize) };
    let size_in_tagged = size_in_bytes / TAGGED_SIZE as usize;
    let mut current_addr = addr as *mut u32;
    for _ in 0..size_in_tagged {
        atomic_ref::<u32>::new::<4>(current_addr).base.store(ZAP_TAGGED, MEMORY_ORDER_RELAXED);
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

    #[inline]
    pub unsafe fn concurrent_sweep_space(
        this: *mut Self,
        identity: AllocationSpace,
        delegate: *mut JobDelegate,
        is_main_thread: bool,
    ) -> bool {
        while !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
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

impl New<*mut Sweeper, false, (), (), (), false> for ConcurrentMajorSweeper {
    #[inline(always)]
    unsafe fn new(sweeper: *mut Sweeper) -> Self { ConcurrentMajorSweeper::new(sweeper) }
}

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

    #[inline]
    pub unsafe fn concurrent_sweep_space(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) -> bool {
        while !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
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

impl New<*mut Sweeper, false, (), (), (), false> for ConcurrentMinorSweeper {
    #[inline(always)]
    unsafe fn new(sweeper: *mut Sweeper) -> Self { ConcurrentMinorSweeper::new(sweeper) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MajorSweeperJob {
    pub base: JobTask,
    pub sweeper: *mut Sweeper,
    pub concurrent_sweepers: *mut VectorConcurrentMajorSweeper,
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
            concurrent_sweepers: std::ptr::null_mut::<VectorConcurrentMajorSweeper>(),
            tracer: std::ptr::null_mut::<GCTracer>(),
            trace_id: 0,
        };
        this.base.vptr = &raw const MAJOR_SWEEPER_JOB_VTABLE.0.0.slots as *const rt::Table;
        this.concurrent_sweepers = <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::concurrent_sweepers(
            &raw mut (*this.sweeper).major_sweeping_state,
        );
        this.tracer = Heap::tracer(Isolate::heap(isolate));
        this.trace_id = <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::background_trace_id(
            &raw const (*this.sweeper).major_sweeping_state,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        Self::run_impl(
            this,
            delegate,
            ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate)
                && Heap::is_main_thread((*(*this).sweeper).heap),
        );
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        VectorConcurrentMajorSweeper::size((*this).concurrent_sweepers).min(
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

impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper).heap)));
        synchronization_point!(if is_main_thread {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"MajorSweeperMainThread".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"MajorSweeperBgThread".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            }
        });
        let offset = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as i32;
        let concurrent_sweeper = VectorConcurrentMajorSweeper::index((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            Sweeper::get_tracing_scope((*this).sweeper, AllocationSpace::OLD_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        for i in 0..Self::NUMBER_OF_MAJOR_SWEEPING_SPACES {
            let space_id = AllocationSpace::allocation_space(
                (AllocationSpace::FIRST_SWEEPABLE_SPACE as i32
                    + 1
                    + (offset + i) % Self::NUMBER_OF_MAJOR_SWEEPING_SPACES) as u32,
            );
            if !ConcurrentMajorSweeper::concurrent_sweep_space(concurrent_sweeper, space_id, delegate, is_main_thread) {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MajorSweeperJobVtable {
    pub destroy: unsafe fn(*mut MajorSweeperJob),
    pub delete: unsafe fn(*mut MajorSweeperJob),
    pub run: unsafe fn(*mut MajorSweeperJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const MajorSweeperJob, usize) -> usize,
}

pub static MAJOR_SWEEPER_JOB_VTABLE: rt::Const<(rt::VTable<MajorSweeperJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorSweeperJob {
    pub base: JobTask,
    pub sweeper: *mut Sweeper,
    pub concurrent_sweepers: *mut VectorConcurrentMinorSweeper,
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
            concurrent_sweepers: std::ptr::null_mut::<VectorConcurrentMinorSweeper>(),
            tracer: std::ptr::null_mut::<GCTracer>(),
            trace_id: 0,
        };
        this.base.vptr = &raw const MINOR_SWEEPER_JOB_VTABLE.0.0.slots as *const rt::Table;
        this.concurrent_sweepers =
            SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::concurrent_sweepers(
                &raw mut (*this.sweeper).minor_sweeping_state,
            );
        this.tracer = Heap::tracer(Isolate::heap(isolate));
        this.trace_id =
            SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::background_trace_id(
                &raw const (*this.sweeper).minor_sweeping_state,
            );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        Self::run_impl(
            this,
            delegate,
            ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate)
                && Heap::is_main_thread((*(*this).sweeper).heap),
        );
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        VectorConcurrentMinorSweeper::size((*this).concurrent_sweepers).min(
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

impl MinorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        let offset = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as i32;
        let concurrent_sweeper = VectorConcurrentMinorSweeper::index((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            Sweeper::get_tracing_scope((*this).sweeper, AllocationSpace::NEW_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper).heap)));
        synchronization_point!(if is_main_thread {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"MinorSweeperMainThread".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"MinorSweeperBgThread".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            }
        });
        if !ConcurrentMinorSweeper::concurrent_sweep_space(concurrent_sweeper, delegate, is_main_thread) {
            return;
        }
        ConcurrentMinorSweeper::concurrent_sweep_promoted_pages(concurrent_sweeper, delegate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorSweeperJobVtable {
    pub destroy: unsafe fn(*mut MinorSweeperJob),
    pub delete: unsafe fn(*mut MinorSweeperJob),
    pub run: unsafe fn(*mut MinorSweeperJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const MinorSweeperJob, usize) -> usize,
}

pub static MINOR_SWEEPER_JOB_VTABLE: rt::Const<(rt::VTable<MinorSweeperJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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

impl SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper> {
    pub unsafe fn start_concurrent_sweeping(this: *mut Self) {
        if (*V8_FLAGS.p()).concurrent_sweeping.to_bool() && !(*(*(*this).sweeper).heap).delay_sweeper_tasks_for_testing
        {
            rt::scoped!(
                UniquePtrMinorSweeperJob,
                job = make_unique::<MinorSweeperJob>(MinorSweeperJob::new(
                    Heap::isolate((*(*this).sweeper).heap),
                    (*this).sweeper
                ))
            );
            let scope_id: ScopeId = if SweepingScope::Minor == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).sweeper).heap),
                scope_id,
                ThreadKind::Main,
            ));
            let object = V8::get_current_platform();
            let max_concurrent_sweeper_count = MinorSweeperJob::MAX_TASKS
                .min(((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1));
            if VectorConcurrentMinorSweeper::empty(&raw const (*this).concurrent_sweepers) {
                for _ in 0..max_concurrent_sweeper_count {
                    VectorConcurrentMinorSweeper::emplace_back_13::<*mut Sweeper>(
                        &raw mut (*this).concurrent_sweepers,
                        (*this).sweeper,
                    );
                }
            }
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    UniquePtrJobTask::from_unique_ptr::<UniquePtrMinorSweeperJob, MinorSweeperJob>(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_749_VALUE.p() }),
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
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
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
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(page as *mut MutablePage)));
            MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::InProgress);
            let free_space_treatment_mode: FreeSpaceTreatmentMode = if should_zap_garbage() {
                FreeSpaceTreatmentMode::ZapFreeSpace
            } else {
                FreeSpaceTreatmentMode::IgnoreFreeSpace
            };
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
        }
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_impl<ShouldYieldCallback: Copy>(
        this: *mut Self,
        should_yield_callback: ShouldYieldCallback,
    ) -> bool
    where
        Self: ParallelIteratePromotedPagesImpl<ShouldYieldCallback>,
        ShouldYieldCallback: Call_2,
    {
        if !Sweeper::sweeping_in_progress((*this).sweeper) {
            return true;
        }
        if !Sweeper::is_iterating_promoted_pages((*this).sweeper) {
            return true;
        }
        if !<Self as ParallelIteratePromotedPagesImpl<ShouldYieldCallback>>::parallel_iterate_promoted_pages_impl(
            this,
            should_yield_callback,
        ) {
            return false;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_mutex,
        ));
        // Check again that iteration is not yet finished.
        if !Sweeper::is_iterating_promoted_pages((*this).sweeper) {
            return true;
        }
        if <ShouldYieldCallback as Call_2>::call(&raw const should_yield_callback) {
            return false;
        }
        ConditionVariable::wait(
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_variable,
            &raw mut (*(*this).sweeper).promoted_pages_iteration_notification_mutex,
        );
        true
    }

    pub unsafe fn parallel_iterate_promoted_pages_impl<ShouldYieldCallback: Copy>(
        this: *mut Self,
        should_yield_callback: ShouldYieldCallback,
    ) -> bool
    where
        ShouldYieldCallback: Call_2,
    {
        while !<ShouldYieldCallback as Call_2>::call(&raw const should_yield_callback) {
            let chunk = Sweeper::get_promoted_page_safe((*this).sweeper);
            if chunk.is_null() {
                return true;
            }
            Self::parallel_iterate_promoted_page(this, chunk);
        }
        false
    }

    pub unsafe fn parallel_iterate_promoted_pages_impl_2<ShouldYieldCallback: Copy>(
        this: *mut Self,
        should_yield_callback: ShouldYieldCallback,
    ) -> bool {
        loop {
            let chunk = Sweeper::get_promoted_page_safe((*this).sweeper);
            if chunk.is_null() {
                return true;
            }
            Self::parallel_iterate_promoted_page(this, chunk);
        }
    }
}

pub trait ParallelIteratePromotedPagesImpl<ShouldYieldCallback>: Sized {
    unsafe fn parallel_iterate_promoted_pages_impl(
        this: *mut LocalSweeper,
        should_yield_callback: ShouldYieldCallback,
    ) -> bool;
}

impl ParallelIteratePromotedPagesImpl<SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure>
    for LocalSweeper
{
    #[inline(always)]
    unsafe fn parallel_iterate_promoted_pages_impl(
        this: *mut Self,
        should_yield_callback: SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure,
    ) -> bool {
        LocalSweeper::parallel_iterate_promoted_pages_impl::<
            SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure,
        >(this, should_yield_callback)
    }
}

impl ParallelIteratePromotedPagesImpl<SweeperLocalSweeperParallelIteratePromotedPagesClosure> for LocalSweeper {
    #[inline(always)]
    unsafe fn parallel_iterate_promoted_pages_impl(
        this: *mut Self,
        should_yield_callback: SweeperLocalSweeperParallelIteratePromotedPagesClosure,
    ) -> bool {
        LocalSweeper::parallel_iterate_promoted_pages_impl::<SweeperLocalSweeperParallelIteratePromotedPagesClosure>(
            this,
            should_yield_callback,
        )
    }
}

impl ParallelIteratePromotedPagesImpl<SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2>
    for LocalSweeper
{
    #[inline(always)]
    unsafe fn parallel_iterate_promoted_pages_impl(
        this: *mut Self,
        should_yield_callback: SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2,
    ) -> bool {
        LocalSweeper::parallel_iterate_promoted_pages_impl_2::<
            SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2,
        >(this, should_yield_callback)
    }
}

impl ParallelIteratePromotedPagesImpl<SweeperLocalSweeperParallelIteratePromotedPagesClosure_2> for LocalSweeper {
    #[inline(always)]
    unsafe fn parallel_iterate_promoted_pages_impl(
        this: *mut Self,
        should_yield_callback: SweeperLocalSweeperParallelIteratePromotedPagesClosure_2,
    ) -> bool {
        LocalSweeper::parallel_iterate_promoted_pages_impl_2::<SweeperLocalSweeperParallelIteratePromotedPagesClosure_2>(
            this,
            should_yield_callback,
        )
    }
}

impl LocalSweeper {
    /// Intended to be called either with a JobDelegate from a job. Returns true
    /// if iteration is finished.
    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_with_delegate(
        this: *mut Self,
        delegate: *mut JobDelegate,
    ) -> bool {
        Self::contribute_and_wait_for_promoted_pages_iteration_impl::<
            SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure,
        >(this, SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure { delegate })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure {
    pub delegate: *mut JobDelegate,
}

impl SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ((**((*this).delegate as *const *const JobDelegateVtable)).should_yield)((*this).delegate)
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self) -> bool;
}

impl Call_2 for SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool {
        SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure::call(this)
    }
}

impl LocalSweeper {
    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration(this: *mut Self) -> bool {
        Self::contribute_and_wait_for_promoted_pages_iteration_impl::<
            SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2,
        >(this, SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2 { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2 {
    pub _empty: u8,
}

impl SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { false }
}

impl Call_2 for SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool {
        SweeperLocalSweeperContributeAndWaitForPromotedPagesIterationClosure_2::call(this)
    }
}

impl LocalSweeper {
    pub unsafe fn parallel_iterate_promoted_pages_with_delegate(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        Self::parallel_iterate_promoted_pages_impl::<SweeperLocalSweeperParallelIteratePromotedPagesClosure>(
            this,
            SweeperLocalSweeperParallelIteratePromotedPagesClosure { delegate },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperLocalSweeperParallelIteratePromotedPagesClosure {
    pub delegate: *mut JobDelegate,
}

impl SweeperLocalSweeperParallelIteratePromotedPagesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ((**((*this).delegate as *const *const JobDelegateVtable)).should_yield)((*this).delegate)
    }
}

impl Call_2 for SweeperLocalSweeperParallelIteratePromotedPagesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { SweeperLocalSweeperParallelIteratePromotedPagesClosure::call(this) }
}

impl LocalSweeper {
    pub unsafe fn parallel_iterate_promoted_pages(this: *mut Self) -> bool {
        Self::parallel_iterate_promoted_pages_impl_2::<SweeperLocalSweeperParallelIteratePromotedPagesClosure_2>(
            this,
            SweeperLocalSweeperParallelIteratePromotedPagesClosure_2 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperLocalSweeperParallelIteratePromotedPagesClosure_2 {
    pub _empty: u8,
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
    pub unsafe fn destroy(this: *mut Self) { NewSpaceVisitor::<Self>::destroy(this as *mut NewSpaceVisitor<Self>); }

    #[inline]
    pub unsafe fn new(host_page: *mut MutablePage) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<Self>::new(Heap::isolate(BasePage::heap(host_page as *const BasePage))),
            host_chunk: BasePage::chunk(host_page as *mut BasePage),
            host_page,
            ephemeron_remembered_set: Heap::ephemeron_remembered_set(BasePage::heap(host_page as *const BasePage)),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const PROMOTED_PAGE_RECORD_MIGRATED_SLOT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, object: TaggedHeapObject) {
        let map = HeapObject::map(object.arrow());
        if matches!(Map::object_fields_from(Map::visitor_id(map.arrow())), ObjectFields::DataOnly) {
            return;
        }
        HeapVisitorVtable::<Self>::visit_map_(&raw mut (*this).base.base.base, map, object);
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
        Self::visit_pointers_impl_compressed_object_slot(this, host, p, p.base.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::visit_pointers_impl_compressed_maybe_object_slot(this, host, p, p.base.add(1));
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
        HeapVisitorVtable::<Self>::visit_js_array_buffer(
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
        HeapVisitorVtable::<Self>::visit_map_pointer_if_needed_2::<{ VisitorId::VisitEphemeronHashTable as u32 }, Self>(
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
                let value_slot =
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i)
                            as u32,
                    );
                Self::visit_pointer(this, table.base, value_slot);
                let key_slot =
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                            { ENTRY_SIZE },
                            { ELEMENTS_START_INDEX },
                        >(i) as u32,
                    );
                let key = key_slot.acquire_load();
                let mut key_object = TaggedHeapObject::new();
                if !key.base.get_heap_object_with_result(&raw mut key_object) {
                    break 'next;
                }
                // With sticky mark-bits we don't need to update the remembered set for
                // just promoted objects, since everything is promoted.
                if !FlagValues::STICKY_MARK_BITS.to_bool() && HeapLayout::in_young_generation_heap_object(key_object) {
                    raw_hash_set::<FlatHashSetPolicy<i32>>::insert_2(&raw mut indices.base, i.as_int());
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        if !raw_hash_set::<FlatHashSetPolicy<i32>>::empty(&raw const indices.base) {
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
        if !object.base.base.get_heap_object_with_result(&raw mut value_heap_object) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_bool() && (*value_chunk).in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                1,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        } else if MemoryChunk::in_writable_shared_space(value_chunk) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                3,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_impl_object(this: *mut Self, host: TaggedHeapObject, object: TaggedObject, slot: usize) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.base.get_heap_object_with_result(&raw mut value_heap_object) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_bool() && (*value_chunk).in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                1,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        } else if MemoryChunk::in_writable_shared_space(value_chunk) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                3,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_impl_maybe_object(
        this: *mut Self,
        host: TaggedHeapObject,
        object: TaggedMaybeObject,
        slot: usize,
    ) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.base.get_heap_object_with_result(&raw mut value_heap_object) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_bool() && (*value_chunk).in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                1,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >((*this).host_page, MemoryChunk::offset((*this).host_chunk, slot));
        } else if MemoryChunk::in_writable_shared_space(value_chunk) {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                3,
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
            SlotBaseCompressedMaybeObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedMaybeObjectSlot);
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
            SlotBaseCompressedObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedObjectSlot);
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
    type_info: std::ptr::null(),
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
            NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::visit_instruction_stream_pointer(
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
            NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::visit_code_target(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::visit_embedded_pointer(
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
                TrustedPointerMode::trusted_pointer_mode(p3),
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

impl VisitMapPointer for PromotedPageRecordMigratedSlotVisitor {
    #[inline(always)]
    unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        PromotedPageRecordMigratedSlotVisitor::visit_map_pointer(this, host)
    }
}

impl VisitPointer for PromotedPageRecordMigratedSlotVisitor {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        PromotedPageRecordMigratedSlotVisitor::visit_pointer(this, host, p)
    }
}

impl VisitPointer_2 for PromotedPageRecordMigratedSlotVisitor {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) {
        PromotedPageRecordMigratedSlotVisitor::visit_pointer_compressed_maybe_object_slot(this, host, p)
    }
}

impl VisitPointers for PromotedPageRecordMigratedSlotVisitor {
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        PromotedPageRecordMigratedSlotVisitor::visit_pointers(this, host, start, end)
    }
}

impl VisitPointers_2 for PromotedPageRecordMigratedSlotVisitor {
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        PromotedPageRecordMigratedSlotVisitor::visit_pointers_compressed_maybe_object_slot(this, host, start, end)
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZappingMode {
    None,
    CreateFillers,
    CreateFillersAndZap,
}

pub unsafe fn should_zap_dead_objects_on_page() -> ZappingMode {
    if should_zap_garbage() || (*V8_FLAGS.p()).track_gc_object_stats.to_bool() {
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
    if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() { ZappingMode::CreateFillers } else { ZappingMode::None }
}

pub unsafe fn zap_dead_objects_in_range(
    heap: *mut Heap,
    dead_start: usize,
    dead_end: usize,
    zapping_mode: ZappingMode,
) {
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
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(page)));
            MutablePage::set_concurrent_sweeping_state(page, ConcurrentSweepingState::InProgress);
            let mut record_visitor = PromotedPageRecordMigratedSlotVisitor::new(page);
            let is_large_page = BasePage::is_large(page as *const BasePage);
            if is_large_page {
                PromotedPageRecordMigratedSlotVisitor::process(
                    &raw mut record_visitor,
                    LargePage::get_object(sbx_cast_ptr::<MutablePage, LargePage, CastTraitsLargePage>(page)),
                );
                MutablePage::release_slot_set(page, RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
            } else {
                let zapping_mode = should_zap_dead_objects_on_page();
                let mut dead_start = BasePage::area_start(page as *const BasePage);
                let mut range =
                    LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::new(page as *const NormalPage);
                let mut begin = LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::begin(&raw mut range);
                let end = LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::end(&raw mut range);
                while LiveObjectRangeIterator::<{ ConcurrencyMode::Concurrent as u8 }>::ne(&raw const begin, end) {
                    let PairHeapObjectTagged { first: object, second: mut size } =
                        LiveObjectRangeIterator::<{ ConcurrencyMode::Concurrent as u8 }>::deref(&raw mut begin);
                    PromotedPageRecordMigratedSlotVisitor::process(&raw mut record_visitor, object);
                    if !matches!(zapping_mode, ZappingMode::None) {
                        let dead_end = object.address();
                        zap_dead_objects_in_range((*(*this).sweeper).heap, dead_start, dead_end, zapping_mode);
                        dead_start = dead_end
                            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut size) as usize);
                    }
                    LiveObjectRangeIterator::<{ ConcurrencyMode::Concurrent as u8 }>::inc(&raw mut begin);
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
            &raw mut (*this).swept_list as *mut VectorNormalPage_2,
            rt::len(&raw const (*this).swept_list),
            |e_1| *e_1 = VectorNormalPage_2::new(),
        );
        rt::construct_array(
            &raw mut (*this).sweeping_list as *mut VectorNormalPage_2,
            rt::len(&raw const (*this).sweeping_list),
            |e_2| *e_2 = VectorNormalPage_2::new(),
        );
        (*this).has_sweeping_work = [
            atomic::<bool, AtomicBaseBool>::from_d(false),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
        ];
        (*this).has_swept_pages = [
            atomic::<bool, AtomicBaseBool>::from_d(false),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
            atomic::<bool, AtomicBaseBool>::new_bool(),
        ];
        (*this).sweeping_list_for_promoted_page_iteration = VectorMutablePage::new();
        (*this).main_thread_local_sweeper = LocalSweeper::new(this);
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::construct(&raw mut (*this).major_sweeping_state, this);
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::construct(
            &raw mut (*this).minor_sweeping_state,
            this,
        );
        (*this).promoted_pages_for_iteration_count = 0;
        (*this).iterated_promoted_pages_count = AtomicUsize::from_d(0);
        Mutex::construct(&raw mut (*this).promoted_pages_iteration_notification_mutex);
        ConditionVariable::construct(&raw mut (*this).promoted_pages_iteration_notification_variable);
        (*this).promoted_page_iteration_in_progress = atomic::<bool, AtomicBaseBool>::from_d(false);
    }

    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).promoted_pages_iteration_notification_variable);
        Mutex::destroy(&raw mut (*this).promoted_pages_iteration_notification_mutex);
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::destroy(
            &raw mut (*this).minor_sweeping_state,
        );
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::destroy(&raw mut (*this).major_sweeping_state);
        VectorMutablePage::destroy(&raw mut (*this).sweeping_list_for_promoted_page_iteration);
        rt::destroy_array(
            &raw mut (*this).sweeping_list as *mut VectorNormalPage_2,
            rt::len(&raw const (*this).sweeping_list),
        );
        rt::destroy_array(
            &raw mut (*this).swept_list as *mut VectorNormalPage_2,
            rt::len(&raw const (*this).swept_list),
        );
        ConditionVariable::destroy(&raw mut (*this).cv_page_swept);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Sweeper {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Sweeper::destroy(this) }
}

impl Sweeper {
    pub unsafe fn tear_down(this: *mut Self) {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::stop_concurrent_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::stop_concurrent_sweeping(
            &raw mut (*this).major_sweeping_state,
        );
    }

    pub unsafe fn initialize_major_sweeping(this: *mut Self) {
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::initialize_sweeping(
            &raw mut (*this).major_sweeping_state,
        );
    }

    pub unsafe fn initialize_minor_sweeping(this: *mut Self) {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::initialize_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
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
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::start_sweeping(&raw mut (*this).major_sweeping_state);
        Self::for_all_sweeping_spaces::<StartMajorSweepingClosure>(this, StartMajorSweepingClosure { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartMajorSweepingClosure {
    pub this_: *mut Sweeper,
}

impl StartMajorSweepingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, space: AllocationSpace) {
        // Sorting is done in order to make compaction more efficient: by sweeping
        // pages with the most free bytes first, we make it more likely that when
        // evacuating a page, already swept pages will have enough free bytes to
        // hold the objects to move (and therefore, we won't need to wait for more
        // pages to be swept in order to move those objects).
        let space_index = Sweeper::get_sweep_space_index(space);
        sort_with_comp::<
            __wrap_iter<*mut *mut NormalPage>,
            Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
            *mut *mut NormalPage,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut *mut NormalPage>>,
        >(
            VectorNormalPage_2::begin(
                (&raw mut (*(*this).this_).sweeping_list as *mut VectorNormalPage_2).offset(space_index as isize),
            ),
            VectorNormalPage_2::end(
                (&raw mut (*(*this).this_).sweeping_list as *mut VectorNormalPage_2).offset(space_index as isize),
            ),
            Some(compare_pages_for_sweeping_order),
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, space: AllocationSpace);
}

impl Call for StartMajorSweepingClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, space: AllocationSpace) { StartMajorSweepingClosure::call(this, space) }
}

impl Sweeper {
    pub unsafe fn start_minor_sweeping(this: *mut Self) {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::start_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        let new_space_index = Self::get_sweep_space_index(NEW_SPACE);
        sort_with_comp::<
            __wrap_iter<*mut *mut NormalPage>,
            Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
            *mut *mut NormalPage,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut *mut NormalPage>>,
        >(
            VectorNormalPage_2::begin(
                (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2).offset(new_space_index as isize),
            ),
            VectorNormalPage_2::end(
                (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2).offset(new_space_index as isize),
            ),
            Some(compare_pages_for_sweeping_order),
        );
    }
}

pub unsafe fn should_update_remembered_sets(heap: *mut Heap) -> bool {
    if FlagValues::STICKY_MARK_BITS.to_bool() {
        // TODO(333906585): Update OLD_TO_SHARED remembered set for promoted
        // objects.
        return false;
    }
    let object = Heap::new_space(heap) as *const BaseSpace;
    if ((**(object as *const *const BaseSpaceVtable)).size)(object) > 0 {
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
    let mut begin = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::begin(&raw mut range);
    let end = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::end(&raw mut range);
    while LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::ne(&raw const begin, end) {
        let PairHeapObjectTagged { first: object, second: mut size } =
            LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::deref(&raw mut begin);
        let dead_end = object.address();
        zap_dead_objects_in_range(heap, dead_start, dead_end, zapping_mode);
        dead_start = dead_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut size) as usize);
        LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::inc(&raw mut begin);
    }
    zap_dead_objects_in_range(heap, dead_start, BasePage::area_end(p as *const BasePage), zapping_mode);
}

pub unsafe fn clear_promoted_pages(heap: *mut Heap, pages: *mut VectorMutablePage) {
    for page in rt::values(VectorMutablePage::begin(pages).__i, VectorMutablePage::end(pages).__i) {
        if !BasePage::is_large(page as *const BasePage) {
            zap_dead_objects_on_page(heap, page as *mut NormalPage);
        }
        MutablePage::clear_liveness(page);
        MutablePage::set_concurrent_sweeping_state(page, ConcurrentSweepingState::Done);
    }
}

impl Sweeper {
    pub unsafe fn start_minor_sweeper_tasks(this: *mut Self) {
        rt::scoped!(VectorMutablePage, promoted_pages_for_clearing = VectorMutablePage::new());
        if (*this).promoted_pages_for_iteration_count > 0 {
            if should_update_remembered_sets((*this).heap) {
                AtomicBaseBool::store(
                    &raw mut (*this).promoted_page_iteration_in_progress.base,
                    true,
                    MEMORY_ORDER_RELEASE,
                );
            } else {
                VectorMutablePage::swap(
                    &raw mut promoted_pages_for_clearing,
                    &raw mut (*this).sweeping_list_for_promoted_page_iteration,
                );
                (*this).promoted_pages_for_iteration_count = 0;
            }
        }
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::start_concurrent_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        {
            rt::temp!(t, VectorMutablePage);
            clear_promoted_pages((*this).heap, {
                VectorMutablePage::construct_copy(t.p(), &raw const promoted_pages_for_clearing);
                t.live()
            });
        }
    }

    pub unsafe fn get_swept_page_safe(this: *mut Self, space: *mut PagedSpaceBase) -> *mut NormalPage {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let list = (&raw mut (*this).swept_list as *mut VectorNormalPage_2)
            .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize);
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        if !VectorNormalPage_2::empty(list) {
            page = *VectorNormalPage_2::back(list);
            VectorNormalPage_2::pop_back(list);
        }
        if VectorNormalPage_2::empty(list) {
            AtomicBaseBool::store(
                (&raw mut (*this).has_swept_pages as *mut atomic<bool, AtomicBaseBool>)
                    .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize)
                    as *mut AtomicBaseBool,
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        page
    }

    pub unsafe fn get_all_swept_pages_safe(ret: *mut VectorNormalPage_2, this: *mut Self, space: *mut PagedSpaceBase) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        *ret = VectorNormalPage_2::new();
        let _list = rt::guard(ret);
        VectorNormalPage_2::swap(
            ret,
            (&raw mut (*this).swept_list as *mut VectorNormalPage_2)
                .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize),
        );
        AtomicBaseBool::store(
            (&raw mut (*this).has_swept_pages as *mut atomic<bool, AtomicBaseBool>)
                .offset(Self::get_sweep_space_index(BaseSpace::identity(space as *const BaseSpace)) as isize)
                as *mut AtomicBaseBool,
            false,
            MEMORY_ORDER_RELEASE,
        );
        core::mem::forget(_list);
    }

    /// Finishes all major sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_major_jobs(this: *mut Self) {
        if !Self::major_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::is_main_thread((*this).heap);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                if is_main_thread { ScopeId::MC_SWEEP } else { ScopeId::MC_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            Self::for_all_sweeping_spaces::<SweeperFinishMajorJobsClosure>(
                this,
                SweeperFinishMajorJobsClosure { this_: this, is_main_thread },
            );
        }
        // Join all concurrent tasks.
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::join_sweeping(&raw mut (*this).major_sweeping_state);
        // All jobs are done but we still remain in sweeping state here.
        Self::for_all_sweeping_spaces::<SweeperFinishMajorJobsClosure_2>(
            this,
            SweeperFinishMajorJobsClosure_2 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperFinishMajorJobsClosure {
    pub this_: *mut Sweeper,
    pub is_main_thread: bool,
}

impl SweeperFinishMajorJobsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, space: AllocationSpace) {
        if matches!(space, AllocationSpace::NEW_SPACE) {
            return;
        }
        LocalSweeper::parallel_sweep_space(
            &raw mut (*(*this).this_).main_thread_local_sweeper,
            space,
            SweepingMode::LazyOrConcurrent,
            (*this).is_main_thread,
            u32::MAX,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperFinishMajorJobsClosure_2 {
    pub this_: *mut Sweeper,
}

impl SweeperFinishMajorJobsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, space: AllocationSpace) {
        if matches!(space, AllocationSpace::NEW_SPACE) {
            return;
        }
        check!(
            VectorNormalPage_2::empty(
                (&raw mut (*(*this).this_).sweeping_list as *mut VectorNormalPage_2)
                    .offset(Sweeper::get_sweep_space_index(space) as isize)
            ),
            c"sweeping_list_[GetSweepSpaceIndex(space)].empty()"
        );
    }
}

impl Call for SweeperFinishMajorJobsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, space: AllocationSpace) { SweeperFinishMajorJobsClosure::call(this, space) }
}

impl Call for SweeperFinishMajorJobsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, space: AllocationSpace) { SweeperFinishMajorJobsClosure_2::call(this, space) }
}

impl Sweeper {
    /// Finishes all major sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn ensure_major_completed(this: *mut Self) {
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
                MemoryAllocator::release_pooled_chunks_immediately(Heap::memory_allocator((*this).heap));
            }
            Self::finish_major_jobs(this);
            <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::finish_sweeping(
                &raw mut (*this).major_sweeping_state,
            );
            // Sweeping should not add pages to the pool.
        }
    }

    /// Finishes all minor sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_minor_jobs(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::is_main_thread((*this).heap);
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
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::join_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        // All jobs are done but we still remain in sweeping state here.
        check!(
            VectorNormalPage_2::empty(
                (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2)
                    .offset(Self::get_sweep_space_index(NEW_SPACE) as isize)
            ),
            c"sweeping_list_[GetSweepSpaceIndex(kNewSpace)].empty()"
        );
        check!(
            VectorMutablePage::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration),
            c"sweeping_list_for_promoted_page_iteration_.empty()"
        );
    }

    /// Finishes all minor sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn ensure_minor_completed(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        Self::finish_minor_jobs(this);
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::finish_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        (*this).promoted_pages_for_iteration_count = 0;
        AtomicUsize::assign(&raw mut (*this).iterated_promoted_pages_count, 0);
    }

    pub unsafe fn are_minor_sweeper_tasks_running(this: *const Self) -> bool {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::has_active_job(
            &raw const (*this).minor_sweeping_state,
        )
    }

    pub unsafe fn are_major_sweeper_tasks_running(this: *const Self) -> bool {
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::has_active_job(&raw const (*this).major_sweeping_state)
    }

    pub unsafe fn using_major_sweeper_tasks(this: *const Self) -> bool {
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::has_valid_job(&raw const (*this).major_sweeping_state)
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
        check_gt_2!(free_end, free_start, c"free_end > free_start");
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
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            // Clear the bitmap, since fillers or slack may still be marked from black
            // allocation.
            MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
                MutablePage::marking_bitmap(page as *mut MutablePage),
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
            optional::<AddressRegion>::from_v(AddressRegion::with_address(
                discard_start,
                discard_end.wrapping_sub(discard_start),
            ))
        } else {
            optional::<AddressRegion>::new()
        }
    }

    pub unsafe fn zero_or_discard_unused_memory(this: *mut Self, page: *mut NormalPage, addr: usize, size: usize) {
        if size < size_of::<FreeSpace>() {
            return;
        }
        let unused_start = addr.wrapping_add(size_of::<FreeSpace>());
        let unused_end = addr.wrapping_add(size);
        rt::scoped!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>, scope = optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::new());
        if BasePage::is_executable(page as *const BasePage) {
            optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::emplace_i8::<27>(
                &raw mut scope,
                rt::literal(b"For zeroing unused memory.\0"),
            );
        }
        let discard_area = Self::compute_discard_memory_area(unused_start, unused_end);
        let discard_empty_pages = true;
        if discard_empty_pages && optional::<AddressRegion>::to_bool_2(&raw const discard_area) {
            let page_allocator = MemoryAllocator::page_allocator(
                Heap::memory_allocator((*this).heap),
                BasePage::owner_identity(page as *const BasePage),
            );
            check!(((**(page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(page_allocator, (*optional::<AddressRegion>::arrow(&raw const discard_area)).begin() as *mut rt::c_void, (*optional::<AddressRegion>::arrow(&raw const discard_area)).size()), c"page_allocator->DiscardSystemPages( reinterpret_cast<void*>(discard_area->begin()), discard_area->size())");
            if (*V8_FLAGS.p()).zero_unused_memory.to_bool() {
                // Now zero unused memory right before and after the discarded OS pages to
                // help with OS page compression.
                rt::memset(
                    unused_start as *mut rt::c_void,
                    0i32,
                    (*optional::<AddressRegion>::arrow(&raw const discard_area)).begin().wrapping_sub(unused_start),
                );
                rt::memset(
                    (*optional::<AddressRegion>::arrow(&raw const discard_area)).end() as *mut rt::c_void,
                    0i32,
                    unused_end.wrapping_sub((*optional::<AddressRegion>::arrow(&raw const discard_area)).end()),
                );
            }
        } else if (*V8_FLAGS.p()).zero_unused_memory.to_bool() {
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
        if matches!(sweeping_mode, SweepingMode::EagerDuringGC) {
            // New space and in consequence the old-to-new remembered set is always
            // empty after a full GC, so we do not need to remove from it after the full
            // GC. However, we wouldn't even be allowed to do that, since the main
            // thread then owns the old-to-new remembered set. Removing from it from a
            // sweeper thread would race with the main thread.
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::remove_range::<0>(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range::<1>(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            // While we only add old-to-old slots on live objects, we can still end up
            // with old-to-old slots in free memory with e.g. right-trimming of objects.
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range::<2>(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::remove_range::<5>(
                page as *mut MutablePage,
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
        }
        // Old-to-shared isn't reset after a full GC, so needs to be cleaned both
        // during and after a full GC.
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range::<3>(
            page as *mut MutablePage,
            free_start,
            free_end,
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::remove_range::<6>(
            page as *mut MutablePage,
            free_start,
            free_end,
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        if record_free_ranges {
            let chunk = BasePage::chunk(page as *mut BasePage);
            MapU32U32::insert_pair::<TreeNodeU32U32, ()>(
                free_ranges_map,
                &mut pair::<u32, u32>::with_u1(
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
        if matches!(sweeping_mode, SweepingMode::EagerDuringGC) {
            NormalPage::clear_typed_slots_in_free_memory::<0>(page, free_ranges_map);
            // Typed old-to-old slot sets are only ever recorded in live code objects.
            // Also code objects are never right-trimmed, so there cannot be any slots
            // in a free range.
            NormalPage::clear_typed_slots_in_free_memory::<3>(page, free_ranges_map);
            return;
        }
        // After a full GC there are no old-to-new typed slots. The main thread
        // could create new slots but not in a free range.
        NormalPage::clear_typed_slots_in_free_memory::<3>(page, free_ranges_map);
    }

    /// Helper function for raw_sweep. Clears the mark bits and ensures consistency
    /// of live bytes.
    pub unsafe fn clear_mark_bits_and_handle_liveness_statistics(
        this: *mut Self,
        page: *mut NormalPage,
        live_bytes: usize,
    ) {
        if !FlagValues::STICKY_MARK_BITS.to_bool() {
            MarkingBitmap::clear_non_atomic(MutablePage::marking_bitmap(page as *mut MutablePage));
        }
        // Keep the old live bytes counter of the page until refill_free_list, where
        // the space size is refined.
        // The allocated_bytes() counter is precisely the total size of objects.
    }

    pub unsafe fn raw_sweep(
        this: *mut Self,
        mut p: *mut NormalPage,
        mut free_space_treatment_mode: FreeSpaceTreatmentMode,
        mut sweeping_mode: SweepingMode,
        mut should_reduce_memory: bool,
        mut is_main_thread: bool,
    ) {
        let mut space = MutablePage::owner(p as *const MutablePage);
        // Phase 1: Prepare the page for sweeping.

        let mut active_system_pages_after_sweeping = optional::<ActiveSystemPages>::new();
        if should_reduce_memory {
            // Only decrement counter when we discard unused system pages.
            optional::<ActiveSystemPages>::assign_v(
                &raw mut active_system_pages_after_sweeping,
                ActiveSystemPages::new(),
            );
            ActiveSystemPages::init(
                optional::<ActiveSystemPages>::arrow_mut_2(&raw mut active_system_pages_after_sweeping),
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
        let mut record_free_ranges = !MutablePage::typed_slot_set::<0>(p as *mut MutablePage).is_null()
            || !MutablePage::typed_slot_set::<2>(p as *mut MutablePage).is_null()
            || !MutablePage::typed_slot_set::<3>(p as *mut MutablePage).is_null();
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
            RawSweepClosure::call::<{ ConcurrencyMode::Synchronous as u8 }>(
                &raw const sweep_live_objects,
                LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p),
            );
        } else {
            RawSweepClosure::call::<{ ConcurrencyMode::Concurrent as u8 }>(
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
                *optional::<ActiveSystemPages>::deref_mut(&raw mut active_system_pages_after_sweeping),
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
        let end = LiveObjectRange::<N>::end(&raw mut live_objects);
        while LiveObjectRangeIterator::<N>::ne(&raw const begin, end) {
            let PairHeapObjectTagged { first: object, second: mut size } =
                LiveObjectRangeIterator::<N>::deref(&raw mut begin);
            SynchronizationPointSupport::block_if_requested(
                SynchronizationPointSupport::get(),
                if *(*this).is_main_thread {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"SweeperPerItemMainThread".as_ptr(),
                        __size: 24,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"SweeperPerItemBgThread".as_ptr(),
                        __size: 22,
                        _of: std::marker::PhantomData,
                    }
                },
            );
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
            *(*this).live_bytes = (*(*this).live_bytes)
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut size) as usize);
            *(*this).free_start =
                free_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut size) as usize);
            if (*(*this).active_system_pages_after_sweeping).to_bool() {
                let chunk = BasePage::chunk(*(*this).p as *mut BasePage);
                ActiveSystemPages::add(
                    optional::<ActiveSystemPages>::arrow_mut_2((*this).active_system_pages_after_sweeping),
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
        AtomicBaseBool::load(&raw const (*this).promoted_page_iteration_in_progress.base, MEMORY_ORDER_ACQUIRE)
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        ConditionVariable::notify_all(&raw mut (*this).cv_page_swept);
    }

    pub unsafe fn notify_promoted_pages_iteration_finished(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).promoted_pages_iteration_notification_mutex));
        AtomicBaseBool::store(&raw mut (*this).promoted_page_iteration_in_progress.base, false, MEMORY_ORDER_RELEASE);
        ConditionVariable::notify_all(&raw mut (*this).promoted_pages_iteration_notification_variable);
    }

    pub unsafe fn concurrent_minor_sweeping_page_count(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorMutablePage::size(&raw const (*this).sweeping_list_for_promoted_page_iteration).wrapping_add(
            VectorNormalPage_2::size(
                (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2)
                    .offset(Self::get_sweep_space_index(AllocationSpace::NEW_SPACE) as isize),
            ),
        )
    }

    pub unsafe fn concurrent_major_sweeping_page_count(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let mut count: usize = 0;
        for i in 0..Self::NUMBER_OF_SWEEPING_SPACES {
            if i == Self::get_sweep_space_index(AllocationSpace::NEW_SPACE) {
                continue;
            }
            count = count.wrapping_add(VectorNormalPage_2::size(
                (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2).offset(i as isize),
            ));
        }
        count
    }

    /// Returns true if any swept pages can be allocated on.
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
        let concurrent_sweeping_state = MutablePage::concurrent_sweeping_state(page as *mut MutablePage);
        if matches!(concurrent_sweeping_state, ConcurrentSweepingState::Done) {
            return;
        }
        let space = BasePage::owner_identity(page as *const BasePage);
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        while !MutablePage::sweeping_done(page as *const MutablePage) {
            ConditionVariable::wait(&raw mut (*this).cv_page_swept, &raw mut (*this).mutex);
        }
    }

    pub unsafe fn try_remove_sweeping_page_safe(
        this: *mut Self,
        space: AllocationSpace,
        page: *mut NormalPage,
    ) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let space_index = Self::get_sweep_space_index(space);
        let sweeping_list = (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2).offset(space_index as isize);
        let position = find_ptr___wrap_iter_2::<*mut *mut NormalPage, *mut NormalPage, *mut NormalPage>(
            VectorNormalPage_2::begin(sweeping_list),
            VectorNormalPage_2::end(sweeping_list),
            &raw const page,
        );
        if eq_wrap_iter::<*mut NormalPage>(position, VectorNormalPage_2::end(sweeping_list)) {
            return false;
        }
        VectorNormalPage_2::erase_ptr___wrap_iter(
            sweeping_list,
            __wrap_iter::<*const *mut NormalPage>::from_ptr(position),
        );
        if VectorNormalPage_2::empty(sweeping_list) {
            AtomicBaseBool::store(
                (&raw mut (*this).has_sweeping_work as *mut atomic<bool, AtomicBaseBool>)
                    .offset(Self::get_sweep_space_index(space) as isize) as *mut AtomicBaseBool,
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        true
    }

    pub unsafe fn try_remove_promoted_page_safe(this: *mut Self, chunk: *mut MutablePage) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let position = find_ptr___wrap_iter_2::<*mut *mut MutablePage, *mut MutablePage, *mut MutablePage>(
            VectorMutablePage::begin(&raw mut (*this).sweeping_list_for_promoted_page_iteration),
            VectorMutablePage::end(&raw mut (*this).sweeping_list_for_promoted_page_iteration),
            &raw const chunk,
        );
        if eq_wrap_iter::<*mut MutablePage>(
            position,
            VectorMutablePage::end(&raw mut (*this).sweeping_list_for_promoted_page_iteration),
        ) {
            return false;
        }
        VectorMutablePage::erase_ptr___wrap_iter(
            &raw mut (*this).sweeping_list_for_promoted_page_iteration,
            __wrap_iter::<*const *mut MutablePage>::from_ptr(position),
        );
        true
    }

    pub unsafe fn add_page(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        Self::add_page_impl(this, space, page);
    }

    pub unsafe fn add_new_space_page(this: *mut Self, page: *mut NormalPage) {
        let live_bytes = MutablePage::live_bytes(page as *const MutablePage);
        Heap::increment_new_space_surviving_object_size((*this).heap, live_bytes);
        Heap::increment_young_survivors_counter((*this).heap, live_bytes);
        Self::add_page_impl(this, AllocationSpace::NEW_SPACE, page);
        MutablePage::increment_age_in_new_space(page as *mut MutablePage);
    }

    pub unsafe fn add_page_impl(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        Self::prepare_to_be_swept_page(this, space, page);
        VectorNormalPage_2::push_back(
            (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2)
                .offset(Self::get_sweep_space_index(space) as isize),
            page,
        );
        AtomicBaseBool::store(
            (&raw mut (*this).has_sweeping_work as *mut atomic<bool, AtomicBaseBool>)
                .offset(Self::get_sweep_space_index(space) as isize) as *mut AtomicBaseBool,
            true,
            MEMORY_ORDER_RELEASE,
        );
    }

    pub unsafe fn add_promoted_page(this: *mut Self, chunk: *mut MutablePage) {
        let live_bytes = MutablePage::live_bytes(chunk);
        Heap::increment_promoted_objects_size((*this).heap, live_bytes);
        Heap::increment_young_survivors_counter((*this).heap, live_bytes);
        if !BasePage::is_large(chunk as *const BasePage) {
            Self::prepare_to_be_iterated_promoted_page(this, chunk as *mut NormalPage);
        } else {
            MutablePage::set_concurrent_sweeping_state(chunk, ConcurrentSweepingState::PendingIteration);
        }
        // This method is called only from the main thread while sweeping tasks have
        // not yet started, thus a mutex is not needed.
        VectorMutablePage::push_back(&raw mut (*this).sweeping_list_for_promoted_page_iteration, chunk);
        (*this).promoted_pages_for_iteration_count = (*this).promoted_pages_for_iteration_count.wrapping_add(1);
    }

    pub unsafe fn prepare_to_be_swept_page(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::PendingSweeping);
        let paged_space: *mut PagedSpaceBase = if matches!(space, AllocationSpace::NEW_SPACE) {
            PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap)) as *mut PagedSpaceBase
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let space_index = Self::get_sweep_space_index(space);
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        let sweeping_list = (&raw mut (*this).sweeping_list as *mut VectorNormalPage_2).offset(space_index as isize);
        if !VectorNormalPage_2::empty(sweeping_list) {
            page = *VectorNormalPage_2::back(sweeping_list);
            VectorNormalPage_2::pop_back(sweeping_list);
        }
        if VectorNormalPage_2::empty(sweeping_list) {
            AtomicBaseBool::store(
                (&raw mut (*this).has_sweeping_work as *mut atomic<bool, AtomicBaseBool>)
                    .offset(Self::get_sweep_space_index(space) as isize) as *mut AtomicBaseBool,
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        page
    }

    pub unsafe fn get_promoted_page_safe(this: *mut Self) -> *mut MutablePage {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let mut chunk: *mut MutablePage = std::ptr::null_mut::<MutablePage>();
        if !VectorMutablePage::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration) {
            chunk = *VectorMutablePage::back(&raw mut (*this).sweeping_list_for_promoted_page_iteration);
            VectorMutablePage::pop_back(&raw mut (*this).sweeping_list_for_promoted_page_iteration);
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
        !AtomicBaseBool::load(
            (&raw const (*this).has_sweeping_work as *const atomic<bool, AtomicBaseBool>)
                .offset(Self::get_sweep_space_index(space) as isize) as *const AtomicBaseBool,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn add_swept_page(this: *mut Self, page: *mut NormalPage, identity: AllocationSpace) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        MutablePage::set_concurrent_sweeping_state(page as *mut MutablePage, ConcurrentSweepingState::Done);
        VectorNormalPage_2::push_back(
            (&raw mut (*this).swept_list as *mut VectorNormalPage_2)
                .offset(Self::get_sweep_space_index(identity) as isize),
            page,
        );
        AtomicBaseBool::store(
            (&raw mut (*this).has_swept_pages as *mut atomic<bool, AtomicBaseBool>)
                .offset(Self::get_sweep_space_index(identity) as isize) as *mut AtomicBaseBool,
            true,
            MEMORY_ORDER_RELEASE,
        );
        ConditionVariable::notify_all(&raw mut (*this).cv_page_swept);
    }

    pub unsafe fn should_refill_freelist_for_space(this: *const Self, space: AllocationSpace) -> bool {
        AtomicBaseBool::load(
            (&raw const (*this).has_swept_pages as *const atomic<bool, AtomicBaseBool>)
                .offset(Self::get_sweep_space_index(space) as isize) as *const AtomicBaseBool,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn sweep_empty_new_space_page(this: *mut Self, page: *mut NormalPage) {
        let paged_space: *mut PagedSpaceBase = if FlagValues::STICKY_MARK_BITS.to_bool() {
            Heap::sticky_space((*this).heap) as *mut PagedSpaceBase
        } else {
            PagedNewSpace::paged_space(PagedNewSpace::from(Heap::new_space((*this).heap))) as *mut PagedSpaceBase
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
            SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::trace_id(
                &raw const (*this).minor_sweeping_state,
            )
        } else {
            <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::trace_id(&raw const (*this).major_sweeping_state)
        }
    }
}
