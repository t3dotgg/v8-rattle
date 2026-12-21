// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/sweeper.cc, src/heap/sweeper.h

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, find_wrap_iter, sort_with_comp};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __atomic_ref_base, __cxx_atomic_base_impl, atomic, atomic_ref,
};
use crate::lib::functional::equal_to;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapU32U32;
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{OptionalRwxMemoryWriteScope, optional_3};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_157_VALUE, SOURCE_LOCATION_IMPL_217_VALUE, SOURCE_LOCATION_IMPL_281_VALUE, source_location,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeU32U32;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{check, check_gt};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{
    AccessMode, AllocationSpace, ConcurrencyMode, HeapObjectReferenceType, TAGGED_SIZE, ThreadKind, TrustedPointerMode,
    ZAP_VALUE,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode};
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{CodePageMemoryModificationScopeForDebugging, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, MaybeObjectSize, NewSpaceVisitor};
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
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::map::{Map, ObjectFields, VisitorId};
use crate::src::objects::objects_body_descriptors::EphemeronHashTableBodyDescriptor;
use crate::src::objects::slots::{ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::objects::visitors::ObjectVisitor;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::GarbageCollector, src::copies::base::macros::is_aligned_usize_i32,
    src::heap::base_page::BasePage, src::heap::base_space::BaseSpace,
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
    pub heap: Ptr<Heap>,
    pub marking_state: Ptr<NonAtomicMarkingState>,
    pub mutex: Mutex,
    pub cv_page_swept: ConditionVariable,
    pub swept_list: [vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub sweeping_list:
        [vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub has_sweeping_work: [AtomicBool; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub has_swept_pages: [AtomicBool; Sweeper::NUMBER_OF_SWEEPING_SPACES as usize],
    pub sweeping_list_for_promoted_page_iteration: vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>,
    pub main_thread_local_sweeper: LocalSweeper,
    pub major_sweeping_state: SweeperSweepingState<{ SweepingScope::Major as i32 }>,
    pub minor_sweeping_state: SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>,
    /// The following fields are used for maintaining an order between iterating
    /// promoted pages and sweeping array buffer extensions.
    pub promoted_pages_for_iteration_count: usize,
    pub iterated_promoted_pages_count: atomic<usize, __atomic_base<usize>>,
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
    pub sweeper: Ptr<Sweeper>,
    pub resume_on_exit: bool,
}

impl rt::Destroy for PauseMajorSweepingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseMajorSweepingScope) { PauseMajorSweepingScope::destroy(&*this) }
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
    pub sweeper: Ptr<Sweeper>,
}

impl LocalSweeper {
    #[inline]
    // DCHECK_NOT_NULL(sweeper);
    pub unsafe fn new(sweeper: Ptr<Sweeper>) -> Self { Self { sweeper } }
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
    pub sweeper: Ptr<Sweeper>,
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
    pub unsafe fn in_progress(&self) -> bool { self.in_progress.to_value() }

    #[inline]
    pub unsafe fn concurrent_sweepers(&self) -> Ptr<vector<T, allocator<T>>> { self.concurrent_sweepers.p() }

    #[inline]
    pub unsafe fn trace_id(&self) -> usize { self.trace_id }

    #[inline]
    pub unsafe fn background_trace_id(&self) -> usize { self.background_trace_id }

    pub unsafe fn construct(&self, sweeper: Ptr<Sweeper>) {
        self.m().sweeper = sweeper;
        self.m().in_progress = AtomicBool::from_value(false);
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().concurrent_sweepers = vector::<T, allocator<T>>::new();
        self.m().trace_id = 0;
        self.m().background_trace_id = 0;
        self.m().should_reduce_memory = false;
    }

    pub unsafe fn destroy(&self) {
        // DCHECK(!in_progress);
        // DCHECK(concurrent_sweepers.empty());
        // DCHECK(!has_valid_job());
        self.concurrent_sweepers.destroy();
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn has_valid_job(&self) -> bool { self.job_handle.to_bool() && self.job_handle.is_valid() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn has_active_job(&self) -> bool { self.has_valid_job() && self.job_handle.is_active() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stop_concurrent_sweeping(&self) {
        if self.has_valid_job() {
            self.job_handle.cancel();
        }
    }

    pub unsafe fn initialize_sweeping(&self) {
        // DCHECK(!has_valid_job());
        // DCHECK(!in_progress);
        // DCHECK(concurrent_sweepers.empty());
        // DCHECK_IMPLIES(scope == Sweeper::SweepingScope::Minor, v8_flags.minor_ms);
        // DCHECK_IMPLIES(scope == Sweeper::SweepingScope::Minor, !sweeper->heap->should_reduce_memory());
        self.m().should_reduce_memory =
            SCOPE != SweepingScope::Minor as i32 && self.sweeper.heap.should_reduce_memory();
        self.m().trace_id = (self.sweeper.raw() as usize ^ self.sweeper.heap.tracer().current_epoch() as usize) << 1;
        self.m().background_trace_id = self.trace_id.wrapping_add(1);
    }

    pub unsafe fn start_sweeping(&self) {
        // DCHECK(!has_valid_job());
        // DCHECK(!in_progress);
        // DCHECK(concurrent_sweepers.empty());
        // DCHECK_NE(0, trace_id);
        // DCHECK_NE(0, background_trace_id);
        self.in_progress.assign(true);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn join_sweeping(&self) {
        // DCHECK(in_progress);
        if self.has_valid_job() {
            self.job_handle.join();
        }
    }

    pub unsafe fn finish_sweeping(&self) {
        // DCHECK(in_progress);
        // Sweeping jobs were already joined.
        // DCHECK(!has_valid_job());
        self.concurrent_sweepers.clear();
        self.in_progress.assign(false);
    }
}

impl SweeperSweepingState<{ SweepingScope::Major as i32 }> {
    #[inline]
    pub unsafe fn should_reduce_memory(&self) -> bool { self.should_reduce_memory }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_concurrent_sweeping(&self) {
        // DCHECK(!has_valid_job());
        // DCHECK(in_progress);
        if V8_FLAGS.concurrent_sweeping.to_value() && !self.sweeper.heap.delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>, job = make_unique::<_, unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>>(MajorSweeperJob::new(self.sweeper.heap.isolate(), self.sweeper)));
            let scope_id: ScopeId = if SweepingScope::Major == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            // DCHECK_NE(GCTracer::Scope::MC_SWEEP, scope_id);
            // DCHECK_NE(GCTracer::Scope::MC_BACKGROUND_SWEEPING, scope_id);
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.sweeper.heap.tracer(), scope_id, ThreadKind::Main));
            // DCHECK_IMPLIES(v8_flags.minor_ms, concurrent_sweepers.empty());
            let max_concurrent_sweeper_count =
                MajorSweeperJob::MAX_TASKS.min(V8::get_current_platform().number_of_worker_threads().wrapping_add(1));
            if self.concurrent_sweepers.empty() {
                for _ in 0..max_concurrent_sweeper_count {
                    self.concurrent_sweepers.emplace_back_with_arg::<Ptr<Ptr<Sweeper>>, _>(self.sweeper);
                }
            }
            // DCHECK_EQ(max_concurrent_sweeper_count, concurrent_sweepers.size());
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_157_VALUE.p() }),
                ))
                .0,
            ));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn pause(&self) {
        if !self.job_handle.to_bool() || !self.job_handle.is_valid() {
            return;
        }
        // DCHECK(v8_flags.concurrent_sweeping);
        self.job_handle.cancel();
        self.job_handle.reset::<(), (), (), ()>(Ptr::null());
    }

    pub unsafe fn resume(&self) {
        // DCHECK(in_progress);
        self.job_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                V8::get_current_platform().post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(
                            make_unique::<_, unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>>(
                                MajorSweeperJob::new(self.sweeper.heap.isolate(), self.sweeper),
                            ),
                        )
                        .0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_217_VALUE.p() }),
                ),
            )
            .0,
        ));
    }
}

impl Sweeper {
    #[inline]
    pub unsafe fn major_sweeping_in_progress(&self) -> bool { self.major_sweeping_state.in_progress() }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(&self) -> bool { self.minor_sweeping_state.in_progress() }

    #[inline]
    pub unsafe fn sweeping_in_progress(&self) -> bool {
        self.minor_sweeping_in_progress() || self.major_sweeping_in_progress()
    }

    #[inline]
    pub unsafe fn sweeping_in_progress_for_space(&self, space: AllocationSpace) -> bool {
        if matches!(space, AllocationSpace::NEW_SPACE) {
            return self.minor_sweeping_in_progress();
        }
        self.major_sweeping_in_progress()
    }

    pub const NUMBER_OF_SWEEPING_SPACES: i32 =
        AllocationSpace::LAST_SWEEPABLE_SPACE as i32 - AllocationSpace::FIRST_SWEEPABLE_SPACE as i32 + 1;

    #[inline]
    pub unsafe fn for_all_sweeping_spaces(&self, callback: impl Fn(AllocationSpace) + Copy) {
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
    let mut current_addr = Ptr::new(addr as *mut u32);
    for _ in 0..size_in_tagged {
        __atomic_ref_base::<u32>::store(atomic_ref::new::<4>(current_addr).base, ZAP_TAGGED, MEMORY_ORDER_RELAXED);
        current_addr = current_addr.add(1);
    }
}

pub const ZAP_TAGGED: u32 = ZAP_VALUE as u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMajorSweeper {
    pub sweeper: Ptr<Sweeper>,
    pub local_sweeper: LocalSweeper,
}

impl ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn new(sweeper: Ptr<Sweeper>) -> Self {
        let mut this = Self { sweeper, local_sweeper: rt::room!(LocalSweeper) };
        this.local_sweeper = LocalSweeper::new(this.sweeper);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn concurrent_sweep_space(
        &self,
        identity: AllocationSpace,
        delegate: Ptr<JobDelegate>,
        is_main_thread: bool,
    ) -> bool {
        // DCHECK(IsValidSweepingSpace(identity));
        rt::dcheck!(!matches!(identity, AllocationSpace::NEW_SPACE));
        while !delegate.should_yield() {
            let page = self.sweeper.get_sweeping_page_safe(identity);
            if page.is_null() {
                return true;
            }
            self.local_sweeper.parallel_sweep_page(page, identity, SweepingMode::LazyOrConcurrent, is_main_thread);
        }
        false
    }
}

rt::forward!(ConcurrentMajorSweeper as NewWithZone<Ptr<Sweeper>, false, (), (), (), false>: new(sweeper: Ptr<Sweeper>) -> Self = Self::new);

pub const NEW_SPACE: AllocationSpace = AllocationSpace::NEW_SPACE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMinorSweeper {
    pub sweeper: Ptr<Sweeper>,
    pub local_sweeper: LocalSweeper,
}

impl ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn new(sweeper: Ptr<Sweeper>) -> Self {
        let mut this = Self { sweeper, local_sweeper: rt::room!(LocalSweeper) };
        this.local_sweeper = LocalSweeper::new(this.sweeper);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn concurrent_sweep_space(&self, delegate: Ptr<JobDelegate>, is_main_thread: bool) -> bool {
        // DCHECK(IsValidSweepingSpace(NEW_SPACE));
        while !delegate.should_yield() {
            let page = self.sweeper.get_sweeping_page_safe(NEW_SPACE);
            if page.is_null() {
                return true;
            }
            self.local_sweeper.parallel_sweep_page(page, NEW_SPACE, SweepingMode::LazyOrConcurrent, is_main_thread);
        }
        false
    }

    #[inline]
    pub unsafe fn concurrent_sweep_promoted_pages(&self, delegate: Ptr<JobDelegate>) -> bool {
        if self.local_sweeper.parallel_iterate_promoted_pages_with_delegate(delegate) {
            return true;
        }
        false
    }
}

rt::forward!(ConcurrentMinorSweeper as NewWithZone<Ptr<Sweeper>, false, (), (), (), false>: new(sweeper: Ptr<Sweeper>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MajorSweeperJob {
    pub base: JobTask,
    pub sweeper: Ptr<Sweeper>,
    pub concurrent_sweepers: Ptr<vector<ConcurrentMajorSweeper, allocator<ConcurrentMajorSweeper>>>,
    pub tracer: Ptr<GCTracer>,
    pub trace_id: usize,
}

rt::derives!(MajorSweeperJob, base: JobTask);

impl MajorSweeperJob {
    /// Major sweeping jobs don't sweep new space.
    pub const NUMBER_OF_MAJOR_SWEEPING_SPACES: i32 = Sweeper::NUMBER_OF_SWEEPING_SPACES - 1;

    pub const MAX_TASKS: i32 = Self::NUMBER_OF_MAJOR_SWEEPING_SPACES;

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, sweeper: Ptr<Sweeper>) -> Self {
        let mut this =
            Self { base: JobTask::new(), sweeper, concurrent_sweepers: Ptr::null(), tracer: Ptr::null(), trace_id: 0 };
        this.vptr = Ptr::new(rt::table!(MAJOR_SWEEPER_JOB_VTABLE));
        this.concurrent_sweepers = this.sweeper.major_sweeping_state.concurrent_sweepers();
        this.tracer = isolate.heap_mut().tracer();
        this.trace_id = this.sweeper.major_sweeping_state.background_trace_id();
        // DCHECK_LE(concurrent_sweepers.size(), MAX_TASKS);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MajorSweeperJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::dcheck!(
            !delegate.is_joining_thread()
                || (self.sweeper.heap.is_main_thread()
                    || (!self.sweeper.heap.isolate().is_shared_space_isolate()
                        && self.sweeper.heap.isolate().shared_space_isolate().heap_mut().is_main_thread()))
        );
        self.run_impl(delegate, delegate.is_joining_thread() && self.sweeper.heap.is_main_thread());
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        self.concurrent_sweepers.size().min(worker_count.wrapping_add(
            self.sweeper.concurrent_major_sweeping_page_count().wrapping_add(PAGE_PER_TASK as usize).wrapping_sub(1)
                / PAGE_PER_TASK as usize,
        ))
    }
}

pub const PAGE_PER_TASK: i32 = 2;

#[cfg(not(feature = "libv8.so"))]
impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>, is_main_thread: bool) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.sweeper.heap.isolate()));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MajorSweeperMainThread")
            } else {
                string_view::of(c"MajorSweeperBgThread")
            })
        );
        rt::dcheck!(self.sweeper.major_sweeping_in_progress());
        let offset = delegate.get_task_id() as i32;
        // DCHECK_LT(offset, concurrent_sweepers.size());
        let concurrent_sweeper = self.concurrent_sweepers.index_mut(offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer,
            self.sweeper.get_tracing_scope(AllocationSpace::OLD_SPACE, is_main_thread),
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
            if !concurrent_sweeper.concurrent_sweep_space(space_id, delegate, is_main_thread) {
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorSweeperJob {
    pub base: JobTask,
    pub sweeper: Ptr<Sweeper>,
    pub concurrent_sweepers: Ptr<vector<ConcurrentMinorSweeper, allocator<ConcurrentMinorSweeper>>>,
    pub tracer: Ptr<GCTracer>,
    pub trace_id: usize,
}

rt::derives!(MinorSweeperJob, base: JobTask);

impl MinorSweeperJob {
    pub const MAX_TASKS: i32 = 1;

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, sweeper: Ptr<Sweeper>) -> Self {
        let mut this =
            Self { base: JobTask::new(), sweeper, concurrent_sweepers: Ptr::null(), tracer: Ptr::null(), trace_id: 0 };
        this.vptr = Ptr::new(rt::table!(MINOR_SWEEPER_JOB_VTABLE));
        this.concurrent_sweepers = this.sweeper.minor_sweeping_state.concurrent_sweepers();
        this.tracer = isolate.heap_mut().tracer();
        this.trace_id = this.sweeper.minor_sweeping_state.background_trace_id();
        // DCHECK_LE(concurrent_sweepers.size(), MAX_TASKS);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MinorSweeperJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::dcheck!(
            !delegate.is_joining_thread()
                || (self.sweeper.heap.is_main_thread()
                    || (!self.sweeper.heap.isolate().is_shared_space_isolate()
                        && self.sweeper.heap.isolate().shared_space_isolate().heap_mut().is_main_thread()))
        );
        self.run_impl(delegate, delegate.is_joining_thread() && self.sweeper.heap.is_main_thread());
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        self.concurrent_sweepers.size().min(
            worker_count.wrapping_add(
                self.sweeper
                    .concurrent_minor_sweeping_page_count()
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
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>, is_main_thread: bool) {
        rt::dcheck!(self.sweeper.minor_sweeping_in_progress());
        let offset = delegate.get_task_id() as i32;
        // DCHECK_LT(offset, concurrent_sweepers.size());
        let concurrent_sweeper = self.concurrent_sweepers.index_mut(offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer,
            self.sweeper.get_tracing_scope(AllocationSpace::NEW_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.sweeper.heap.isolate()));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MinorSweeperMainThread")
            } else {
                string_view::of(c"MinorSweeperBgThread")
            })
        );
        if !concurrent_sweeper.concurrent_sweep_space(delegate, is_main_thread) {
            return;
        }
        concurrent_sweeper.concurrent_sweep_promoted_pages(delegate);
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper> {
    pub unsafe fn start_concurrent_sweeping(&self) {
        // DCHECK(!has_valid_job());
        // DCHECK(in_progress);
        if V8_FLAGS.concurrent_sweeping.to_value() && !self.sweeper.heap.delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>, job = make_unique::<_, unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>>(MinorSweeperJob::new(self.sweeper.heap.isolate(), self.sweeper)));
            let scope_id: ScopeId = if SweepingScope::Minor == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            // DCHECK_NE(GCTracer::Scope::MC_SWEEP, scope_id);
            // DCHECK_NE(GCTracer::Scope::MC_BACKGROUND_SWEEPING, scope_id);
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.sweeper.heap.tracer(), scope_id, ThreadKind::Main));
            // DCHECK_IMPLIES(v8_flags.minor_ms, concurrent_sweepers.empty());
            let max_concurrent_sweeper_count =
                MinorSweeperJob::MAX_TASKS.min(V8::get_current_platform().number_of_worker_threads().wrapping_add(1));
            if self.concurrent_sweepers.empty() {
                for _ in 0..max_concurrent_sweeper_count {
                    self.concurrent_sweepers.emplace_back_with_arg::<Ptr<Ptr<Sweeper>>, _>(self.sweeper);
                }
            }
            // DCHECK_EQ(max_concurrent_sweeper_count, concurrent_sweepers.size());
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_281_VALUE.p() }),
                ))
                .0,
            ));
        }
    }
}

impl LocalSweeper {
    /// Returns true if any swept pages can be allocated on.
    pub unsafe fn parallel_sweep_space(
        &self,
        identity: AllocationSpace,
        sweeping_mode: SweepingMode,
        is_main_thread: bool,
        max_pages: u32,
    ) -> bool {
        let mut pages_swept: u32 = 0;
        let mut found_usable_pages = false;
        let mut page: Ptr<NormalPage> = Ptr::null();
        while !({
            page = self.sweeper.get_sweeping_page_safe(identity);
            page
        })
        .is_null()
        {
            self.parallel_sweep_page(page, identity, sweeping_mode, is_main_thread);
            if !page.never_allocate_on_chunk() {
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
        &self,
        page: Ptr<NormalPage>,
        identity: AllocationSpace,
        sweeping_mode: SweepingMode,
        is_main_thread: bool,
    ) {
        // DCHECK(IsValidSweepingSpace(identity));
        rt::dcheck!(!MutablePage::sweeping_done(&*page));
        let _guard = rt::scoped(MutexGuard::from_mutex(page.mutex()));
        rt::dcheck!(!MutablePage::sweeping_done(&*page));
        rt::dcheck!(matches!(MutablePage::concurrent_sweeping_state(&*page), ConcurrentSweepingState::PendingSweeping));
        page.set_concurrent_sweeping_state(ConcurrentSweepingState::InProgress);
        let free_space_treatment_mode: FreeSpaceTreatmentMode = if should_zap_garbage() {
            FreeSpaceTreatmentMode::ZapFreeSpace
        } else {
            FreeSpaceTreatmentMode::IgnoreFreeSpace
        };
        // DCHECK_IMPLIES(identity == NEW_SPACE, !sweeper->minor_sweeping_state.should_reduce_memory());
        self.sweeper.raw_sweep(
            page,
            free_space_treatment_mode,
            sweeping_mode,
            if matches!(identity, AllocationSpace::NEW_SPACE) {
                false
            } else {
                self.sweeper.major_sweeping_state.should_reduce_memory()
            },
            is_main_thread,
        );
        self.sweeper.add_swept_page(page, identity);
        rt::dcheck!(MutablePage::sweeping_done(&*page));
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_impl(
        &self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        if !self.sweeper.sweeping_in_progress() {
            return true;
        }
        if !self.sweeper.is_iterating_promoted_pages() {
            return true;
        }
        if !self.parallel_iterate_promoted_pages_impl(should_yield_callback) {
            return false;
        }
        let _guard = rt::scoped(MutexGuard::new(self.sweeper.promoted_pages_iteration_notification_mutex.p()));
        // Check again that iteration is not yet finished.
        if !self.sweeper.is_iterating_promoted_pages() {
            return true;
        }
        if should_yield_callback() {
            return false;
        }
        self.sweeper
            .promoted_pages_iteration_notification_variable
            .wait(self.sweeper.promoted_pages_iteration_notification_mutex.p());
        true
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_impl_2(
        &self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        if !self.sweeper.sweeping_in_progress() {
            return true;
        }
        if !self.sweeper.is_iterating_promoted_pages() {
            return true;
        }
        if !self.parallel_iterate_promoted_pages_impl_2(should_yield_callback) {
            return false;
        }
        let _guard = rt::scoped(MutexGuard::new(self.sweeper.promoted_pages_iteration_notification_mutex.p()));
        // Check again that iteration is not yet finished.
        if !self.sweeper.is_iterating_promoted_pages() {
            return true;
        }
        if should_yield_callback() {
            return false;
        }
        self.sweeper
            .promoted_pages_iteration_notification_variable
            .wait(self.sweeper.promoted_pages_iteration_notification_mutex.p());
        true
    }

    pub unsafe fn parallel_iterate_promoted_pages_impl(&self, should_yield_callback: impl Fn() -> bool + Copy) -> bool {
        while !should_yield_callback() {
            let chunk = self.sweeper.get_promoted_page_safe();
            if chunk.is_null() {
                return true;
            }
            self.parallel_iterate_promoted_page(chunk);
        }
        false
    }

    pub unsafe fn parallel_iterate_promoted_pages_impl_2(
        &self,
        should_yield_callback: impl Fn() -> bool + Copy,
    ) -> bool {
        loop {
            let chunk = self.sweeper.get_promoted_page_safe();
            if chunk.is_null() {
                return true;
            }
            self.parallel_iterate_promoted_page(chunk);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Intended to be called either with a JobDelegate from a job. Returns true
    /// if iteration is finished.
    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_with_delegate(
        &self,
        delegate: Ptr<JobDelegate>,
    ) -> bool {
        self.contribute_and_wait_for_promoted_pages_iteration_impl(move || delegate.should_yield())
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration(&self) -> bool {
        self.contribute_and_wait_for_promoted_pages_iteration_impl_2(|| -> bool { false })
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn parallel_iterate_promoted_pages_with_delegate(&self, delegate: Ptr<JobDelegate>) -> bool {
        self.parallel_iterate_promoted_pages_impl(move || delegate.should_yield())
    }

    pub unsafe fn parallel_iterate_promoted_pages(&self) -> bool {
        self.parallel_iterate_promoted_pages_impl_2(|| -> bool { false })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromotedPageRecordMigratedSlotVisitor {
    pub base: NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
    pub host_chunk: Ptr<MemoryChunk>,
    pub host_page: Ptr<MutablePage>,
    pub ephemeron_remembered_set: Ptr<EphemeronRememberedSet>,
}

rt::derives!(PromotedPageRecordMigratedSlotVisitor, base: NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>);

impl PromotedPageRecordMigratedSlotVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { NewSpaceVisitor::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(host_page: Ptr<MutablePage>) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<Self>::from_promoted_page_record_migrated_slot_visitor(host_page.heap().isolate()),
            host_chunk: host_page.chunk_mut(),
            host_page,
            ephemeron_remembered_set: host_page.heap().ephemeron_remembered_set(),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PROMOTED_PAGE_RECORD_MIGRATED_SLOT_VISITOR_VTABLE));
        rt::dcheck!(
            matches!(BasePage::owner_identity(&*host_page), AllocationSpace::OLD_SPACE)
                || matches!(BasePage::owner_identity(&*host_page), AllocationSpace::LO_SPACE)
        );
        this
    }

    #[inline]
    pub unsafe fn process(&self, object: TaggedHeapObject) {
        let map = object.map();
        if matches!(Map::object_fields_from(map.visitor_id()), ObjectFields::DataOnly) {
            return;
        }
        self.visit_map_promoted_page_record_migrated_slot_visitor(map, object);
    }

    #[inline(always)]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        self.visit_object_impl_map(host, host.map(), host.map_slot().address());
    }

    #[inline(always)]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        self.visit_pointers_impl_compressed_object_slot(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        self.visit_pointers_impl_compressed_maybe_object_slot(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers_impl_compressed_object_slot(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        self.visit_pointers_impl_compressed_maybe_object_slot(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_js_array_buffer(
        &self,
        map: Tagged<Map>,
        object: Tagged<JSArrayBuffer>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let extension = object.extension();
        if !extension.is_null() {
            extension.young_mark_promoted();
        }
        HeapVisitor::<Self>::visit_js_array_buffer(self, map, object, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        &self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        self.visit_map_pointer_if_needed_3::<{ VisitorId::VisitEphemeronHashTable as u32 }>(table.base);
        rt::scoped!(FlatHashSetI32Allocator, indices = FlatHashSetI32Allocator::new());
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let value_slot = table.raw_field_of_element_at(ObjectHashTableBase::<
                    EphemeronHashTable,
                    EphemeronHashTableShape,
                >::entry_to_value_index(i) as u32);
                self.visit_pointer(table.base, value_slot);
                let key_slot = table.raw_field_of_element_at(
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                        { ENTRY_SIZE },
                        { ELEMENTS_START_INDEX },
                    >(i) as u32,
                );
                let key = key_slot.acquire_load();
                let mut key_object = TaggedHeapObject::new();
                if !key.get_heap_object_with_result_strong(key_object.p()) {
                    break 'next;
                }
                // With sticky mark-bits we don't need to update the remembered set for
                // just promoted objects, since everything is promoted.
                if !FlagValues::STICKY_MARK_BITS.to_value() && HeapLayout::in_young_generation_heap_object(key_object) {
                    raw_hash_set_2::<FlatHashSetPolicy<i32>>::insert::<i32, i32, Hash<i32>>(&indices, i.as_int());
                }
            }
            begin.inc();
        }
        if !raw_hash_set_2::<FlatHashSetPolicy<i32>>::empty(&indices) {
            self.ephemeron_remembered_set.record_ephemeron_key_writes(
                table,
                Ptr::to(
                    &mut rt::scoped(FlatHashSetI32Allocator::new_move::<true, i32, Hash<i32>, equal_to<i32>, true>(
                        indices.p(),
                    ))
                    .0,
                ),
            );
        }
        EphemeronHashTableBodyDescriptor::size_of(map, table.base) as usize
    }

    /// Entries that are skipped for recording.
    #[inline]
    pub unsafe fn visit_external_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline]
    pub unsafe fn visit_internal_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline(always)]
    pub unsafe fn visit_object_impl_map(&self, host: TaggedHeapObject, object: Tagged<Map>, slot: usize) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.base.base.get_heap_object_with_result_strong(value_heap_object.p()) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_value() && value_chunk.in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(self.host_page, (*self.host_chunk).offset(slot));
        } else if value_chunk.in_writable_shared_space() {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(self.host_page, (*self.host_chunk).offset(slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_impl_object(&self, host: TaggedHeapObject, object: TaggedObject, slot: usize) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.get_heap_object_with_result_strong(value_heap_object.p()) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_value() && value_chunk.in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(self.host_page, (*self.host_chunk).offset(slot));
        } else if value_chunk.in_writable_shared_space() {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(self.host_page, (*self.host_chunk).offset(slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_object_impl_maybe_object(
        &self,
        host: TaggedHeapObject,
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot: usize,
    ) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !object.get_heap_object_with_result_weak(value_heap_object.p()) {
            return;
        }
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::STICKY_MARK_BITS.to_value() && value_chunk.in_young_generation() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(self.host_page, (*self.host_chunk).offset(slot));
        } else if value_chunk.in_writable_shared_space() {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(self.host_page, (*self.host_chunk).offset(slot));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            let target = slot.relaxed_load(self.cage_base());
            self.visit_object_impl_maybe_object(host, target, slot.address());
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            let target = slot.relaxed_load_with_cage_base(self.cage_base());
            self.visit_object_impl_object(host, target, slot.address());
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>)
                .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
        visit_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>)
                .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>)
                .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            (*p0).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            (*p0).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
    },
},));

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
    heap: Ptr<Heap>,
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
        rt::local!(mut free_space = WritableFreeSpace::for_non_executable_memory(dead_start, free_size));
        heap.create_filler_object_at_background(free_space.p());
    }
}

impl LocalSweeper {
    pub unsafe fn parallel_iterate_promoted_page(&self, page: Ptr<MutablePage>) {
        // DCHECK(v8_flags.minor_ms);
        rt::dcheck!(!BasePage::is_black_allocated(&*page));
        rt::dcheck!(!page.is_null());
        let _guard = rt::scoped(MutexGuard::from_mutex(page.mutex()));
        rt::dcheck!(!page.sweeping_done());
        rt::dcheck!(matches!(page.concurrent_sweeping_state(), ConcurrentSweepingState::PendingIteration));
        page.set_concurrent_sweeping_state(ConcurrentSweepingState::InProgress);
        let record_visitor = PromotedPageRecordMigratedSlotVisitor::new(page);
        let is_large_page = page.is_large();
        if is_large_page {
            rt::dcheck!(matches!(BasePage::owner_identity(&*page), AllocationSpace::LO_SPACE));
            record_visitor.process(sbx_cast_ptr::<LargePage, _, CastTraitsLargePage>(page).get_object());
            page.release_slot_set(RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        } else {
            rt::dcheck!(matches!(BasePage::owner_identity(&*page), AllocationSpace::OLD_SPACE));
            rt::dcheck!(!BasePage::is_evacuation_candidate(&*page));
            let zapping_mode = should_zap_dead_objects_on_page();
            let mut dead_start = page.area_start();
            let range = LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::new(page.cast());
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let pair { first: object, second: size } = begin.deref();
                record_visitor.process(object);
                if !matches!(zapping_mode, ZappingMode::None) {
                    let dead_end = object.address();
                    zap_dead_objects_in_range(self.sweeper.heap, dead_start, dead_end, zapping_mode);
                    dead_start = dead_end.wrapping_add(*size.value_mut() as usize);
                }
                begin.inc();
            }
            if !matches!(zapping_mode, ZappingMode::None) {
                zap_dead_objects_in_range(self.sweeper.heap, dead_start, page.area_end(), zapping_mode);
            }
        }
        page.clear_liveness();
        self.sweeper.notify_promoted_page_iteration_finished(page);
        rt::dcheck!(page.sweeping_done());
    }
}

impl Sweeper {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().marking_state = self.heap.non_atomic_marking_state();
        self.mutex.construct();
        self.cv_page_swept.construct();
        rt::construct_array(
            self.swept_list.p().cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>(),
            rt::len(self.swept_list.p()),
            |e_1| *e_1.m() = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new(),
        );
        rt::construct_array(
            self.sweeping_list.p().cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>(),
            rt::len(self.sweeping_list.p()),
            |e_2| *e_2.m() = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new(),
        );
        self.m().has_sweeping_work = [
            AtomicBool::from_value(false),
            AtomicBool::new(),
            AtomicBool::new(),
            AtomicBool::new(),
            AtomicBool::new(),
            AtomicBool::new(),
        ];
        self.m().has_swept_pages = [
            AtomicBool::from_value(false),
            AtomicBool::new(),
            AtomicBool::new(),
            AtomicBool::new(),
            AtomicBool::new(),
            AtomicBool::new(),
        ];
        self.m().sweeping_list_for_promoted_page_iteration =
            vector::<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>::new();
        self.m().main_thread_local_sweeper = LocalSweeper::new(self.p());
        self.major_sweeping_state.construct(self.p());
        self.minor_sweeping_state.construct(self.p());
        self.m().promoted_pages_for_iteration_count = 0;
        self.m().iterated_promoted_pages_count = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.promoted_pages_iteration_notification_mutex.construct();
        self.promoted_pages_iteration_notification_variable.construct();
        self.m().promoted_page_iteration_in_progress = AtomicBool::from_value(false);
    }

    pub unsafe fn destroy(&self) {
        self.promoted_pages_iteration_notification_variable.destroy();
        self.promoted_pages_iteration_notification_mutex.destroy();
        self.minor_sweeping_state.destroy();
        self.major_sweeping_state.destroy();
        self.sweeping_list_for_promoted_page_iteration.destroy();
        rt::destroy_array(
            self.sweeping_list.p().cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>(),
            rt::len(self.sweeping_list.p()),
        );
        rt::destroy_array(
            self.swept_list.p().cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>(),
            rt::len(self.swept_list.p()),
        );
        self.cv_page_swept.destroy();
        self.mutex.destroy();
    }

    pub unsafe fn tear_down(&self) {
        self.minor_sweeping_state.stop_concurrent_sweeping();
        self.major_sweeping_state.stop_concurrent_sweeping();
    }

    pub unsafe fn initialize_major_sweeping(&self) { self.major_sweeping_state.initialize_sweeping(); }

    pub unsafe fn initialize_minor_sweeping(&self) { self.minor_sweeping_state.initialize_sweeping(); }
}

#[inline(always)]
pub unsafe fn compare_pages_for_sweeping_order(a: Ptr<NormalPage>, b: Ptr<NormalPage>) -> bool {
    // Prioritize pages that can be allocated on.
    if a.never_allocate_on_chunk() != b.never_allocate_on_chunk() {
        return a.never_allocate_on_chunk();
    }
    // We sort in descending order of live bytes, i.e., ascending order of
    // free bytes, because get_sweeping_page_safe returns pages in reverse order.
    // This works automatically for black allocated pages, since we set live bytes
    // for them to the area size.
    a.live_bytes() > b.live_bytes()
}

pub unsafe fn compare_pages_for_sweeping_order_plain(p0: *const NormalPage, p1: *const NormalPage) -> bool {
    compare_pages_for_sweeping_order(Ptr::new(p0), Ptr::new(p1))
}

impl Sweeper {
    /// After calling this function sweeping is considered to be in progress
    /// and the main thread can sweep lazily, but the background sweeper tasks
    /// are not running yet.
    pub unsafe fn start_major_sweeping(&self) {
        rt::dcheck!(matches!(self.heap.tracer().get_current_collector(), GarbageCollector::MARK_COMPACTOR));
        rt::dcheck!(!self.minor_sweeping_in_progress());
        self.major_sweeping_state.start_sweeping();
        self.for_all_sweeping_spaces(move |space: AllocationSpace| {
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
                Ptr<Ptr<NormalPage>>,
                _,
                _,
                __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<NormalPage>>>>,
            >(
                self.sweeping_list
                    .p()
                    .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                    .offset(space_index as isize)
                    .begin_mut(),
                self.sweeping_list
                    .p()
                    .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                    .offset(space_index as isize)
                    .end_mut(),
                Some(compare_pages_for_sweeping_order_plain),
            );
        });
    }

    pub unsafe fn start_minor_sweeping(&self) {
        rt::dcheck!(matches!(self.heap.tracer().get_current_collector(), GarbageCollector::MINOR_MARK_SWEEPER));
        self.minor_sweeping_state.start_sweeping();
        let new_space_index = Self::get_sweep_space_index(NEW_SPACE);
        sort_with_comp::<
            _,
            Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
            Ptr<Ptr<NormalPage>>,
            _,
            _,
            __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<NormalPage>>>>,
        >(
            self.sweeping_list
                .p()
                .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                .offset(new_space_index as isize)
                .begin_mut(),
            self.sweeping_list
                .p()
                .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                .offset(new_space_index as isize)
                .end_mut(),
            Some(compare_pages_for_sweeping_order_plain),
        );
    }
}

pub unsafe fn should_update_remembered_sets(heap: Ptr<Heap>) -> bool {
    rt::dcheck!(0 == heap.new_lo_space().size());
    if FlagValues::STICKY_MARK_BITS.to_value() {
        // TODO(333906585): Update OLD_TO_SHARED remembered set for promoted
        // objects.
        return false;
    }
    if heap.new_space().size() > 0 {
        // Keep track of OLD_TO_NEW slots
        return true;
    }
    // TODO(v8:12612): OLD_TO_SHARED is not really needed on the main isolate and
    // this condition should only apply to client isolates.
    if heap.isolate().has_shared_space() {
        // Keep track of OLD_TO_SHARED slots
        return true;
    }
    false
}

impl Sweeper {
    pub unsafe fn start_major_sweeper_tasks(&self) {
        // DCHECK_IMPLIES(v8_flags.minor_ms, GarbageCollector::MARK_COMPACTOR ==
        //     heap->tracer()->get_current_collector());
        rt::dcheck!(!self.minor_sweeping_in_progress());
        // DCHECK(!promoted_page_iteration_in_progress);
        rt::dcheck!(0 == self.promoted_pages_for_iteration_count);
        self.major_sweeping_state.start_concurrent_sweeping();
    }
}

pub unsafe fn zap_dead_objects_on_page(heap: Ptr<Heap>, p: Ptr<NormalPage>) {
    let zapping_mode = should_zap_dead_objects_on_page();
    if matches!(zapping_mode, ZappingMode::None) {
        return;
    }
    let mut dead_start = p.area_start();
    // Iterate over the page using the live objects.
    let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let pair { first: object, second: size } = begin.deref();
        let dead_end = object.address();
        zap_dead_objects_in_range(heap, dead_start, dead_end, zapping_mode);
        dead_start = dead_end.wrapping_add(*size.value_mut() as usize);
        begin.inc();
    }
    zap_dead_objects_in_range(heap, dead_start, p.area_end(), zapping_mode);
}

pub unsafe fn clear_promoted_pages(heap: Ptr<Heap>, pages: Ptr<vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>>) {
    // DCHECK(v8_flags.minor_ms);
    for page in rt::values(pages.begin_mut().__i, pages.end_mut().__i) {
        rt::dcheck!(!page.sweeping_done());
        rt::dcheck!(matches!(page.concurrent_sweeping_state(), ConcurrentSweepingState::PendingIteration));
        if !page.is_large() {
            zap_dead_objects_on_page(heap, page.cast());
        }
        page.clear_liveness();
        page.set_concurrent_sweeping_state(ConcurrentSweepingState::Done);
    }
}

impl Sweeper {
    pub unsafe fn start_minor_sweeper_tasks(&self) {
        // DCHECK(v8_flags.minor_ms);
        rt::dcheck!(matches!(self.heap.tracer().get_current_collector(), GarbageCollector::MINOR_MARK_SWEEPER));
        // DCHECK(!promoted_page_iteration_in_progress);
        rt::scoped!(
            vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>,
            promoted_pages_for_clearing = vector::<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>::new()
        );
        if self.promoted_pages_for_iteration_count > 0 {
            if should_update_remembered_sets(self.heap) {
                AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                    &self.promoted_page_iteration_in_progress,
                    true,
                    MEMORY_ORDER_RELEASE,
                );
            } else {
                promoted_pages_for_clearing.swap(self.sweeping_list_for_promoted_page_iteration.p());
                // DCHECK(sweeping_list_for_promoted_page_iteration.empty());
                self.m().promoted_pages_for_iteration_count = 0;
            }
        }
        self.minor_sweeping_state.start_concurrent_sweeping();
        clear_promoted_pages(self.heap, Ptr::to(&mut rt::scoped(vector::new_copy(promoted_pages_for_clearing.p())).0));
    }

    pub unsafe fn get_swept_page_safe(&self, space: Ptr<PagedSpaceBase>) -> Ptr<NormalPage> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let list = self
            .swept_list
            .p()
            .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
            .offset(Self::get_sweep_space_index(space.identity()) as isize);
        let mut page: Ptr<NormalPage> = Ptr::null();
        if !list.empty() {
            page = *list.back_mut();
            list.pop_back();
        }
        if list.empty() {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &*self
                    .has_swept_pages
                    .p()
                    .cast::<AtomicBool>()
                    .offset(Self::get_sweep_space_index(space.identity()) as isize),
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        page
    }

    pub unsafe fn get_all_swept_pages_safe(
        &self,
        ret: Ptr<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>,
        space: Ptr<PagedSpaceBase>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        *ret.m() = vector::new();
        let _list = rt::guard(ret);
        ret.swap(
            self.swept_list
                .p()
                .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                .offset(Self::get_sweep_space_index(space.identity()) as isize),
        );
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &*self
                .has_swept_pages
                .p()
                .cast::<AtomicBool>()
                .offset(Self::get_sweep_space_index(space.identity()) as isize),
            false,
            MEMORY_ORDER_RELEASE,
        );
        core::mem::forget(_list);
    }

    /// Finishes all major sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_major_jobs(&self) {
        if !self.major_sweeping_in_progress() {
            return;
        }
        {
            let is_main_thread = self.heap.is_main_thread();
            rt::dcheck!(!!is_main_thread || self.heap.isolate().shared_space_isolate().heap_mut().is_main_thread());
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                if is_main_thread { ScopeId::MC_SWEEP } else { ScopeId::MC_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            self.for_all_sweeping_spaces(move |space: AllocationSpace| {
                if matches!(space, AllocationSpace::NEW_SPACE) {
                    return;
                }
                self.main_thread_local_sweeper.parallel_sweep_space(
                    space,
                    SweepingMode::LazyOrConcurrent,
                    is_main_thread,
                    u32::MAX,
                );
            });
        }
        // Join all concurrent tasks.
        self.major_sweeping_state.join_sweeping();
        // All jobs are done but we still remain in sweeping state here.
        rt::dcheck!(self.major_sweeping_in_progress());
        self.for_all_sweeping_spaces(move |space: AllocationSpace| {
            if matches!(space, AllocationSpace::NEW_SPACE) {
                return;
            }
            check!(
                self.sweeping_list
                    .p()
                    .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                    .offset(Self::get_sweep_space_index(space) as isize)
                    .empty(),
                c"sweeping_list_[GetSweepSpaceIndex(space)].empty()"
            );
            rt::dcheck!(self.is_sweeping_done_for_space(space));
        });
    }

    /// Finishes all major sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn ensure_major_completed(&self) {
        rt::dcheck!(self.heap.is_main_thread());
        // If sweeping is not completed or not running at all, we try to complete it
        // here.

        if self.minor_sweeping_in_progress() {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MINOR_MS_COMPLETE_SWEEPING,
                ThreadKind::Main,
            ));
            // TODO(40096225): When finalizing sweeping for a starting a new major GC,
            // OLD_TO_NEW is no longer needed. If this is the main isolate, we could
            // cancel promoted page iteration instead of finishing it.
            self.ensure_minor_completed();
        }
        if self.major_sweeping_in_progress() {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_COMPLETE_SWEEPING,
                ThreadKind::Main,
            ));
            // Discard all pooled pages on memory-reducing GCs.
            if self.major_sweeping_state.should_reduce_memory() {
                self.heap.memory_allocator_mut().release_pooled_chunks_immediately();
            }
            self.finish_major_jobs();
            self.major_sweeping_state.finish_sweeping();
            // Sweeping should not add pages to the pool.
            rt::dcheck!(
                !self.major_sweeping_state.should_reduce_memory()
                    || self.heap.memory_allocator_mut().get_pooled_chunks_count() == 0
            );
        }
    }

    /// Finishes all minor sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_minor_jobs(&self) {
        if !self.minor_sweeping_in_progress() {
            return;
        }
        {
            let is_main_thread = self.heap.is_main_thread();
            rt::dcheck!(!!is_main_thread || self.heap.isolate().shared_space_isolate().heap_mut().is_main_thread());
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                if is_main_thread { ScopeId::MINOR_MS_SWEEP } else { ScopeId::MINOR_MS_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            self.main_thread_local_sweeper.parallel_sweep_space(
                NEW_SPACE,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
                u32::MAX,
            );
            // Array buffer sweeper may have grabbed a page for iteration to contribute.
            // Wait until it has finished iterating.
            self.main_thread_local_sweeper.contribute_and_wait_for_promoted_pages_iteration();
        }
        // Join all concurrent tasks.
        self.minor_sweeping_state.join_sweeping();
        // All jobs are done but we still remain in sweeping state here.
        rt::dcheck!(self.minor_sweeping_in_progress());
        check!(
            self.sweeping_list
                .p()
                .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                .offset(Self::get_sweep_space_index(NEW_SPACE) as isize)
                .empty(),
            c"sweeping_list_[GetSweepSpaceIndex(kNewSpace)].empty()"
        );
        rt::dcheck!(self.is_sweeping_done_for_space(NEW_SPACE));
        // DCHECK_EQ(promoted_pages_for_iteration_count, iterated_promoted_pages_count);
        check!(
            self.sweeping_list_for_promoted_page_iteration.empty(),
            c"sweeping_list_for_promoted_page_iteration_.empty()"
        );
    }

    /// Finishes all minor sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn ensure_minor_completed(&self) {
        if !self.minor_sweeping_in_progress() {
            return;
        }
        // DCHECK(!minor_sweeping_state.should_reduce_memory());
        self.finish_minor_jobs();
        self.minor_sweeping_state.finish_sweeping();
        self.m().promoted_pages_for_iteration_count = 0;
        self.iterated_promoted_pages_count.assign(0);
    }

    pub unsafe fn are_minor_sweeper_tasks_running(&self) -> bool { self.minor_sweeping_state.has_active_job() }

    pub unsafe fn are_major_sweeper_tasks_running(&self) -> bool { self.major_sweeping_state.has_active_job() }

    pub unsafe fn using_major_sweeper_tasks(&self) -> bool { self.major_sweeping_state.has_valid_job() }

    /// Helper function for raw_sweep. Depending on the FreeListRebuildingMode and
    /// FreeSpaceTreatmentMode this function may add the free memory to a free
    /// list, make the memory iterable, clear it, and return the free memory to
    /// the operating system.
    #[inline(always)]
    pub unsafe fn free_and_process_freed_memory(
        &self,
        free_start: usize,
        free_end: usize,
        page: Ptr<NormalPage>,
        space: Ptr<Space>,
        free_space_treatment_mode: FreeSpaceTreatmentMode,
        should_reduce_memory: bool,
    ) -> usize {
        check_gt!(free_end, free_start, c"free_end > free_start");
        let size = free_end.wrapping_sub(free_start);
        if matches!(free_space_treatment_mode, FreeSpaceTreatmentMode::ZapFreeSpace) {
            rt::object!(
                memory_modification_scope = CodePageMemoryModificationScopeForDebugging::construct(page.cast())
            );
            atomic_zap_block(free_start, size);
        }
        let freed_bytes = space.cast::<PagedSpaceBase>().free_during_sweep(free_start, size);
        if should_reduce_memory {
            self.zero_or_discard_unused_memory(page, free_start, size);
        }
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // Clear the bitmap, since fillers or slack may still be marked from black
            // allocation.
            page.marking_bitmap_mut().clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
                MarkingBitmap::address_to_index(free_start),
                MarkingBitmap::address_to_index(free_end),
            );
        }
        freed_bytes
    }

    pub unsafe fn compute_discard_memory_area(start: usize, end: usize) -> optional_3<AddressRegion> {
        let page_size = MemoryAllocator::get_commit_page_size() as usize;
        let discard_start = round_up_usize(start, page_size as isize);
        let discard_end = round_down_usize(end, page_size as isize);
        if discard_start < discard_end {
            optional_3::from_value(AddressRegion::with_address(discard_start, discard_end.wrapping_sub(discard_start)))
        } else {
            optional_3::<AddressRegion>::new()
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn zero_or_discard_unused_memory(&self, page: Ptr<NormalPage>, addr: usize, size: usize) {
        if size < size_of::<FreeSpace>() {
            return;
        }
        let unused_start = addr.wrapping_add(size_of::<FreeSpace>());
        rt::dcheck!(BasePage::contains_limit(&*page, unused_start));
        let unused_end = addr.wrapping_add(size);
        rt::dcheck!(BasePage::contains_limit(&*page, unused_end));
        rt::scoped!(OptionalRwxMemoryWriteScope, scope = OptionalRwxMemoryWriteScope::new());
        if page.is_executable() {
            scope.emplace_with_arg::<Ptr<[i8; 27]>, [i8; 27], ()>(Ptr::new(rt::literal(
                b"For zeroing unused memory.\0",
            )));
        }
        let discard_area = Self::compute_discard_memory_area(unused_start, unused_end);
        let discard_empty_pages = true;
        if discard_empty_pages && discard_area.to_bool_2() {
            let page_allocator = self.heap.memory_allocator_mut().page_allocator(page.owner_identity());
            check!(page_allocator.dyn_discard_system_pages(Ptr::new(discard_area.begin() as *mut rt::c_void), discard_area.size()), c"page_allocator->DiscardSystemPages( reinterpret_cast<void*>(discard_area->begin()), discard_area->size())");
            if V8_FLAGS.zero_unused_memory.to_value() {
                // Now zero unused memory right before and after the discarded OS pages to
                // help with OS page compression.
                rt::memset(
                    Ptr::new(unused_start as *mut rt::c_void),
                    0i32,
                    discard_area.begin().wrapping_sub(unused_start),
                );
                rt::memset(
                    Ptr::new(discard_area.end() as *mut rt::c_void),
                    0i32,
                    unused_end.wrapping_sub(discard_area.end()),
                );
            }
        } else if V8_FLAGS.zero_unused_memory.to_value() {
            // Unused memory does not span a full OS page. Simply clear all of the
            // unused memory. This helps with OS page compression.
            rt::memset(Ptr::new(unused_start as *mut rt::c_void), 0i32, unused_end.wrapping_sub(unused_start));
        }
    }

    /// Helper function for raw_sweep. Handle remembered set entries in the freed
    /// memory which require clearing.
    #[inline(always)]
    pub unsafe fn cleanup_remembered_set_entries_for_freed_memory(
        &self,
        free_start: usize,
        free_end: usize,
        page: Ptr<NormalPage>,
        record_free_ranges: bool,
        free_ranges_map: Ptr<MapU32U32>,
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
                page.cast(),
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::remove_range(
                page.cast(),
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            // While we only add old-to-old slots on live objects, we can still end up
            // with old-to-old slots in free memory with e.g. right-trimming of objects.
            RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::remove_range(
                page.cast(),
                free_start,
                free_end,
                EmptyBucketMode::KEEP_EMPTY_BUCKETS,
            );
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_TRUSTED as u32 }>::remove_range(
                page.cast(),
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
            page.cast(),
            free_start,
            free_end,
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::remove_range(
            page.cast(),
            free_start,
            free_end,
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        if record_free_ranges {
            let chunk = page.chunk_mut();
            free_ranges_map.insert_pair_pair::<TreeNodeU32U32, ()>(Ptr::to(&mut pair::with_u1(
                (*chunk).offset(free_start) as u32,
                (*chunk).offset(free_end) as u32,
            )));
        }
    }

    /// Helper function for raw_sweep. Clears invalid typed slots in the given free
    /// ranges.
    pub unsafe fn cleanup_typed_slots_in_free_memory(
        &self,
        page: Ptr<NormalPage>,
        free_ranges_map: Ptr<MapU32U32>,
        sweeping_mode: SweepingMode,
    ) {
        // No support for typed trusted-to-shared-trusted pointers.
        // DCHECK_NULL(page->typed_slot_set<TRUSTED_TO_SHARED_TRUSTED>());
        if matches!(sweeping_mode, SweepingMode::EagerDuringGC) {
            page.clear_typed_slots_in_free_memory::<{ RememberedSetType::OLD_TO_NEW as u32 }>(free_ranges_map);
            // Typed old-to-old slot sets are only ever recorded in live code objects.
            // Also code objects are never right-trimmed, so there cannot be any slots
            // in a free range.
            page.clear_typed_slots_in_free_memory::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(free_ranges_map);
            return;
        }
        rt::dcheck!(matches!(sweeping_mode, SweepingMode::LazyOrConcurrent));
        // After a full GC there are no old-to-new typed slots. The main thread
        // could create new slots but not in a free range.
        // DCHECK_NULL(page->typed_slot_set<OLD_TO_OLD>());
        page.clear_typed_slots_in_free_memory::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(free_ranges_map);
    }

    /// Helper function for raw_sweep. Clears the mark bits and ensures consistency
    /// of live bytes.
    pub unsafe fn clear_mark_bits_and_handle_liveness_statistics(&self, page: Ptr<NormalPage>, live_bytes: usize) {
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            page.marking_bitmap_mut().clear_non_atomic();
        }
        // Keep the old live bytes counter of the page until refill_free_list, where
        // the space size is refined.
        // The allocated_bytes() counter is precisely the total size of objects.
        rt::dcheck!(live_bytes == BasePage::allocated_bytes(&*page));
    }

    pub unsafe fn raw_sweep(
        &self,
        mut p: Ptr<NormalPage>,
        mut free_space_treatment_mode: FreeSpaceTreatmentMode,
        mut sweeping_mode: SweepingMode,
        mut should_reduce_memory: bool,
        mut is_main_thread: bool,
    ) {
        rt::dcheck!(!p.is_null());
        let mut space = p.owner();
        rt::dcheck!(!space.is_null());
        // DCHECK(space->identity() == OLD_SPACE || space->identity() == CODE_SPACE || space->identity() ==
        //     SHARED_SPACE || space->identity() == TRUSTED_SPACE || space->identity() == SHARED_TRUSTED_SPACE ||
        //     (space->identity() == NEW_SPACE && v8_flags.minor_ms));
        rt::dcheck!(!BasePage::is_evacuation_candidate(&*p));
        rt::dcheck!(!MutablePage::sweeping_done(&*p));
        rt::dcheck!(!BasePage::is_black_allocated(&*p));
        rt::dcheck!(
            !matches!(BaseSpace::identity(&*space), AllocationSpace::NEW_SPACE)
                || !self.heap.incremental_marking().is_minor_marking()
        );
        rt::dcheck!(
            !!matches!(BaseSpace::identity(&*space), AllocationSpace::NEW_SPACE)
                || !self.heap.incremental_marking().is_major_marking()
        );
        // Phase 1: Prepare the page for sweeping.

        let mut active_system_pages_after_sweeping = optional_3::<ActiveSystemPages>::new();
        if should_reduce_memory {
            // Only decrement counter when we discard unused system pages.
            active_system_pages_after_sweeping.assign_value(ActiveSystemPages::new());
            active_system_pages_after_sweeping.arrow_mut().init(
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
        let mut record_free_ranges = !p.typed_slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>().is_null()
            || !p.typed_slot_set::<{ RememberedSetType::OLD_TO_OLD as u32 }>().is_null()
            || !p.typed_slot_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>().is_null();
        // The free ranges map is used for filtering typed slots.
        rt::object!(free_ranges_map = MapU32U32::construct());
        // Iterate over the page using the live objects and free the memory before
        // the given live object.
        let mut free_start = p.area_start();
        let sweep_live_objects = RawSweepClosure {
            is_main_thread: is_main_thread.p(),
            free_start: free_start.p(),
            this_: self.p(),
            p: p.p(),
            space: space.p(),
            free_space_treatment_mode: free_space_treatment_mode.p(),
            should_reduce_memory: should_reduce_memory.p(),
            record_free_ranges: record_free_ranges.p(),
            free_ranges_map,
            sweeping_mode: sweeping_mode.p(),
            live_bytes: live_bytes.p(),
            active_system_pages_after_sweeping: active_system_pages_after_sweeping.p(),
        };
        if (is_main_thread || matches!(sweeping_mode, SweepingMode::EagerDuringGC)) && !p.is_writable_shared() {
            sweep_live_objects.call(LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(p));
        } else {
            sweep_live_objects.call(LiveObjectRange::<{ ConcurrencyMode::Concurrent as u8 }>::new(p));
        }
        // If there is free memory after the last live object also free that.
        let free_end = p.area_end();
        if free_end != free_start {
            self.free_and_process_freed_memory(
                free_start,
                free_end,
                p,
                space,
                free_space_treatment_mode,
                should_reduce_memory,
            );
            self.cleanup_remembered_set_entries_for_freed_memory(
                free_start,
                free_end,
                p,
                record_free_ranges,
                free_ranges_map,
                sweeping_mode,
            );
        }
        // Phase 3: Post process the page.
        p.release_slot_set(RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        self.cleanup_typed_slots_in_free_memory(p, free_ranges_map, sweeping_mode);
        self.clear_mark_bits_and_handle_liveness_statistics(p, live_bytes);
        if active_system_pages_after_sweeping.to_bool() {
            // Decrement accounted memory for discarded memory.
            let paged_space = p.owner().cast::<PagedSpaceBase>();
            paged_space.reduce_active_system_pages(p, *active_system_pages_after_sweeping.deref_mut_2());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawSweepClosure {
    pub is_main_thread: Ptr<bool>,
    pub free_start: Ptr<usize>,
    pub this_: Ptr<Sweeper>,
    pub p: Ptr<Ptr<NormalPage>>,
    pub space: Ptr<Ptr<Space>>,
    pub free_space_treatment_mode: Ptr<FreeSpaceTreatmentMode>,
    pub should_reduce_memory: Ptr<bool>,
    pub record_free_ranges: Ptr<bool>,
    pub free_ranges_map: Ptr<MapU32U32>,
    pub sweeping_mode: Ptr<SweepingMode>,
    pub live_bytes: Ptr<usize>,
    pub active_system_pages_after_sweeping: Ptr<optional_3<ActiveSystemPages>>,
}

impl RawSweepClosure {
    #[inline]
    pub unsafe fn call<const N: u8>(&self, live_objects: LiveObjectRange<N>)
    where
        LiveObjectRangeIterator<N>: ReadMapAndSize,
    {
        let begin = live_objects.begin();
        let end = live_objects.end();
        while begin.ne(end) {
            let pair { first: object, second: size } = begin.deref();
            synchronization_point_test_only!(
                (if *self.is_main_thread {
                    string_view::of(c"SweeperPerItemMainThread")
                } else {
                    string_view::of(c"SweeperPerItemBgThread")
                })
            );
            // DCHECK(marking_state->is_marked(object));
            let free_end = object.address();
            if free_end != *self.free_start {
                self.this_.free_and_process_freed_memory(
                    *self.free_start,
                    free_end,
                    *self.p,
                    *self.space,
                    *self.free_space_treatment_mode,
                    *self.should_reduce_memory,
                );
                self.this_.cleanup_remembered_set_entries_for_freed_memory(
                    *self.free_start,
                    free_end,
                    *self.p,
                    *self.record_free_ranges,
                    self.free_ranges_map,
                    *self.sweeping_mode,
                );
            }
            *self.live_bytes.m() = (*self.live_bytes).wrapping_add(*size.value_mut() as usize);
            *self.free_start.m() = free_end.wrapping_add(*size.value_mut() as usize);
            if self.active_system_pages_after_sweeping.to_bool() {
                let chunk = (*self.p).chunk_mut();
                (*self.active_system_pages_after_sweeping.arrow_mut()).add(
                    (*chunk).offset(free_end),
                    (*chunk).offset(*self.free_start),
                    MemoryAllocator::get_commit_page_size_bits() as usize,
                );
            }
            begin.inc();
        }
    }
}

impl Sweeper {
    pub unsafe fn is_iterating_promoted_pages(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.promoted_page_iteration_in_progress,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration(&self) {
        self.main_thread_local_sweeper.contribute_and_wait_for_promoted_pages_iteration();
    }

    pub unsafe fn notify_promoted_page_iteration_finished(&self, chunk: Ptr<MutablePage>) {
        if self.iterated_promoted_pages_count.inc() == self.promoted_pages_for_iteration_count {
            self.notify_promoted_pages_iteration_finished();
        }
        chunk.set_concurrent_sweeping_state(ConcurrentSweepingState::Done);
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.cv_page_swept.notify_all();
    }

    pub unsafe fn notify_promoted_pages_iteration_finished(&self) {
        // DCHECK_EQ(iterated_promoted_pages_count, promoted_pages_for_iteration_count);
        let _guard = rt::scoped(MutexGuard::new(self.promoted_pages_iteration_notification_mutex.p()));
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.promoted_page_iteration_in_progress,
            false,
            MEMORY_ORDER_RELEASE,
        );
        self.promoted_pages_iteration_notification_variable.notify_all();
    }

    pub unsafe fn concurrent_minor_sweeping_page_count(&self) -> usize {
        rt::dcheck!(self.minor_sweeping_in_progress());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.sweeping_list_for_promoted_page_iteration.size().wrapping_add(
            self.sweeping_list
                .p()
                .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                .offset(Self::get_sweep_space_index(AllocationSpace::NEW_SPACE) as isize)
                .size(),
        )
    }

    pub unsafe fn concurrent_major_sweeping_page_count(&self) -> usize {
        rt::dcheck!(self.major_sweeping_in_progress());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut count: usize = 0;
        for i in 0..Self::NUMBER_OF_SWEEPING_SPACES {
            if i == Self::get_sweep_space_index(AllocationSpace::NEW_SPACE) {
                continue;
            }
            count = count.wrapping_add(
                self.sweeping_list
                    .p()
                    .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
                    .offset(i as isize)
                    .size(),
            );
        }
        count
    }

    /// Returns true if any swept pages can be allocated on.
    // DCHECK_IMPLIES(identity == NEW_SPACE, heap->is_main_thread());
    pub unsafe fn parallel_sweep_space(
        &self,
        identity: AllocationSpace,
        sweeping_mode: SweepingMode,
        is_main_thread: bool,
        max_pages: u32,
    ) -> bool {
        self.main_thread_local_sweeper.parallel_sweep_space(identity, sweeping_mode, is_main_thread, max_pages)
    }

    pub unsafe fn ensure_page_is_swept(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(self.heap.is_main_thread());
        let concurrent_sweeping_state = page.concurrent_sweeping_state();
        rt::dcheck!(
            !!self.sweeping_in_progress() || matches!(concurrent_sweeping_state, ConcurrentSweepingState::Done)
        );
        if matches!(concurrent_sweeping_state, ConcurrentSweepingState::Done) {
            rt::dcheck!(MutablePage::sweeping_done(&*page));
            return;
        }
        let space = page.owner_identity();
        // DCHECK(IsValidSweepingSpace(space));
        let scope_id = self.get_tracing_scope(space, true);
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), scope_id, ThreadKind::Main));
        if matches!(concurrent_sweeping_state, ConcurrentSweepingState::PendingSweeping)
            && self.try_remove_sweeping_page_safe(space, page)
        {
            // Page was successfully removed and can now be swept.
            self.main_thread_local_sweeper.parallel_sweep_page(
                page,
                space,
                SweepingMode::LazyOrConcurrent,
                /* is_main_thread= */ true,
            );
        } else if matches!(concurrent_sweeping_state, ConcurrentSweepingState::PendingIteration)
            && self.try_remove_promoted_page_safe(page.cast())
        {
            // Page was successfully removed and can now be iterated.
            self.main_thread_local_sweeper.parallel_iterate_promoted_page(page.cast());
        } else {
            // Some sweeper task already took ownership of that page, wait until
            // sweeping is finished.
            self.wait_for_page_to_be_swept(page);
        }
        check!(page.sweeping_done(), c"page->SweepingDone()");
    }

    pub unsafe fn wait_for_page_to_be_swept(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(self.heap.is_main_thread());
        rt::dcheck!(self.sweeping_in_progress());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        while !page.sweeping_done() {
            self.cv_page_swept.wait(self.mutex.p());
        }
    }

    pub unsafe fn try_remove_sweeping_page_safe(&self, space: AllocationSpace, page: Ptr<NormalPage>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // DCHECK(IsValidSweepingSpace(space));
        let space_index = Self::get_sweep_space_index(space);
        let sweeping_list = self
            .sweeping_list
            .p()
            .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
            .offset(space_index as isize);
        let position =
            find_wrap_iter::<_, _, *mut NormalPage>(sweeping_list.begin_mut(), sweeping_list.end_mut(), page.p());
        if eq_wrap_iter(position, sweeping_list.end_mut()) {
            return false;
        }
        sweeping_list.erase_ptr(__wrap_iter::from_ptr(position));
        if sweeping_list.empty() {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &*self.has_sweeping_work.p().cast::<AtomicBool>().offset(Self::get_sweep_space_index(space) as isize),
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        true
    }

    pub unsafe fn try_remove_promoted_page_safe(&self, chunk: Ptr<MutablePage>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let position = find_wrap_iter::<_, _, *mut MutablePage>(
            self.sweeping_list_for_promoted_page_iteration.begin_mut(),
            self.sweeping_list_for_promoted_page_iteration.end_mut(),
            chunk.p(),
        );
        if eq_wrap_iter(position, self.sweeping_list_for_promoted_page_iteration.end_mut()) {
            return false;
        }
        self.sweeping_list_for_promoted_page_iteration.erase_ptr(__wrap_iter::from_ptr(position));
        true
    }

    pub unsafe fn add_page(&self, space: AllocationSpace, page: Ptr<NormalPage>) {
        rt::dcheck!(!matches!(space, AllocationSpace::NEW_SPACE));
        self.add_page_impl(space, page);
    }

    pub unsafe fn add_new_space_page(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(matches!(BasePage::owner_identity(&*page), AllocationSpace::NEW_SPACE));
        // DCHECK_LE(page->age_in_new_space(), v8_flags.minor_ms_max_page_age);
        let live_bytes = page.live_bytes();
        self.heap.increment_new_space_surviving_object_size(live_bytes);
        self.heap.increment_young_survivors_counter(live_bytes);
        self.add_page_impl(AllocationSpace::NEW_SPACE, page);
        page.increment_age_in_new_space();
    }

    pub unsafe fn add_page_impl(&self, space: AllocationSpace, page: Ptr<NormalPage>) {
        rt::dcheck!(self.heap.is_main_thread());
        rt::dcheck!(MutablePage::sweeping_done(&*page));
        rt::dcheck!(!BasePage::is_black_allocated(&*page));
        // DCHECK(IsValidSweepingSpace(space));
        // DCHECK_IMPLIES(v8_flags.concurrent_sweeping && (space != NEW_SPACE), !major_sweeping_state.has_valid_job());
        // DCHECK_IMPLIES(v8_flags.concurrent_sweeping, !minor_sweeping_state.has_valid_job());
        self.prepare_to_be_swept_page(space, page);
        rt::dcheck!(matches!(MutablePage::concurrent_sweeping_state(&*page), ConcurrentSweepingState::PendingSweeping));
        self.sweeping_list
            .p()
            .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
            .offset(Self::get_sweep_space_index(space) as isize)
            .push_back_copy(page);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &*self.has_sweeping_work.p().cast::<AtomicBool>().offset(Self::get_sweep_space_index(space) as isize),
            true,
            MEMORY_ORDER_RELEASE,
        );
    }

    pub unsafe fn add_promoted_page(&self, chunk: Ptr<MutablePage>) {
        rt::dcheck!(self.heap.is_main_thread());
        rt::dcheck!(
            matches!(BasePage::owner_identity(&*chunk), AllocationSpace::OLD_SPACE)
                || matches!(BasePage::owner_identity(&*chunk), AllocationSpace::LO_SPACE)
        );
        // DCHECK_IMPLIES(v8_flags.concurrent_sweeping, !minor_sweeping_state.has_valid_job());
        let live_bytes = chunk.live_bytes();
        rt::dcheck!(BasePage::area_size(&*chunk) >= live_bytes);
        self.heap.increment_promoted_objects_size(live_bytes);
        self.heap.increment_young_survivors_counter(live_bytes);
        rt::dcheck!(matches!(chunk.concurrent_sweeping_state(), ConcurrentSweepingState::Done));
        if !chunk.is_large() {
            self.prepare_to_be_iterated_promoted_page(chunk.cast());
        } else {
            chunk.set_concurrent_sweeping_state(ConcurrentSweepingState::PendingIteration);
        }
        rt::dcheck!(matches!(chunk.concurrent_sweeping_state(), ConcurrentSweepingState::PendingIteration));
        // This method is called only from the main thread while sweeping tasks have
        // not yet started, thus a mutex is not needed.
        self.sweeping_list_for_promoted_page_iteration.push_back_copy(chunk);
        self.m().promoted_pages_for_iteration_count = self.promoted_pages_for_iteration_count.wrapping_add(1);
    }

    pub unsafe fn prepare_to_be_swept_page(&self, space: AllocationSpace, page: Ptr<NormalPage>) {
        page.set_concurrent_sweeping_state(ConcurrentSweepingState::PendingSweeping);
        let paged_space: Ptr<PagedSpaceBase> = if matches!(space, AllocationSpace::NEW_SPACE) {
            self.heap.paged_new_space().paged_space_mut().cast()
        } else {
            self.heap.paged_space(space as i32).cast()
        };
        paged_space.increase_allocated_bytes(page.live_bytes(), page);
        // Set the allocated_bytes counter to area_size and clear the wasted_memory
        // counter. The free operations during sweeping will decrease allocated_bytes
        // to actual live bytes and keep track of wasted_memory.
        page.reset_allocation_statistics();
    }

    pub unsafe fn prepare_to_be_iterated_promoted_page(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(!BasePage::is_black_allocated(&*page));
        rt::dcheck!(matches!(BasePage::owner_identity(&*page), AllocationSpace::OLD_SPACE));
        page.set_concurrent_sweeping_state(ConcurrentSweepingState::PendingIteration);
        // Account the whole page as allocated since it won't be in the free list.
        // TODO(v8:12612): Consider accounting for wasted bytes when checking old gen
        // size against old gen allocation limit, and treat previously unallocated
        // memory as wasted rather than allocated.
        page.reset_allocation_statistics_for_promoted_page();
        let space = page.owner().cast::<PagedSpace>();
        space.increase_allocated_bytes(page.allocated_bytes(), page);
        space.free_list().increase_wasted_bytes(page.wasted_memory());
    }

    pub unsafe fn get_sweeping_page_safe(&self, space: AllocationSpace) -> Ptr<NormalPage> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // DCHECK(IsValidSweepingSpace(space));
        let space_index = Self::get_sweep_space_index(space);
        let mut page: Ptr<NormalPage> = Ptr::null();
        let sweeping_list = self
            .sweeping_list
            .p()
            .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
            .offset(space_index as isize);
        if !sweeping_list.empty() {
            page = *sweeping_list.back_mut();
            sweeping_list.pop_back();
        }
        if sweeping_list.empty() {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &*self.has_sweeping_work.p().cast::<AtomicBool>().offset(Self::get_sweep_space_index(space) as isize),
                false,
                MEMORY_ORDER_RELEASE,
            );
        }
        page
    }

    pub unsafe fn get_promoted_page_safe(&self) -> Ptr<MutablePage> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut chunk: Ptr<MutablePage> = Ptr::null();
        if !self.sweeping_list_for_promoted_page_iteration.empty() {
            chunk = *self.sweeping_list_for_promoted_page_iteration.back_mut();
            self.sweeping_list_for_promoted_page_iteration.pop_back();
        }
        chunk
    }

    pub unsafe fn get_tracing_scope(&self, space: AllocationSpace, is_joining_thread: bool) -> ScopeId {
        if matches!(space, AllocationSpace::NEW_SPACE) {
            return if is_joining_thread { ScopeId::MINOR_MS_SWEEP } else { ScopeId::MINOR_MS_BACKGROUND_SWEEPING };
        }
        if is_joining_thread { ScopeId::MC_SWEEP } else { ScopeId::MC_BACKGROUND_SWEEPING }
    }

    pub unsafe fn is_sweeping_done_for_space(&self, space: AllocationSpace) -> bool {
        !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &*self.has_sweeping_work.p().cast::<AtomicBool>().offset(Self::get_sweep_space_index(space) as isize),
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn add_swept_page(&self, page: Ptr<NormalPage>, identity: AllocationSpace) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        page.set_concurrent_sweeping_state(ConcurrentSweepingState::Done);
        self.swept_list
            .p()
            .cast::<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>()
            .offset(Self::get_sweep_space_index(identity) as isize)
            .push_back_copy(page);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &*self.has_swept_pages.p().cast::<AtomicBool>().offset(Self::get_sweep_space_index(identity) as isize),
            true,
            MEMORY_ORDER_RELEASE,
        );
        self.cv_page_swept.notify_all();
    }

    // DCHECK_IMPLIES(space == NEW_SPACE, v8_flags.minor_ms);
    pub unsafe fn should_refill_freelist_for_space(&self, space: AllocationSpace) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &*self.has_swept_pages.p().cast::<AtomicBool>().offset(Self::get_sweep_space_index(space) as isize),
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn sweep_empty_new_space_page(&self, page: Ptr<NormalPage>) {
        // DCHECK(v8_flags.minor_ms);
        rt::dcheck!(NEW_SPACE == BasePage::owner_identity(&*page));
        rt::dcheck!(0 == MutablePage::live_bytes(&*page));
        rt::dcheck!(MutablePage::marking_bitmap_mut(&*page).is_clean());
        rt::dcheck!(self.heap.is_main_thread());
        // DCHECK(heap->tracer()->is_in_atomic_pause());
        rt::dcheck!(matches!(MutablePage::concurrent_sweeping_state(&*page), ConcurrentSweepingState::Done));
        let paged_space: Ptr<PagedSpaceBase> = if FlagValues::STICKY_MARK_BITS.to_value() {
            self.heap.sticky_space().cast()
        } else {
            PagedNewSpace::from(self.heap.new_space()).paged_space_mut().cast()
        };
        let start = page.area_start();
        let size = page.area_size();
        if should_zap_garbage() {
            atomic_zap_block(start, size);
        }
        page.reset_allocation_statistics();
        page.reset_age_in_new_space();
        page.release_slot_set(RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        page.set_never_allocate_on_chunk(false);
        paged_space.free_during_sweep(start, size);
        paged_space.increase_allocated_bytes(0, page);
        paged_space.relink_free_list_categories(page);
        if self.heap.should_reduce_memory() {
            self.zero_or_discard_unused_memory(page, start, size);
            // Only decrement counter when we discard unused system pages.
            let active_system_pages_after_sweeping = ActiveSystemPages::new();
            active_system_pages_after_sweeping.init(
                size_of::<MemoryChunk>(),
                MemoryAllocator::get_commit_page_size_bits() as usize,
                NormalPage::PAGE_SIZE as usize,
            );
            // Decrement accounted memory for discarded memory.
            paged_space.reduce_active_system_pages(page, active_system_pages_after_sweeping);
        }
    }
}

impl PauseMajorSweepingScope {
    pub unsafe fn construct(&self, sweeper: Ptr<Sweeper>) {
        self.m().sweeper = sweeper;
        self.m().resume_on_exit = sweeper.are_major_sweeper_tasks_running();
        // DCHECK(v8_flags.minor_ms);
        // DCHECK_IMPLIES(resume_on_exit, v8_flags.concurrent_sweeping);
        self.sweeper.major_sweeping_state.pause();
    }

    pub unsafe fn destroy(&self) {
        if self.resume_on_exit {
            self.sweeper.major_sweeping_state.resume();
        }
    }
}

impl Sweeper {
    pub unsafe fn get_trace_id_for_flow_event(&self, scope_id: ScopeId) -> usize {
        if GCTracerScope::needs_young_epoch(scope_id) {
            self.minor_sweeping_state.trace_id()
        } else {
            self.major_sweeping_state.trace_id()
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/sweeper.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
