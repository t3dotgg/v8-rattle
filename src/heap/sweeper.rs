// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/sweeper.cc, src/heap/sweeper.h

use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, PageAllocator_vtable, Platform,
    Platform_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__algorithm::sort::sort_6e4c;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__atomic::atomic_ref::atomic_ref;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, unique_ptr_JobHandle};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_RwxMemoryWriteScope_0,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::__vector::vector::{
    __Cr_vector_NormalPage_ptr_f8e8a, __Cr_vector_a38e9, vector_ConcurrentMajorSweeper, vector_ConcurrentMinorSweeper,
    vector_MutablePage_ptr,
};
use crate::lib::map::map_u32_u32;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_84b26, __Cr_source_location___impl_value_b6b81,
    __Cr_source_location___impl_value_fab3c, source_location,
};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{CmpGTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, WritableFreeSpace};
use crate::src::common::globals::{
    AllocationSpace, CODE_SPACE, FIRST_SWEEPABLE_SPACE, LAST_SWEEPABLE_SPACE, NEW_SPACE, OLD_SPACE, SHARED_SPACE,
    SHARED_TRUSTED_SPACE, TRUSTED_SPACE, TrustedPointerMode, kTaggedSize, kZapValue, thread_kind,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::KEEP_EMPTY_BUCKETS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::free_list::FreeList;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope, GCTracer_Scope_ScopeId};
use crate::src::heap::heap::{CodePageMemoryModificationScopeForDebugging, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, MaybeObjectSize, NewSpaceVisitor};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRange_iterator};
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_state::NonAtomicMarkingState;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{MutablePage, SURVIVOR_TO_EXTERNAL_POINTER, mutable_page_concurrent_sweeping_state};
use crate::src::heap::new_spaces::PagedNewSpace;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::spaces::Space;
use crate::src::heap::zapping::ShouldZapGarbage;
use crate::src::init::v8::V8;
use crate::src::objects::casting::SbxCast_LargePage_MutablePage;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::map::{Map, object_fields};
use crate::src::objects::objects_body_descriptors::EphemeronHashTable_BodyDescriptor;
use crate::src::objects::slots::{
    ExternalPointerSlot, SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4,
    TrustedPointerSlot, internal_kSlotDataSize_4d82c,
};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_i32_Hash_i32_e113};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_60269;

/// Atomically zap the specified area.
#[inline(always)]
pub unsafe fn AtomicZapBlock(addr: usize, size_in_bytes: usize) {
    let size_in_tagged = size_in_bytes / kTaggedSize as usize;
    let mut current_addr = addr as *mut u32;
    for _ in 0..size_in_tagged {
        atomic_ref::<u32>::new_u32_ref(current_addr).base.store_u32(AtomicZapBlock_kZapTagged, memory_order_relaxed);
        current_addr = current_addr.add(1);
    }
}

pub const AtomicZapBlock_kZapTagged: u32 = kZapValue as u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_ConcurrentMajorSweeper {
    pub sweeper_: *mut Sweeper,
    pub local_sweeper_: Sweeper_LocalSweeper,
}

impl Sweeper_ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn new(sweeper: *mut Sweeper) -> Self {
        let mut this = Self { sweeper_: sweeper, local_sweeper_: rt::room!(Sweeper_LocalSweeper) };
        this.local_sweeper_ = Sweeper_LocalSweeper::new(this.sweeper_);
        this
    }

    #[inline]
    pub unsafe fn ConcurrentSweepSpace(
        this: *mut Self,
        identity: AllocationSpace,
        delegate: *mut JobDelegate,
        is_main_thread: bool,
    ) -> bool {
        while !((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
            let page = Sweeper::GetSweepingPageSafe((*this).sweeper_, identity);
            if page.is_null() {
                return true;
            }
            Sweeper_LocalSweeper::ParallelSweepPage(
                &raw mut (*this).local_sweeper_,
                page,
                identity,
                sweeper_sweeping_mode::kLazyOrConcurrent,
                is_main_thread,
            );
        }
        false
    }
}

pub const kNewSpace: AllocationSpace = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_ConcurrentMinorSweeper {
    pub sweeper_: *mut Sweeper,
    pub local_sweeper_: Sweeper_LocalSweeper,
}

impl Sweeper_ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn new(sweeper: *mut Sweeper) -> Self {
        let mut this = Self { sweeper_: sweeper, local_sweeper_: rt::room!(Sweeper_LocalSweeper) };
        this.local_sweeper_ = Sweeper_LocalSweeper::new(this.sweeper_);
        this
    }

    #[inline]
    pub unsafe fn ConcurrentSweepSpace(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) -> bool {
        while !((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
            let page = Sweeper::GetSweepingPageSafe((*this).sweeper_, kNewSpace);
            if page.is_null() {
                return true;
            }
            Sweeper_LocalSweeper::ParallelSweepPage(
                &raw mut (*this).local_sweeper_,
                page,
                kNewSpace,
                sweeper_sweeping_mode::kLazyOrConcurrent,
                is_main_thread,
            );
        }
        false
    }

    #[inline]
    pub unsafe fn ConcurrentSweepPromotedPages(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        if Sweeper_LocalSweeper::ParallelIteratePromotedPages_JobDelegate_ptr(&raw mut (*this).local_sweeper_, delegate)
        {
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_MajorSweeperJob {
    pub base: JobTask,
    pub sweeper_: *mut Sweeper,
    pub concurrent_sweepers: *mut vector_ConcurrentMajorSweeper,
    pub tracer_: *mut GCTracer,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_MajorSweeperJob_vtable {
    pub destroy: unsafe fn(*mut Sweeper_MajorSweeperJob),
    pub delete: unsafe fn(*mut Sweeper_MajorSweeperJob),
    pub Run: unsafe fn(*mut Sweeper_MajorSweeperJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const Sweeper_MajorSweeperJob, usize) -> usize,
}

pub static Sweeper_MajorSweeperJob_VTABLE: rt::Const<(rt::VTable<Sweeper_MajorSweeperJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Sweeper_MajorSweeperJob_vtable {
            destroy: Sweeper_MajorSweeperJob::dtor,
            delete: |p0| unsafe {
                Sweeper_MajorSweeperJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: Sweeper_MajorSweeperJob::Run,
            GetMaxConcurrency: Sweeper_MajorSweeperJob::GetMaxConcurrency,
        },
    },));

impl Sweeper_MajorSweeperJob {
    /// Major sweeping jobs don't sweep new space.
    pub const kNumberOfMajorSweepingSpaces: i32 = Sweeper::kNumberOfSweepingSpaces - 1;

    pub const kMaxTasks: i32 = Self::kNumberOfMajorSweepingSpaces;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, sweeper: *mut Sweeper) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            sweeper_: sweeper,
            concurrent_sweepers: std::ptr::null_mut::<vector_ConcurrentMajorSweeper>(),
            tracer_: std::ptr::null_mut::<GCTracer>(),
            trace_id_: 0,
        };
        this.base.vptr = &raw const Sweeper_MajorSweeperJob_VTABLE.0.0.slots as *const rt::Table;
        this.concurrent_sweepers = Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::concurrent_sweepers(
            &raw mut (*this.sweeper_).major_sweeping_state_,
        );
        this.tracer_ = Heap::tracer(Isolate::heap(isolate));
        this.trace_id_ = Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::background_trace_id(
            &raw const (*this.sweeper_).major_sweeping_state_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        Self::RunImpl(
            this,
            delegate,
            ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate)
                && Heap::IsMainThread((*(*this).sweeper_).heap_),
        );
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        vector_ConcurrentMajorSweeper::size((*this).concurrent_sweepers).min(
            worker_count.wrapping_add(
                Sweeper::ConcurrentMajorSweepingPageCount((*this).sweeper_)
                    .wrapping_add(Sweeper_MajorSweeperJob_GetMaxConcurrency_kPagePerTask as usize)
                    .wrapping_sub(1)
                    / Sweeper_MajorSweeperJob_GetMaxConcurrency_kPagePerTask as usize,
            ),
        )
    }
}

pub const Sweeper_MajorSweeperJob_GetMaxConcurrency_kPagePerTask: i32 = 2;

impl Sweeper_MajorSweeperJob {
    #[inline]
    pub unsafe fn RunImpl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper_).heap_)));
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            if is_main_thread {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"MajorSweeperMainThread".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"MajorSweeperBgThread".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                }
            },
        );
        let offset = ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as i32;
        let concurrent_sweeper = vector_ConcurrentMajorSweeper::op_index((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
            (*this).tracer_,
            Sweeper::GetTracingScope((*this).sweeper_, OLD_SPACE, is_main_thread),
            if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground },
        ));
        for i in 0..Self::kNumberOfMajorSweepingSpaces {
            let space_id = (FIRST_SWEEPABLE_SPACE as i32 + 1)
                .wrapping_add(offset.wrapping_add(i) % Self::kNumberOfMajorSweepingSpaces)
                as AllocationSpace;
            if !Sweeper_ConcurrentMajorSweeper::ConcurrentSweepSpace(
                concurrent_sweeper,
                space_id,
                delegate,
                is_main_thread,
            ) {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_MinorSweeperJob {
    pub base: JobTask,
    pub sweeper_: *mut Sweeper,
    pub concurrent_sweepers: *mut vector_ConcurrentMinorSweeper,
    pub tracer_: *mut GCTracer,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_MinorSweeperJob_vtable {
    pub destroy: unsafe fn(*mut Sweeper_MinorSweeperJob),
    pub delete: unsafe fn(*mut Sweeper_MinorSweeperJob),
    pub Run: unsafe fn(*mut Sweeper_MinorSweeperJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const Sweeper_MinorSweeperJob, usize) -> usize,
}

pub static Sweeper_MinorSweeperJob_VTABLE: rt::Const<(rt::VTable<Sweeper_MinorSweeperJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Sweeper_MinorSweeperJob_vtable {
            destroy: Sweeper_MinorSweeperJob::dtor,
            delete: |p0| unsafe {
                Sweeper_MinorSweeperJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: Sweeper_MinorSweeperJob::Run,
            GetMaxConcurrency: Sweeper_MinorSweeperJob::GetMaxConcurrency,
        },
    },));

impl Sweeper_MinorSweeperJob {
    pub const kMaxTasks: i32 = 1;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, sweeper: *mut Sweeper) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            sweeper_: sweeper,
            concurrent_sweepers: std::ptr::null_mut::<vector_ConcurrentMinorSweeper>(),
            tracer_: std::ptr::null_mut::<GCTracer>(),
            trace_id_: 0,
        };
        this.base.vptr = &raw const Sweeper_MinorSweeperJob_VTABLE.0.0.slots as *const rt::Table;
        this.concurrent_sweepers = Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::concurrent_sweepers(
            &raw mut (*this.sweeper_).minor_sweeping_state_,
        );
        this.tracer_ = Heap::tracer(Isolate::heap(isolate));
        this.trace_id_ = Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::background_trace_id(
            &raw const (*this.sweeper_).minor_sweeping_state_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        Self::RunImpl(
            this,
            delegate,
            ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate)
                && Heap::IsMainThread((*(*this).sweeper_).heap_),
        );
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        vector_ConcurrentMinorSweeper::size((*this).concurrent_sweepers).min(
            worker_count.wrapping_add(
                Sweeper::ConcurrentMinorSweepingPageCount((*this).sweeper_)
                    .wrapping_add(Sweeper_MinorSweeperJob_GetMaxConcurrency_kPagePerTask as usize)
                    .wrapping_sub(1)
                    / Sweeper_MinorSweeperJob_GetMaxConcurrency_kPagePerTask as usize,
            ),
        )
    }
}

pub const Sweeper_MinorSweeperJob_GetMaxConcurrency_kPagePerTask: i32 = 2;

impl Sweeper_MinorSweeperJob {
    #[inline]
    pub unsafe fn RunImpl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        let offset = ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as i32;
        let concurrent_sweeper = vector_ConcurrentMinorSweeper::op_index((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
            (*this).tracer_,
            Sweeper::GetTracingScope((*this).sweeper_, NEW_SPACE, is_main_thread),
            if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground },
        ));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper_).heap_)));
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            if is_main_thread {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"MinorSweeperMainThread".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"MinorSweeperBgThread".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                }
            },
        );
        if !Sweeper_ConcurrentMinorSweeper::ConcurrentSweepSpace(concurrent_sweeper, delegate, is_main_thread) {
            return;
        }
        Sweeper_ConcurrentMinorSweeper::ConcurrentSweepPromotedPages(concurrent_sweeper, delegate);
    }
}

impl<const SCOPE: i32, T: Copy> Sweeper_SweepingState<SCOPE, T> {
    pub unsafe fn ctor(this: *mut Self, sweeper: *mut Sweeper) {
        (*this).sweeper_ = sweeper;
        (*this).in_progress_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).job_handle_ = unique_ptr_JobHandle::new_157();
        (*this).concurrent_sweepers_ = __Cr_vector_a38e9::<T, allocator<T>>::new();
        (*this).trace_id_ = 0;
        (*this).background_trace_id_ = 0;
        (*this).should_reduce_memory_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).concurrent_sweepers_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_);
    }

    pub unsafe fn HasValidJob(this: *const Self) -> bool {
        (*this).job_handle_.to_bool() && {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        }
    }

    pub unsafe fn HasActiveJob(this: *const Self) -> bool {
        Self::HasValidJob(this) && {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsActive)(this_1)
        }
    }

    pub unsafe fn StopConcurrentSweeping(this: *mut Self) {
        if Self::HasValidJob(this) {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
        }
    }

    pub unsafe fn InitializeSweeping(this: *mut Self) {
        (*this).should_reduce_memory_ =
            SCOPE != sweeper_sweeping_scope::kMinor && Heap::ShouldReduceMemory((*(*this).sweeper_).heap_);
        (*this).trace_id_ =
            ((*this).sweeper_ as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*(*this).sweeper_).heap_)) as usize) << 1;
        (*this).background_trace_id_ = (*this).trace_id_.wrapping_add(1);
    }

    pub unsafe fn StartSweeping(this: *mut Self) {
        __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::op_assign(&raw mut (*this).in_progress_, true);
    }

    pub unsafe fn JoinSweeping(this: *mut Self) {
        if Self::HasValidJob(this) {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        }
    }

    pub unsafe fn FinishSweeping(this: *mut Self) {
        // Sweeping jobs were already joined.
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_clear_b473f(&raw mut (*this).concurrent_sweepers_);
        __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::op_assign(&raw mut (*this).in_progress_, false);
    }

    #[inline]
    pub unsafe fn in_progress(this: *const Self) -> bool {
        __atomic_base_bool_0::to_bool(&raw const (*this).in_progress_.base)
    }

    #[inline]
    pub unsafe fn concurrent_sweepers(this: *mut Self) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
        &raw mut (*this).concurrent_sweepers_
    }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> usize { (*this).trace_id_ }

    #[inline]
    pub unsafe fn background_trace_id(this: *const Self) -> usize { (*this).background_trace_id_ }
}

impl Sweeper_SweepingState<1, Sweeper_ConcurrentMajorSweeper> {
    pub unsafe fn internal_StartConcurrentSweeping_11bd3(this: *mut Self) {
        if (*v8_flags.p()).concurrent_sweeping.to_bool()
            && !(*(*(*this).sweeper_).heap_).delay_sweeper_tasks_for_testing_
        {
            let mut job = make_unique_T_712::<Sweeper_MajorSweeperJob>(Sweeper_MajorSweeperJob::new(
                Heap::isolate((*(*this).sweeper_).heap_),
                (*this).sweeper_,
            ));
            let _job = rt::guard(&raw mut job);
            let scope_id: GCTracer_Scope_ScopeId = if 1 == sweeper_sweeping_scope::kMinor {
                GCTracer_Scope::MINOR_MS_SWEEP_START_JOBS
            } else {
                GCTracer_Scope::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope2 =
                rt::scoped(GCTracer_Scope::new(Heap::tracer((*(*this).sweeper_).heap_), scope_id, thread_kind::kMain));
            let this_1 = V8::GetCurrentPlatform();
            let max_concurrent_sweeper_count = Sweeper_MajorSweeperJob::kMaxTasks
                .min(((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1).wrapping_add(1));
            if vector_ConcurrentMajorSweeper::empty(&raw const (*this).concurrent_sweepers_) {
                for _ in 0..max_concurrent_sweeper_count {
                    vector_ConcurrentMajorSweeper::__Cr_emplace_back_Sweeper_ptr_ref_Sweeper_ptr_ref_1091_f80ba(
                        &raw mut (*this).concurrent_sweepers_,
                        (*this).sweeper_,
                    );
                }
            }
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    task_priority::kUserVisible,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<Sweeper_MajorSweeperJob>(&raw mut job),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84b26.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn Pause(this: *mut Self) {
        if !(*this).job_handle_.to_bool()
            || !{
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
        {
            return;
        }
        let this_2 = (*this).job_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Cancel)(this_2);
        unique_ptr_JobHandle::reset_JobHandle_ptr(&raw mut (*this).job_handle_, std::ptr::null_mut::<JobHandle>());
    }

    pub unsafe fn Resume(this: *mut Self) {
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).job_handle_,
            &mut rt::scoped(Platform::PostJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<Sweeper_MajorSweeperJob>(
                    &mut rt::scoped(make_unique_T_712::<Sweeper_MajorSweeperJob>(Sweeper_MajorSweeperJob::new(
                        Heap::isolate((*(*this).sweeper_).heap_),
                        (*this).sweeper_,
                    )))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fab3c.p() }),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn should_reduce_memory(this: *const Self) -> bool { (*this).should_reduce_memory_ }
}

impl Sweeper_SweepingState<0, Sweeper_ConcurrentMinorSweeper> {
    pub unsafe fn internal_StartConcurrentSweeping_a1993(this: *mut Self) {
        if (*v8_flags.p()).concurrent_sweeping.to_bool()
            && !(*(*(*this).sweeper_).heap_).delay_sweeper_tasks_for_testing_
        {
            let mut job = make_unique_T_712::<Sweeper_MinorSweeperJob>(Sweeper_MinorSweeperJob::new(
                Heap::isolate((*(*this).sweeper_).heap_),
                (*this).sweeper_,
            ));
            let _job = rt::guard(&raw mut job);
            let scope_id: GCTracer_Scope_ScopeId = if 0 == sweeper_sweeping_scope::kMinor {
                GCTracer_Scope::MINOR_MS_SWEEP_START_JOBS
            } else {
                GCTracer_Scope::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope2 =
                rt::scoped(GCTracer_Scope::new(Heap::tracer((*(*this).sweeper_).heap_), scope_id, thread_kind::kMain));
            let this_1 = V8::GetCurrentPlatform();
            let max_concurrent_sweeper_count = Sweeper_MinorSweeperJob::kMaxTasks
                .min(((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1).wrapping_add(1));
            if vector_ConcurrentMinorSweeper::empty(&raw const (*this).concurrent_sweepers_) {
                for _ in 0..max_concurrent_sweeper_count {
                    vector_ConcurrentMinorSweeper::__Cr_emplace_back_Sweeper_ptr_ref_Sweeper_ptr_ref_1091_5976a(
                        &raw mut (*this).concurrent_sweepers_,
                        (*this).sweeper_,
                    );
                }
            }
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    task_priority::kUserVisible,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<Sweeper_MinorSweeperJob>(&raw mut job),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b6b81.p() }),
                ))
                .0,
            );
        }
    }
}

impl Sweeper_LocalSweeper {
    /// Returns true if any swept pages can be allocated on.
    pub unsafe fn ParallelSweepSpace(
        this: *mut Self,
        identity: AllocationSpace,
        sweeping_mode: Sweeper_SweepingMode,
        is_main_thread: bool,
        max_pages: u32,
    ) -> bool {
        let mut pages_swept: u32 = 0;
        let mut found_usable_pages = false;
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        while !({
            page = Sweeper::GetSweepingPageSafe((*this).sweeper_, identity);
            page
        })
        .is_null()
        {
            Self::ParallelSweepPage(this, page, identity, sweeping_mode, is_main_thread);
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

    pub unsafe fn ParallelSweepPage(
        this: *mut Self,
        page: *mut NormalPage,
        identity: AllocationSpace,
        sweeping_mode: Sweeper_SweepingMode,
        is_main_thread: bool,
    ) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(page as *mut MutablePage)));
            MutablePage::set_concurrent_sweeping_state(
                page as *mut MutablePage,
                mutable_page_concurrent_sweeping_state::kInProgress,
            );
            let free_space_treatment_mode: FreeSpaceTreatmentMode = if ShouldZapGarbage() {
                free_space_treatment_mode::kZapFreeSpace
            } else {
                free_space_treatment_mode::kIgnoreFreeSpace
            };
            Sweeper::RawSweep(
                (*this).sweeper_,
                page,
                free_space_treatment_mode,
                sweeping_mode,
                if identity == NEW_SPACE {
                    false
                } else {
                    Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::should_reduce_memory(
                        &raw const (*(*this).sweeper_).major_sweeping_state_,
                    )
                },
                is_main_thread,
            );
            Sweeper::AddSweptPage((*this).sweeper_, page, identity);
        }
    }

    pub unsafe fn internal_ContributeAndWaitForPromotedPagesIterationImpl_Lambda_Lambda_454_62c6f(
        this: *mut Self,
        should_yield_callback: Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492,
    ) -> bool {
        if !Sweeper::sweeping_in_progress((*this).sweeper_) {
            return true;
        }
        if !Sweeper::IsIteratingPromotedPages((*this).sweeper_) {
            return true;
        }
        if !Self::internal_ParallelIteratePromotedPagesImpl_Lambda_Lambda_475_74367(this, should_yield_callback) {
            return false;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*(*this).sweeper_).promoted_pages_iteration_notification_mutex_,
        ));
        // Check again that iteration is not yet finished.
        if !Sweeper::IsIteratingPromotedPages((*this).sweeper_) {
            return true;
        }
        if Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492::call(
            &raw const should_yield_callback,
        ) {
            return false;
        }
        ConditionVariable::Wait(
            &raw mut (*(*this).sweeper_).promoted_pages_iteration_notification_variable_,
            &raw mut (*(*this).sweeper_).promoted_pages_iteration_notification_mutex_,
        );
        true
    }

    pub unsafe fn internal_ContributeAndWaitForPromotedPagesIterationImpl_Lambda_Lambda_454_820dc(
        this: *mut Self,
        should_yield_callback: Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_496,
    ) -> bool {
        if !Sweeper::sweeping_in_progress((*this).sweeper_) {
            return true;
        }
        if !Sweeper::IsIteratingPromotedPages((*this).sweeper_) {
            return true;
        }
        if !Self::ParallelIteratePromotedPagesImpl::<
            Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_496,
        >(this, should_yield_callback)
        {
            return false;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*(*this).sweeper_).promoted_pages_iteration_notification_mutex_,
        ));
        // Check again that iteration is not yet finished.
        if !Sweeper::IsIteratingPromotedPages((*this).sweeper_) {
            return true;
        }
        if Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_496::call(
            &raw const should_yield_callback,
        ) {
            return false;
        }
        ConditionVariable::Wait(
            &raw mut (*(*this).sweeper_).promoted_pages_iteration_notification_variable_,
            &raw mut (*(*this).sweeper_).promoted_pages_iteration_notification_mutex_,
        );
        true
    }

    pub unsafe fn internal_ParallelIteratePromotedPagesImpl_Lambda_Lambda_475_74367(
        this: *mut Self,
        should_yield_callback: Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492,
    ) -> bool {
        while !Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492::call(
            &raw const should_yield_callback,
        ) {
            let chunk = Sweeper::GetPromotedPageSafe((*this).sweeper_);
            if chunk.is_null() {
                return true;
            }
            Self::ParallelIteratePromotedPage(this, chunk);
        }
        false
    }

    pub unsafe fn ParallelIteratePromotedPagesImpl<ShouldYieldCallback: Copy>(
        this: *mut Self,
        should_yield_callback: ShouldYieldCallback,
    ) -> bool {
        loop {
            let chunk = Sweeper::GetPromotedPageSafe((*this).sweeper_);
            if chunk.is_null() {
                return true;
            }
            Self::ParallelIteratePromotedPage(this, chunk);
        }
    }

    pub unsafe fn internal_ParallelIteratePromotedPagesImpl_Lambda_Lambda_475_7e3a4(
        this: *mut Self,
        should_yield_callback: Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_502,
    ) -> bool {
        while !Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_502::call(&raw const should_yield_callback) {
            let chunk = Sweeper::GetPromotedPageSafe((*this).sweeper_);
            if chunk.is_null() {
                return true;
            }
            Self::ParallelIteratePromotedPage(this, chunk);
        }
        false
    }

    /// Intended to be called either with a JobDelegate from a job. Returns true
    /// if iteration is finished.
    pub unsafe fn ContributeAndWaitForPromotedPagesIteration_JobDelegate_ptr(
        this: *mut Self,
        delegate: *mut JobDelegate,
    ) -> bool {
        Self::internal_ContributeAndWaitForPromotedPagesIterationImpl_Lambda_Lambda_454_62c6f(
            this,
            Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492 { delegate },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492 {
    pub delegate: *mut JobDelegate,
}

impl Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_492 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ((**((*this).delegate as *const *const JobDelegate_vtable)).ShouldYield)((*this).delegate)
    }
}

impl Sweeper_LocalSweeper {
    pub unsafe fn ContributeAndWaitForPromotedPagesIteration(this: *mut Self) -> bool {
        Self::internal_ContributeAndWaitForPromotedPagesIterationImpl_Lambda_Lambda_454_820dc(
            this,
            Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_496 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_496 {
    pub _empty: u8,
}

impl Sweeper_LocalSweeper_ContributeAndWaitForPromotedPagesIteration_Lambda_496 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { false }
}

impl Sweeper_LocalSweeper {
    pub unsafe fn ParallelIteratePromotedPages_JobDelegate_ptr(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        Self::internal_ParallelIteratePromotedPagesImpl_Lambda_Lambda_475_7e3a4(
            this,
            Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_502 { delegate },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_502 {
    pub delegate: *mut JobDelegate,
}

impl Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_502 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ((**((*this).delegate as *const *const JobDelegate_vtable)).ShouldYield)((*this).delegate)
    }
}

impl Sweeper_LocalSweeper {
    pub unsafe fn ParallelIteratePromotedPages(this: *mut Self) -> bool {
        Self::ParallelIteratePromotedPagesImpl::<Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_506>(
            this,
            Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_506 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_LocalSweeper_ParallelIteratePromotedPages_Lambda_506 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromotedPageRecordMigratedSlotVisitor {
    pub base: NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
    pub host_chunk_: *mut MemoryChunk,
    pub host_page_: *mut MutablePage,
    pub ephemeron_remembered_set_: *mut EphemeronRememberedSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromotedPageRecordMigratedSlotVisitor_vtable {
    pub destroy: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor),
    pub delete: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor),
    pub VisitPointers: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut PromotedPageRecordMigratedSlotVisitor, usize),
}

pub static PromotedPageRecordMigratedSlotVisitor_VTABLE: rt::Const<(
    rt::VTable<PromotedPageRecordMigratedSlotVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PromotedPageRecordMigratedSlotVisitor_vtable {
        destroy: PromotedPageRecordMigratedSlotVisitor::dtor,
        delete: |p0| unsafe {
            PromotedPageRecordMigratedSlotVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::VisitInstructionStreamPointer(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitCustomWeakPointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitCodeTarget: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::VisitCodeTarget(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::VisitEmbeddedPointer(
                p0 as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitExternalReference: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitExternalReference(p0, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitInternalReference(p0, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitExternalPointer: |p0, p1, p2| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            PromotedPageRecordMigratedSlotVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
        },
    },
},));

impl PromotedPageRecordMigratedSlotVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NewSpaceVisitor::<Self>::internal_dtor_d2b45(this as *mut NewSpaceVisitor<Self>);
    }

    #[inline]
    pub unsafe fn new(host_page: *mut MutablePage) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<Self>::internal_new_Isolate_ptr_7baea(Heap::isolate(BasePage::heap(
                host_page as *const BasePage,
            ))),
            host_chunk_: BasePage::Chunk(host_page as *mut BasePage),
            host_page_: host_page,
            ephemeron_remembered_set_: Heap::ephemeron_remembered_set(BasePage::heap(host_page as *const BasePage)),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const PromotedPageRecordMigratedSlotVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, object: Tagged_HeapObject) {
        let map = HeapObject::map(object.op_arrow());
        if Map::ObjectFieldsFrom(Map::visitor_id(map.op_arrow())) == object_fields::kDataOnly {
            return;
        }
        HeapVisitor::<Self>::internal_Visit_Tagged_Map_Tagged_HeapObject_0efd9(
            &raw mut (*this).base.base.base,
            map,
            object,
        );
    }

    #[inline(always)]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        Self::VisitObjectImpl_Tagged_Map(
            this,
            host,
            HeapObject::map(host.op_arrow()),
            HeapObject::map_slot(host.op_arrow()).base.address(),
        );
    }

    #[inline(always)]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, p, p.base.internal_op_add_u32_const_c2153(1));
    }

    #[inline(always)]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, p, p.base.internal_op_add_u32_const_28566(1));
    }

    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn VisitJSArrayBuffer(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let extension = JSArrayBuffer::extension(object.op_arrow());
        if !extension.is_null() {
            ArrayBufferExtension::YoungMarkPromoted(extension);
        }
        HeapVisitor::<Self>::internal_VisitJSArrayBuffer_Tagged_Map_Tagged_JSArrayBuffer_MaybeObjectSize_e76b9(
            &raw mut (*(this as *mut NewSpaceVisitor<Self>)).base.base,
            map,
            object,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        p3: MaybeObjectSize,
    ) -> usize {
        HeapVisitor::<Self>::internal_VisitMapPointerIfNeeded_Tagged_HeapObject_221_517d3(
            &raw mut (*(this as *mut NewSpaceVisitor<Self>)).base.base,
            table.base,
        );
        let mut indices = flat_hash_set_i32_Hash_i32_e113::absl_new_5aaa5();
        let _indices = rt::guard(&raw mut indices);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let value_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i) as u32,
                );
                Self::VisitPointer(this, table.base, value_slot);
                let key_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                        { kEntrySize },
                        { kElementsStartIndex },
                    >(i) as u32,
                );
                let key = key_slot.Acquire_Load();
                let mut key_object = Tagged_HeapObject::new();
                if !key
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                        &raw mut key_object,
                    )
                {
                    break 'next;
                }
                // With sticky mark-bits we don't need to update the remembered set for
                // just promoted objects, since everything is promoted.
                if !FlagValues::sticky_mark_bits.to_bool()
                    && HeapLayout::InYoungGeneration_Tagged_HeapObject(key_object)
                {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::insert_i32(
                        &raw mut indices.base,
                        i.as_int(),
                    );
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if !container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::empty(&raw const indices.base) {
            EphemeronRememberedSet::RecordEphemeronKeyWrites(
                (*this).ephemeron_remembered_set_,
                table,
                &mut rt::scoped(flat_hash_set_i32_Hash_i32_e113::absl_new_T_46921(&raw mut indices)).0,
            );
        }
        EphemeronHashTable_BodyDescriptor::SizeOf(map, table.base) as usize
    }

    /// Entries that are skipped for recording.
    #[inline]
    pub unsafe fn VisitExternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitInternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {}

    #[inline(always)]
    pub unsafe fn VisitObjectImpl_Tagged_Map(
        this: *mut Self,
        host: Tagged_HeapObject,
        object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: usize,
    ) {
        let mut value_heap_object = Tagged_HeapObject::new();
        if !object
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_heap_object,
            )
        {
            return;
        }
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::sticky_mark_bits.to_bool() && (*value_chunk).InYoungGeneration() {
            RememberedSet::<1>::internal_Insert_MutablePage_ptr_usize_95_e484f::<1>(
                (*this).host_page_,
                MemoryChunk::Offset((*this).host_chunk_, slot),
            );
        } else if MemoryChunk::InWritableSharedSpace(value_chunk) {
            RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
                (*this).host_page_,
                MemoryChunk::Offset((*this).host_chunk_, slot),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitObjectImpl_Tagged_Object(
        this: *mut Self,
        host: Tagged_HeapObject,
        object: Tagged_Object,
        slot: usize,
    ) {
        let mut value_heap_object = Tagged_HeapObject::new();
        if !object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_heap_object,
            )
        {
            return;
        }
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::sticky_mark_bits.to_bool() && (*value_chunk).InYoungGeneration() {
            RememberedSet::<1>::internal_Insert_MutablePage_ptr_usize_95_e484f::<1>(
                (*this).host_page_,
                MemoryChunk::Offset((*this).host_chunk_, slot),
            );
        } else if MemoryChunk::InWritableSharedSpace(value_chunk) {
            RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
                (*this).host_page_,
                MemoryChunk::Offset((*this).host_chunk_, slot),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitObjectImpl_Tagged_MaybeObject(
        this: *mut Self,
        host: Tagged_HeapObject,
        object: Tagged_MaybeObject,
        slot: usize,
    ) {
        let mut value_heap_object = Tagged_HeapObject::new();
        if !object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut value_heap_object,
            )
        {
            return;
        }
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value_heap_object);
        // With sticky mark-bits we don't need to update the remembered set for
        // just promoted objects, since everything is promoted.
        if !FlagValues::sticky_mark_bits.to_bool() && (*value_chunk).InYoungGeneration() {
            RememberedSet::<1>::internal_Insert_MutablePage_ptr_usize_95_e484f::<1>(
                (*this).host_page_,
                MemoryChunk::Offset((*this).host_chunk_, slot),
            );
        } else if MemoryChunk::InWritableSharedSpace(value_chunk) {
            RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
                (*this).host_page_,
                MemoryChunk::Offset((*this).host_chunk_, slot),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            let target =
                slot.Relaxed_Load(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base.base.base));
            Self::VisitObjectImpl_Tagged_MaybeObject(this, host, target, slot.base.address());
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            let target = slot.Relaxed_Load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(
                &raw const (*this).base.base.base.base,
            ));
            Self::VisitObjectImpl_Tagged_Object(this, host, target, slot.base.address());
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }
}

pub type ZappingMode = i32;
pub mod zapping_mode {
    pub const kNone: i32 = 0;
    pub const kCreateFillers: i32 = 1;
    pub const kCreateFillersAndZap: i32 = 2;
}

pub unsafe fn ShouldZapDeadObjectsOnPage() -> ZappingMode {
    if ShouldZapGarbage() || (*v8_flags.p()).track_gc_object_stats.to_bool() {
        // We need to zap and create fillers on promoted pages when
        // --track-gc-object-stats is enabled because it expects all dead objects to
        // still be valid objects. Dead object on promoted pages may otherwise
        // contain invalid old-to-new references to pages that are gone or were
        // already reallocated.
        return zapping_mode::kCreateFillersAndZap;
    }
    // Conservative stack scanning requires fillers over all dead objects
    // otherwise a false reference found on stack may result in resurrecting a
    // dead object.
    if (*v8_flags.p()).conservative_stack_scanning.to_bool() {
        zapping_mode::kCreateFillers
    } else {
        zapping_mode::kNone
    }
}

pub unsafe fn ZapDeadObjectsInRange(heap: *mut Heap, dead_start: usize, dead_end: usize, zapping_mode: ZappingMode) {
    if dead_end != dead_start {
        let free_size = dead_end.wrapping_sub(dead_start);
        if zapping_mode == zapping_mode::kCreateFillersAndZap {
            AtomicZapBlock(dead_start, free_size);
        }
        let mut free_space = rt::room!(WritableFreeSpace);
        WritableFreeSpace::ForNonExecutableMemory(&raw mut free_space, dead_start, free_size);
        Heap::CreateFillerObjectAtBackground(heap, &raw const free_space);
    }
}

impl Sweeper_LocalSweeper {
    pub unsafe fn ParallelIteratePromotedPage(this: *mut Self, page: *mut MutablePage) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(page)));
            MutablePage::set_concurrent_sweeping_state(page, mutable_page_concurrent_sweeping_state::kInProgress);
            let mut record_visitor = PromotedPageRecordMigratedSlotVisitor::new(page);
            let is_large_page = BasePage::is_large(page as *const BasePage);
            if is_large_page {
                PromotedPageRecordMigratedSlotVisitor::Process(
                    &raw mut record_visitor,
                    LargePage::GetObject(SbxCast_LargePage_MutablePage(page, SourceLocation::CurrentIfDebug())),
                );
                MutablePage::ReleaseSlotSet(page, SURVIVOR_TO_EXTERNAL_POINTER);
            } else {
                let zapping_mode = ShouldZapDeadObjectsOnPage();
                let mut dead_start = BasePage::area_start(page as *const BasePage);
                let mut range_1 = LiveObjectRange::<1>::new(page as *const NormalPage);
                let mut begin_1 = LiveObjectRange::<1>::internal_begin_9a9d4(&raw mut range_1);
                let end_1 = LiveObjectRange::<1>::end(&raw mut range_1);
                while LiveObjectRange_iterator::<1>::op_ne(&raw const begin_1, end_1) {
                    let mut parts = LiveObjectRange_iterator::<1>::op_deref(&raw mut begin_1);
                    let object =
                        __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
                    let size =
                        __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
                    PromotedPageRecordMigratedSlotVisitor::Process(&raw mut record_visitor, *object);
                    if zapping_mode != zapping_mode::kNone {
                        let dead_end = (*object).address();
                        ZapDeadObjectsInRange((*(*this).sweeper_).heap_, dead_start, dead_end, zapping_mode);
                        dead_start = dead_end
                            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
                    }
                    LiveObjectRange_iterator::<1>::internal_op_inc_ea138(&raw mut begin_1);
                }
                if zapping_mode != zapping_mode::kNone {
                    ZapDeadObjectsInRange(
                        (*(*this).sweeper_).heap_,
                        dead_start,
                        BasePage::area_end(page as *const BasePage),
                        zapping_mode,
                    );
                }
            }
            MutablePage::ClearLiveness_1(page);
            Sweeper::NotifyPromotedPageIterationFinished((*this).sweeper_, page);
        }
    }
}

impl Sweeper {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).marking_state_ = Heap::non_atomic_marking_state((*this).heap_);
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).cv_page_swept_);
        rt::construct_array(
            &raw mut (*this).swept_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a,
            rt::len(&raw const (*this).swept_list_),
            |e_1| *e_1 = __Cr_vector_NormalPage_ptr_f8e8a::new(),
        );
        rt::construct_array(
            &raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a,
            rt::len(&raw const (*this).sweeping_list_),
            |e_2| *e_2 = __Cr_vector_NormalPage_ptr_f8e8a::new(),
        );
        (*this).has_sweeping_work_ = [
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
        ];
        (*this).has_swept_pages_ = [
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
        ];
        (*this).sweeping_list_for_promoted_page_iteration_ = vector_MutablePage_ptr::new();
        (*this).main_thread_local_sweeper_ = Sweeper_LocalSweeper::new(this);
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::ctor(&raw mut (*this).major_sweeping_state_, this);
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::ctor(&raw mut (*this).minor_sweeping_state_, this);
        (*this).promoted_pages_for_iteration_count_ = 0;
        (*this).iterated_promoted_pages_count_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        Mutex::ctor(&raw mut (*this).promoted_pages_iteration_notification_mutex_);
        ConditionVariable::ctor(&raw mut (*this).promoted_pages_iteration_notification_variable_);
        (*this).promoted_page_iteration_in_progress_ =
            __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
    }

    pub unsafe fn dtor(this: *mut Self) {
        ConditionVariable::dtor(&raw mut (*this).promoted_pages_iteration_notification_variable_);
        Mutex::dtor(&raw mut (*this).promoted_pages_iteration_notification_mutex_);
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::dtor(&raw mut (*this).minor_sweeping_state_);
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::dtor(&raw mut (*this).major_sweeping_state_);
        vector_MutablePage_ptr::__Cr_dtor_6810b(&raw mut (*this).sweeping_list_for_promoted_page_iteration_);
        rt::destroy_array(
            &raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a,
            rt::len(&raw const (*this).sweeping_list_),
        );
        rt::destroy_array(
            &raw mut (*this).swept_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a,
            rt::len(&raw const (*this).swept_list_),
        );
        ConditionVariable::dtor(&raw mut (*this).cv_page_swept_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn TearDown(this: *mut Self) {
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::StopConcurrentSweeping(
            &raw mut (*this).minor_sweeping_state_,
        );
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::StopConcurrentSweeping(
            &raw mut (*this).major_sweeping_state_,
        );
    }

    pub unsafe fn InitializeMajorSweeping(this: *mut Self) {
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::InitializeSweeping(
            &raw mut (*this).major_sweeping_state_,
        );
    }

    pub unsafe fn InitializeMinorSweeping(this: *mut Self) {
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::InitializeSweeping(
            &raw mut (*this).minor_sweeping_state_,
        );
    }
}

#[inline(always)]
pub unsafe fn ComparePagesForSweepingOrder(a: *const NormalPage, b: *const NormalPage) -> bool {
    // Prioritize pages that can be allocated on.
    if BasePage::never_allocate_on_chunk(a as *const BasePage)
        != BasePage::never_allocate_on_chunk(b as *const BasePage)
    {
        return BasePage::never_allocate_on_chunk(a as *const BasePage);
    }
    // We sort in descending order of live bytes, i.e., ascending order of
    // free bytes, because GetSweepingPageSafe returns pages in reverse order.
    // This works automatically for black allocated pages, since we set live bytes
    // for them to the area size.
    MutablePage::live_bytes(a as *const MutablePage) > MutablePage::live_bytes(b as *const MutablePage)
}

impl Sweeper {
    /// After calling this function sweeping is considered to be in progress
    /// and the main thread can sweep lazily, but the background sweeper tasks
    /// are not running yet.
    pub unsafe fn StartMajorSweeping(this: *mut Self) {
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::StartSweeping(
            &raw mut (*this).major_sweeping_state_,
        );
        Self::internal_ForAllSweepingSpaces_Lambda_Lambda_const_210_19752(
            this,
            Sweeper_StartMajorSweeping_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_StartMajorSweeping_Lambda {
    pub this_: *mut Sweeper,
}

impl Sweeper_StartMajorSweeping_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, space: AllocationSpace) {
        // Sorting is done in order to make compaction more efficient: by sweeping
        // pages with the most free bytes first, we make it more likely that when
        // evacuating a page, already swept pages will have enough free bytes to
        // hold the objects to move (and therefore, we won't need to wait for more
        // pages to be swept in order to move those objects).
        let space_index = Sweeper::GetSweepSpaceIndex(space);
        sort_6e4c(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(
                (&raw mut (*(*this).this_).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(space_index as isize),
            ),
            __Cr_vector_NormalPage_ptr_f8e8a::end(
                (&raw mut (*(*this).this_).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(space_index as isize),
            ),
            Some(ComparePagesForSweepingOrder),
        );
    }
}

impl Sweeper {
    pub unsafe fn StartMinorSweeping(this: *mut Self) {
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::StartSweeping(
            &raw mut (*this).minor_sweeping_state_,
        );
        let new_space_index = Self::GetSweepSpaceIndex(kNewSpace);
        sort_6e4c(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(
                (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(new_space_index as isize),
            ),
            __Cr_vector_NormalPage_ptr_f8e8a::end(
                (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(new_space_index as isize),
            ),
            Some(ComparePagesForSweepingOrder),
        );
    }
}

pub unsafe fn ShouldUpdateRememberedSets(heap: *mut Heap) -> bool {
    if FlagValues::sticky_mark_bits.to_bool() {
        // TODO(333906585): Update OLD_TO_SHARED remembered set for promoted
        // objects.
        return false;
    }
    let this_1 = Heap::new_space(heap) as *const BaseSpace;
    if ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1) > 0 {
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
    pub unsafe fn StartMajorSweeperTasks(this: *mut Self) {
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::internal_StartConcurrentSweeping_11bd3(
            &raw mut (*this).major_sweeping_state_,
        );
    }
}

pub unsafe fn ZapDeadObjectsOnPage(heap: *mut Heap, p: *mut NormalPage) {
    let zapping_mode = ShouldZapDeadObjectsOnPage();
    if zapping_mode == zapping_mode::kNone {
        return;
    }
    let mut dead_start = BasePage::area_start(p as *const BasePage);
    // Iterate over the page using the live objects.
    let mut range_1 = LiveObjectRange::<0>::new(p);
    let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_1);
    let end_1 = LiveObjectRange::<0>::end(&raw mut range_1);
    while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
        let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
        let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
        let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
        let dead_end = (*object).address();
        ZapDeadObjectsInRange(heap, dead_start, dead_end, zapping_mode);
        dead_start = dead_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
        LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
    }
    ZapDeadObjectsInRange(heap, dead_start, BasePage::area_end(p as *const BasePage), zapping_mode);
}

pub unsafe fn ClearPromotedPages(heap: *mut Heap, pages: *mut vector_MutablePage_ptr) {
    for page in rt::values(vector_MutablePage_ptr::begin(pages).__i_, vector_MutablePage_ptr::end(pages).__i_) {
        if !BasePage::is_large(page as *const BasePage) {
            ZapDeadObjectsOnPage(heap, page as *mut NormalPage);
        }
        MutablePage::ClearLiveness_1(page);
        MutablePage::set_concurrent_sweeping_state(page, mutable_page_concurrent_sweeping_state::kDone);
    }
}

impl Sweeper {
    pub unsafe fn StartMinorSweeperTasks(this: *mut Self) {
        let mut promoted_pages_for_clearing = vector_MutablePage_ptr::new();
        let _promoted_pages_for_clearing = rt::guard(&raw mut promoted_pages_for_clearing);
        if (*this).promoted_pages_for_iteration_count_ > 0 {
            if ShouldUpdateRememberedSets((*this).heap_) {
                __atomic_base_bool_0::store(
                    &raw mut (*this).promoted_page_iteration_in_progress_.base,
                    true,
                    memory_order_release,
                );
            } else {
                vector_MutablePage_ptr::swap(
                    &raw mut promoted_pages_for_clearing,
                    &raw mut (*this).sweeping_list_for_promoted_page_iteration_,
                );
                (*this).promoted_pages_for_iteration_count_ = 0;
            }
        }
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::internal_StartConcurrentSweeping_a1993(
            &raw mut (*this).minor_sweeping_state_,
        );
        {
            rt::temp!(t_1, vector_MutablePage_ptr);
            ClearPromotedPages((*this).heap_, {
                vector_MutablePage_ptr::__Cr_ctor_T_b7b0f(t_1.p(), &raw const promoted_pages_for_clearing);
                t_1.live()
            });
        }
    }

    pub unsafe fn GetSweptPageSafe(this: *mut Self, space: *mut PagedSpaceBase) -> *mut NormalPage {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let list = (&raw mut (*this).swept_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
            .offset(Self::GetSweepSpaceIndex(BaseSpace::identity(space as *const BaseSpace)) as isize);
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        if !__Cr_vector_NormalPage_ptr_f8e8a::empty(list) {
            page = *__Cr_vector_NormalPage_ptr_f8e8a::back(list);
            __Cr_vector_NormalPage_ptr_f8e8a::__Cr_pop_back_a6347(list);
        }
        if __Cr_vector_NormalPage_ptr_f8e8a::empty(list) {
            __atomic_base_bool_0::store(
                (&raw mut (*this).has_swept_pages_ as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                    .offset(Self::GetSweepSpaceIndex(BaseSpace::identity(space as *const BaseSpace)) as isize)
                    as *mut __atomic_base_bool_0,
                false,
                memory_order_release,
            );
        }
        page
    }

    pub unsafe fn GetAllSweptPagesSafe(
        ret: *mut __Cr_vector_NormalPage_ptr_f8e8a,
        this: *mut Self,
        space: *mut PagedSpaceBase,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        *ret = __Cr_vector_NormalPage_ptr_f8e8a::new();
        let _list = rt::guard(ret);
        __Cr_vector_NormalPage_ptr_f8e8a::swap(
            ret,
            (&raw mut (*this).swept_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                .offset(Self::GetSweepSpaceIndex(BaseSpace::identity(space as *const BaseSpace)) as isize),
        );
        __atomic_base_bool_0::store(
            (&raw mut (*this).has_swept_pages_ as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                .offset(Self::GetSweepSpaceIndex(BaseSpace::identity(space as *const BaseSpace)) as isize)
                as *mut __atomic_base_bool_0,
            false,
            memory_order_release,
        );
        core::mem::forget(_list);
    }

    /// Finishes all major sweeping tasks/work without changing the sweeping state.
    pub unsafe fn FinishMajorJobs(this: *mut Self) {
        if !Self::major_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::IsMainThread((*this).heap_);
            let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                if is_main_thread { GCTracer_Scope::MC_SWEEP } else { GCTracer_Scope::MC_BACKGROUND_SWEEPING },
                if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground },
            ));
            Self::internal_ForAllSweepingSpaces_Lambda_Lambda_const_210_b6670(
                this,
                Sweeper_FinishMajorJobs_Lambda_928 { this_: this, is_main_thread },
            );
        }
        // Join all concurrent tasks.
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::JoinSweeping(
            &raw mut (*this).major_sweeping_state_,
        );
        // All jobs are done but we still remain in sweeping state here.
        Self::internal_ForAllSweepingSpaces_Lambda_Lambda_const_210_230c9(
            this,
            Sweeper_FinishMajorJobs_Lambda_940 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_FinishMajorJobs_Lambda_928 {
    pub this_: *mut Sweeper,
    pub is_main_thread: bool,
}

impl Sweeper_FinishMajorJobs_Lambda_928 {
    #[inline]
    pub unsafe fn call(this: *const Self, space: AllocationSpace) {
        if space == NEW_SPACE {
            return;
        }
        Sweeper_LocalSweeper::ParallelSweepSpace(
            &raw mut (*(*this).this_).main_thread_local_sweeper_,
            space,
            sweeper_sweeping_mode::kLazyOrConcurrent,
            (*this).is_main_thread,
            u32::MAX,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_FinishMajorJobs_Lambda_940 {
    pub this_: *mut Sweeper,
}

impl Sweeper_FinishMajorJobs_Lambda_940 {
    #[inline]
    pub unsafe fn call(this: *const Self, space: AllocationSpace) {
        if space == NEW_SPACE {
            return;
        }
        rt::check!(
            __Cr_vector_NormalPage_ptr_f8e8a::empty(
                (&raw mut (*(*this).this_).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(Sweeper::GetSweepSpaceIndex(space) as isize)
            ),
            V8_Fatal,
            c"sweeping_list_[GetSweepSpaceIndex(space)].empty()"
        );
    }
}

impl Sweeper {
    /// Finishes all major sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn EnsureMajorCompleted(this: *mut Self) {
        // If sweeping is not completed or not running at all, we try to complete it
        // here.

        if Self::minor_sweeping_in_progress(this) {
            let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MINOR_MS_COMPLETE_SWEEPING,
                thread_kind::kMain,
            ));
            // TODO(40096225): When finalizing sweeping for a starting a new major GC,
            // OLD_TO_NEW is no longer needed. If this is the main isolate, we could
            // cancel promoted page iteration instead of finishing it.
            Self::EnsureMinorCompleted(this);
        }
        if Self::major_sweeping_in_progress(this) {
            let _gc_tracer_scope5 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_COMPLETE_SWEEPING,
                thread_kind::kMain,
            ));
            // Discard all pooled pages on memory-reducing GCs.
            if Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::should_reduce_memory(
                &raw const (*this).major_sweeping_state_,
            ) {
                MemoryAllocator::ReleasePooledChunksImmediately(Heap::memory_allocator((*this).heap_));
            }
            Self::FinishMajorJobs(this);
            Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::FinishSweeping(
                &raw mut (*this).major_sweeping_state_,
            );
            // Sweeping should not add pages to the pool.
        }
    }

    /// Finishes all minor sweeping tasks/work without changing the sweeping state.
    pub unsafe fn FinishMinorJobs(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::IsMainThread((*this).heap_);
            let _gc_tracer_scope6 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                if is_main_thread {
                    GCTracer_Scope::MINOR_MS_SWEEP
                } else {
                    GCTracer_Scope::MINOR_MS_BACKGROUND_SWEEPING
                },
                if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground },
            ));
            Sweeper_LocalSweeper::ParallelSweepSpace(
                &raw mut (*this).main_thread_local_sweeper_,
                kNewSpace,
                sweeper_sweeping_mode::kLazyOrConcurrent,
                is_main_thread,
                u32::MAX,
            );
            // Array buffer sweeper may have grabbed a page for iteration to contribute.
            // Wait until it has finished iterating.
            Sweeper_LocalSweeper::ContributeAndWaitForPromotedPagesIteration(
                &raw mut (*this).main_thread_local_sweeper_,
            );
        }
        // Join all concurrent tasks.
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::JoinSweeping(
            &raw mut (*this).minor_sweeping_state_,
        );
        // All jobs are done but we still remain in sweeping state here.
        rt::check!(
            __Cr_vector_NormalPage_ptr_f8e8a::empty(
                (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(Self::GetSweepSpaceIndex(kNewSpace) as isize)
            ),
            V8_Fatal,
            c"sweeping_list_[GetSweepSpaceIndex(kNewSpace)].empty()"
        );
        rt::check!(
            vector_MutablePage_ptr::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration_),
            V8_Fatal,
            c"sweeping_list_for_promoted_page_iteration_.empty()"
        );
    }

    /// Finishes all minor sweeping tasks/work and resets sweeping state to NOT in
    /// progress.
    pub unsafe fn EnsureMinorCompleted(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        Self::FinishMinorJobs(this);
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::FinishSweeping(
            &raw mut (*this).minor_sweeping_state_,
        );
        (*this).promoted_pages_for_iteration_count_ = 0;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*this).iterated_promoted_pages_count_,
            0,
        );
    }

    pub unsafe fn AreMinorSweeperTasksRunning(this: *const Self) -> bool {
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::HasActiveJob(
            &raw const (*this).minor_sweeping_state_,
        )
    }

    pub unsafe fn AreMajorSweeperTasksRunning(this: *const Self) -> bool {
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::HasActiveJob(
            &raw const (*this).major_sweeping_state_,
        )
    }

    pub unsafe fn UsingMajorSweeperTasks(this: *const Self) -> bool {
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::HasValidJob(
            &raw const (*this).major_sweeping_state_,
        )
    }

    /// Helper function for RawSweep. Depending on the FreeListRebuildingMode and
    /// FreeSpaceTreatmentMode this function may add the free memory to a free
    /// list, make the memory iterable, clear it, and return the free memory to
    /// the operating system.
    #[inline(always)]
    pub unsafe fn FreeAndProcessFreedMemory(
        this: *mut Self,
        free_start: usize,
        free_end: usize,
        page: *mut NormalPage,
        space: *mut Space,
        free_space_treatment_mode: FreeSpaceTreatmentMode,
        should_reduce_memory: bool,
    ) -> usize {
        let _cmp = CmpGTImpl_usize_usize(free_end, free_start);
        rt::check!(_cmp, V8_Fatal, c"free_end > free_start");
        let size = free_end.wrapping_sub(free_start);
        if free_space_treatment_mode == free_space_treatment_mode::kZapFreeSpace {
            rt::local!(memory_modification_scope, CodePageMemoryModificationScopeForDebugging);
            CodePageMemoryModificationScopeForDebugging::ctor(memory_modification_scope, page as *mut BasePage);
            let _memory_modification_scope = rt::guard(memory_modification_scope);
            AtomicZapBlock(free_start, size);
        }
        let freed_bytes = PagedSpaceBase::FreeDuringSweep(space as *mut PagedSpaceBase, free_start, size);
        if should_reduce_memory {
            Self::ZeroOrDiscardUnusedMemory(this, page, free_start, size);
        }
        if FlagValues::sticky_mark_bits.to_bool() {
            // Clear the bitmap, since fillers or slack may still be marked from black
            // allocation.
            MarkingBitmap::ClearRange_1(
                MutablePage::marking_bitmap(page as *mut MutablePage),
                MarkingBitmap::AddressToIndex(free_start),
                MarkingBitmap::AddressToIndex(free_end),
            );
        }
        freed_bytes
    }

    pub unsafe fn ComputeDiscardMemoryArea(start: usize, end: usize) -> __Cr_optional_15d95<AddressRegion> {
        let page_size = MemoryAllocator::GetCommitPageSize() as usize;
        let discard_start = RoundUp_usize(start, page_size as isize);
        let discard_end = RoundDown_usize(end, page_size as isize);
        if discard_start < discard_end {
            __Cr_optional_15d95::<AddressRegion>::__Cr_new_T_389_124fd(AddressRegion::new_usize(
                discard_start,
                discard_end.wrapping_sub(discard_start),
            ))
        } else {
            __Cr_optional_15d95::<AddressRegion>::__Cr_new_0c043()
        }
    }

    pub unsafe fn ZeroOrDiscardUnusedMemory(this: *mut Self, page: *mut NormalPage, addr: usize, size: usize) {
        if size < size_of::<FreeSpace>() {
            return;
        }
        let unused_start = addr.wrapping_add(size_of::<FreeSpace>());
        let unused_end = addr.wrapping_add(size);
        let mut scope =
            __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_new_5e35f();
        let _scope = rt::guard(&raw mut scope);
        if BasePage::is_executable(page as *const BasePage) {
            __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::emplace_i8_array_ref::<27>(&raw mut scope, c"For zeroing unused memory.".as_ptr() as *const [i8; 27]);
        }
        let discard_area = Self::ComputeDiscardMemoryArea(unused_start, unused_end);
        let kDiscardEmptyPages = true;
        if kDiscardEmptyPages && __Cr_optional_15d95::<AddressRegion>::__Cr_to_bool_const_7821f(&raw const discard_area)
        {
            let page_allocator = MemoryAllocator::page_allocator(
                Heap::memory_allocator((*this).heap_),
                BasePage::owner_identity(page as *const BasePage),
            );
            rt::check!(((**(page_allocator as *const *const PageAllocator_vtable)).DiscardSystemPages)(page_allocator, (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_const_ae4a1(&raw const discard_area)).begin() as *mut rt::c_void, (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_const_ae4a1(&raw const discard_area)).size()), V8_Fatal, c"page_allocator->DiscardSystemPages( reinterpret_cast<void*>(discard_area->begin()), discard_area->size())");
            if (*v8_flags.p()).zero_unused_memory.to_bool() {
                // Now zero unused memory right before and after the discarded OS pages to
                // help with OS page compression.
                rt::memset(
                    unused_start as *mut rt::c_void,
                    0i32,
                    (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_const_ae4a1(&raw const discard_area))
                        .begin()
                        .wrapping_sub(unused_start),
                );
                rt::memset(
                    (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_const_ae4a1(&raw const discard_area)).end()
                        as *mut rt::c_void,
                    0i32,
                    unused_end.wrapping_sub(
                        (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_const_ae4a1(&raw const discard_area))
                            .end(),
                    ),
                );
            }
        } else if (*v8_flags.p()).zero_unused_memory.to_bool() {
            // Unused memory does not span a full OS page. Simply clear all of the
            // unused memory. This helps with OS page compression.
            rt::memset(unused_start as *mut rt::c_void, 0i32, unused_end.wrapping_sub(unused_start));
        }
    }

    /// Helper function for RawSweep. Handle remembered set entries in the freed
    /// memory which require clearing.
    #[inline(always)]
    pub unsafe fn CleanupRememberedSetEntriesForFreedMemory(
        this: *mut Self,
        free_start: usize,
        free_end: usize,
        page: *mut NormalPage,
        record_free_ranges: bool,
        free_ranges_map: *mut map_u32_u32,
        sweeping_mode: Sweeper_SweepingMode,
    ) {
        if sweeping_mode == sweeper_sweeping_mode::kEagerDuringGC {
            // New space and in consequence the old-to-new remembered set is always
            // empty after a full GC, so we do not need to remove from it after the full
            // GC. However, we wouldn't even be allowed to do that, since the main
            // thread then owns the old-to-new remembered set. Removing from it from a
            // sweeper thread would race with the main thread.
            RememberedSet::<0>::RemoveRange::<0>(page as *mut MutablePage, free_start, free_end, KEEP_EMPTY_BUCKETS);
            RememberedSet::<1>::RemoveRange::<1>(page as *mut MutablePage, free_start, free_end, KEEP_EMPTY_BUCKETS);
            // While we only add old-to-old slots on live objects, we can still end up
            // with old-to-old slots in free memory with e.g. right-trimming of objects.
            RememberedSet::<2>::RemoveRange::<2>(page as *mut MutablePage, free_start, free_end, KEEP_EMPTY_BUCKETS);
            RememberedSet::<5>::RemoveRange::<5>(page as *mut MutablePage, free_start, free_end, KEEP_EMPTY_BUCKETS);
        }
        // Old-to-shared isn't reset after a full GC, so needs to be cleaned both
        // during and after a full GC.
        RememberedSet::<3>::RemoveRange::<3>(page as *mut MutablePage, free_start, free_end, KEEP_EMPTY_BUCKETS);
        RememberedSet::<6>::RemoveRange::<6>(page as *mut MutablePage, free_start, free_end, KEEP_EMPTY_BUCKETS);
        if record_free_ranges {
            let chunk = BasePage::Chunk(page as *mut BasePage);
            map_u32_u32::__Cr_insert_T_1195_73e39(
                free_ranges_map,
                &mut pair::<u32, u32>::__Cr_new_T_T_155_a811d(
                    MemoryChunk::Offset(chunk, free_start) as u32,
                    MemoryChunk::Offset(chunk, free_end) as u32,
                ),
            );
        }
    }

    /// Helper function for RawSweep. Clears invalid typed slots in the given free
    /// ranges.
    pub unsafe fn CleanupTypedSlotsInFreeMemory(
        this: *mut Self,
        page: *mut NormalPage,
        free_ranges_map: *const map_u32_u32,
        sweeping_mode: Sweeper_SweepingMode,
    ) {
        // No support for typed trusted-to-shared-trusted pointers.
        if sweeping_mode == sweeper_sweeping_mode::kEagerDuringGC {
            NormalPage::ClearTypedSlotsInFreeMemory::<0>(page, free_ranges_map);
            // Typed old-to-old slot sets are only ever recorded in live code objects.
            // Also code objects are never right-trimmed, so there cannot be any slots
            // in a free range.
            NormalPage::ClearTypedSlotsInFreeMemory::<3>(page, free_ranges_map);
            return;
        }
        // After a full GC there are no old-to-new typed slots. The main thread
        // could create new slots but not in a free range.
        NormalPage::ClearTypedSlotsInFreeMemory::<3>(page, free_ranges_map);
    }

    /// Helper function for RawSweep. Clears the mark bits and ensures consistency
    /// of live bytes.
    pub unsafe fn ClearMarkBitsAndHandleLivenessStatistics(this: *mut Self, page: *mut NormalPage, live_bytes: usize) {
        if !FlagValues::sticky_mark_bits.to_bool() {
            MarkingBitmap::Clear_1(MutablePage::marking_bitmap(page as *mut MutablePage));
        }
        // Keep the old live bytes counter of the page until RefillFreeList, where
        // the space size is refined.
        // The allocated_bytes() counter is precisely the total size of objects.
    }

    pub unsafe fn RawSweep(
        this: *mut Self,
        mut p: *mut NormalPage,
        mut free_space_treatment_mode: FreeSpaceTreatmentMode,
        mut sweeping_mode: Sweeper_SweepingMode,
        mut should_reduce_memory: bool,
        mut is_main_thread: bool,
    ) {
        let mut space = MutablePage::owner(p as *const MutablePage);
        // Phase 1: Prepare the page for sweeping.

        let mut active_system_pages_after_sweeping = __Cr_optional_15d95::<ActiveSystemPages>::__Cr_new_0c043();
        if should_reduce_memory {
            // Only decrement counter when we discard unused system pages.
            __Cr_optional_15d95::<ActiveSystemPages>::__Cr_op_assign_T_444_1bbeb(
                &raw mut active_system_pages_after_sweeping,
                ActiveSystemPages::new(),
            );
            ActiveSystemPages::Init(
                __Cr_optional_15d95::<ActiveSystemPages>::__Cr_op_arrow_020a9(
                    &raw mut active_system_pages_after_sweeping,
                ),
                size_of::<MemoryChunk>(),
                MemoryAllocator::GetCommitPageSizeBits() as usize,
                NormalPage::kPageSize as usize,
            );
        }
        // Phase 2: Free the non-live memory and clean-up the regular remembered set
        // entires.

        // Liveness and freeing statistics.
        let mut live_bytes: usize = 0;
        // Promoted pages have no interesting remebered sets yet.
        let mut record_free_ranges = !MutablePage::internal_typed_slot_set_140_b3f8d::<0>(p as *mut MutablePage)
            .is_null()
            || !MutablePage::internal_typed_slot_set_140_b3f8d::<2>(p as *mut MutablePage).is_null()
            || !MutablePage::internal_typed_slot_set_140_b3f8d::<3>(p as *mut MutablePage).is_null();
        // The free ranges map is used for filtering typed slots.
        rt::local!(free_ranges_map, map_u32_u32);
        map_u32_u32::ctor(free_ranges_map);
        let _free_ranges_map = rt::guard(free_ranges_map);
        // Iterate over the page using the live objects and free the memory before
        // the given live object.
        let mut free_start = BasePage::area_start(p as *const BasePage);
        let sweep_live_objects = Sweeper_RawSweep_Lambda {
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
        if (is_main_thread || sweeping_mode == sweeper_sweeping_mode::kEagerDuringGC)
            && !BasePage::is_writable_shared(p as *const BasePage)
        {
            Sweeper_RawSweep_Lambda::call_LiveObjectRange_0(
                &raw const sweep_live_objects,
                LiveObjectRange::<0>::new(p),
            );
        } else {
            Sweeper_RawSweep_Lambda::call_LiveObjectRange_1(
                &raw const sweep_live_objects,
                LiveObjectRange::<1>::new(p),
            );
        }
        // If there is free memory after the last live object also free that.
        let free_end = BasePage::area_end(p as *const BasePage);
        if free_end != free_start {
            Self::FreeAndProcessFreedMemory(
                this,
                free_start,
                free_end,
                p,
                space,
                free_space_treatment_mode,
                should_reduce_memory,
            );
            Self::CleanupRememberedSetEntriesForFreedMemory(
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
        MutablePage::ReleaseSlotSet(p as *mut MutablePage, SURVIVOR_TO_EXTERNAL_POINTER);
        Self::CleanupTypedSlotsInFreeMemory(this, p, free_ranges_map, sweeping_mode);
        Self::ClearMarkBitsAndHandleLivenessStatistics(this, p, live_bytes);
        if active_system_pages_after_sweeping.__Cr_to_bool_const_b2e93() {
            // Decrement accounted memory for discarded memory.
            let paged_space = MutablePage::owner(p as *const MutablePage) as *mut PagedSpaceBase;
            PagedSpaceBase::ReduceActiveSystemPages(
                paged_space,
                p,
                *__Cr_optional_15d95::<ActiveSystemPages>::__Cr_op_deref_67575(
                    &raw mut active_system_pages_after_sweeping,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_RawSweep_Lambda {
    pub is_main_thread: *mut bool,
    pub free_start: *mut usize,
    pub this_: *mut Sweeper,
    pub p: *mut *mut NormalPage,
    pub space: *mut *mut Space,
    pub free_space_treatment_mode: *mut FreeSpaceTreatmentMode,
    pub should_reduce_memory: *mut bool,
    pub record_free_ranges: *mut bool,
    pub free_ranges_map: *mut map_u32_u32,
    pub sweeping_mode: *mut Sweeper_SweepingMode,
    pub live_bytes: *mut usize,
    pub active_system_pages_after_sweeping: *mut __Cr_optional_15d95<ActiveSystemPages>,
}

impl Sweeper_RawSweep_Lambda {
    #[inline]
    pub unsafe fn call_LiveObjectRange_1(this: *const Self, mut live_objects: LiveObjectRange<1>) {
        let mut begin_1 = LiveObjectRange::<1>::internal_begin_9a9d4(&raw mut live_objects);
        let end_1 = LiveObjectRange::<1>::end(&raw mut live_objects);
        while LiveObjectRange_iterator::<1>::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_iterator::<1>::op_deref(&raw mut begin_1);
            let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                if *(*this).is_main_thread {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SweeperPerItemMainThread".as_ptr(),
                        __size_: 24,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SweeperPerItemBgThread".as_ptr(),
                        __size_: 22,
                        _of: std::marker::PhantomData,
                    }
                },
            );
            let free_end = (*object).address();
            if free_end != *(*this).free_start {
                Sweeper::FreeAndProcessFreedMemory(
                    (*this).this_,
                    *(*this).free_start,
                    free_end,
                    *(*this).p,
                    *(*this).space,
                    *(*this).free_space_treatment_mode,
                    *(*this).should_reduce_memory,
                );
                Sweeper::CleanupRememberedSetEntriesForFreedMemory(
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
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
            *(*this).free_start =
                free_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
            if (*(*this).active_system_pages_after_sweeping).__Cr_to_bool_const_b2e93() {
                let chunk = BasePage::Chunk(*(*this).p as *mut BasePage);
                ActiveSystemPages::Add(
                    __Cr_optional_15d95::<ActiveSystemPages>::__Cr_op_arrow_020a9(
                        (*this).active_system_pages_after_sweeping,
                    ),
                    MemoryChunk::Offset(chunk, free_end),
                    MemoryChunk::Offset(chunk, *(*this).free_start),
                    MemoryAllocator::GetCommitPageSizeBits() as usize,
                );
            }
            LiveObjectRange_iterator::<1>::internal_op_inc_ea138(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn call_LiveObjectRange_0(this: *const Self, mut live_objects: LiveObjectRange<0>) {
        let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut live_objects);
        let end_1 = LiveObjectRange::<0>::end(&raw mut live_objects);
        while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
            let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                if *(*this).is_main_thread {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SweeperPerItemMainThread".as_ptr(),
                        __size_: 24,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SweeperPerItemBgThread".as_ptr(),
                        __size_: 22,
                        _of: std::marker::PhantomData,
                    }
                },
            );
            let free_end = (*object).address();
            if free_end != *(*this).free_start {
                Sweeper::FreeAndProcessFreedMemory(
                    (*this).this_,
                    *(*this).free_start,
                    free_end,
                    *(*this).p,
                    *(*this).space,
                    *(*this).free_space_treatment_mode,
                    *(*this).should_reduce_memory,
                );
                Sweeper::CleanupRememberedSetEntriesForFreedMemory(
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
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
            *(*this).free_start =
                free_end.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(size) as usize);
            if (*(*this).active_system_pages_after_sweeping).__Cr_to_bool_const_b2e93() {
                let chunk = BasePage::Chunk(*(*this).p as *mut BasePage);
                ActiveSystemPages::Add(
                    __Cr_optional_15d95::<ActiveSystemPages>::__Cr_op_arrow_020a9(
                        (*this).active_system_pages_after_sweeping,
                    ),
                    MemoryChunk::Offset(chunk, free_end),
                    MemoryChunk::Offset(chunk, *(*this).free_start),
                    MemoryAllocator::GetCommitPageSizeBits() as usize,
                );
            }
            LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
        }
    }
}

impl Sweeper {
    pub unsafe fn IsIteratingPromotedPages(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).promoted_page_iteration_in_progress_.base,
            memory_order_acquire,
        )
    }

    pub unsafe fn ContributeAndWaitForPromotedPagesIteration(this: *mut Self) {
        Sweeper_LocalSweeper::ContributeAndWaitForPromotedPagesIteration(&raw mut (*this).main_thread_local_sweeper_);
    }

    pub unsafe fn NotifyPromotedPageIterationFinished(this: *mut Self, chunk: *mut MutablePage) {
        if __Cr___atomic_base_b8bb1::<usize>::__Cr_op_inc_284ff(&raw mut (*this).iterated_promoted_pages_count_.base)
            == (*this).promoted_pages_for_iteration_count_
        {
            Self::NotifyPromotedPagesIterationFinished(this);
        }
        MutablePage::set_concurrent_sweeping_state(chunk, mutable_page_concurrent_sweeping_state::kDone);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        ConditionVariable::NotifyAll(&raw mut (*this).cv_page_swept_);
    }

    pub unsafe fn NotifyPromotedPagesIterationFinished(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).promoted_pages_iteration_notification_mutex_));
        __atomic_base_bool_0::store(
            &raw mut (*this).promoted_page_iteration_in_progress_.base,
            false,
            memory_order_release,
        );
        ConditionVariable::NotifyAll(&raw mut (*this).promoted_pages_iteration_notification_variable_);
    }

    pub unsafe fn ConcurrentMinorSweepingPageCount(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_MutablePage_ptr::size(&raw const (*this).sweeping_list_for_promoted_page_iteration_).wrapping_add(
            __Cr_vector_NormalPage_ptr_f8e8a::size(
                (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                    .offset(Self::GetSweepSpaceIndex(NEW_SPACE) as isize),
            ),
        )
    }

    pub unsafe fn ConcurrentMajorSweepingPageCount(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut count: usize = 0;
        for i in 0..Self::kNumberOfSweepingSpaces {
            if i == Self::GetSweepSpaceIndex(NEW_SPACE) {
                continue;
            }
            count = count.wrapping_add(__Cr_vector_NormalPage_ptr_f8e8a::size(
                (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a).offset(i as isize),
            ));
        }
        count
    }

    /// Returns true if any swept pages can be allocated on.
    pub unsafe fn ParallelSweepSpace(
        this: *mut Self,
        identity: AllocationSpace,
        sweeping_mode: Sweeper_SweepingMode,
        is_main_thread: bool,
        max_pages: u32,
    ) -> bool {
        Sweeper_LocalSweeper::ParallelSweepSpace(
            &raw mut (*this).main_thread_local_sweeper_,
            identity,
            sweeping_mode,
            is_main_thread,
            max_pages,
        )
    }

    pub unsafe fn EnsurePageIsSwept(this: *mut Self, page: *mut NormalPage) {
        let concurrent_sweeping_state = MutablePage::concurrent_sweeping_state(page as *mut MutablePage);
        if concurrent_sweeping_state == mutable_page_concurrent_sweeping_state::kDone {
            return;
        }
        let space = BasePage::owner_identity(page as *const BasePage);
        let scope_id = Self::GetTracingScope(this, space, true);
        let _gc_tracer_scope7 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), scope_id, thread_kind::kMain));
        if concurrent_sweeping_state == mutable_page_concurrent_sweeping_state::kPendingSweeping
            && Self::TryRemoveSweepingPageSafe(this, space, page)
        {
            // Page was successfully removed and can now be swept.
            Sweeper_LocalSweeper::ParallelSweepPage(
                &raw mut (*this).main_thread_local_sweeper_,
                page,
                space,
                sweeper_sweeping_mode::kLazyOrConcurrent,
                /* is_main_thread= */ true,
            );
        } else if concurrent_sweeping_state == mutable_page_concurrent_sweeping_state::kPendingIteration
            && Self::TryRemovePromotedPageSafe(this, page as *mut MutablePage)
        {
            // Page was successfully removed and can now be iterated.
            Sweeper_LocalSweeper::ParallelIteratePromotedPage(
                &raw mut (*this).main_thread_local_sweeper_,
                page as *mut MutablePage,
            );
        } else {
            // Some sweeper task already took ownership of that page, wait until
            // sweeping is finished.
            Self::WaitForPageToBeSwept(this, page);
        }
        rt::check!(MutablePage::SweepingDone(page as *const MutablePage), V8_Fatal, c"page->SweepingDone()");
    }

    pub unsafe fn WaitForPageToBeSwept(this: *mut Self, page: *mut NormalPage) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        while !MutablePage::SweepingDone(page as *const MutablePage) {
            ConditionVariable::Wait(&raw mut (*this).cv_page_swept_, &raw mut (*this).mutex_);
        }
    }

    pub unsafe fn TryRemoveSweepingPageSafe(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let space_index = Self::GetSweepSpaceIndex(space);
        let sweeping_list =
            (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a).offset(space_index as isize);
        let position = __Cr_find_T_T_T_232_a6d55::<NormalPage>(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(sweeping_list),
            __Cr_vector_NormalPage_ptr_f8e8a::end(sweeping_list),
            &raw const page,
        );
        if __Cr_op_eq_T_T_bc68b::<*mut NormalPage>(position, __Cr_vector_NormalPage_ptr_f8e8a::end(sweeping_list)) {
            return false;
        }
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_erase_T_95407(
            sweeping_list,
            __wrap_iter::<*const *mut NormalPage>::new_T_56(position),
        );
        if __Cr_vector_NormalPage_ptr_f8e8a::empty(sweeping_list) {
            __atomic_base_bool_0::store(
                (&raw mut (*this).has_sweeping_work_ as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                    .offset(Self::GetSweepSpaceIndex(space) as isize) as *mut __atomic_base_bool_0,
                false,
                memory_order_release,
            );
        }
        true
    }

    pub unsafe fn TryRemovePromotedPageSafe(this: *mut Self, chunk: *mut MutablePage) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let position = __Cr_find_T_T_T_232_a6d55::<MutablePage>(
            vector_MutablePage_ptr::begin(&raw mut (*this).sweeping_list_for_promoted_page_iteration_),
            vector_MutablePage_ptr::end(&raw mut (*this).sweeping_list_for_promoted_page_iteration_),
            &raw const chunk,
        );
        if __Cr_op_eq_T_T_bc68b::<*mut MutablePage>(
            position,
            vector_MutablePage_ptr::end(&raw mut (*this).sweeping_list_for_promoted_page_iteration_),
        ) {
            return false;
        }
        vector_MutablePage_ptr::__Cr_erase_T_95407(
            &raw mut (*this).sweeping_list_for_promoted_page_iteration_,
            __wrap_iter::<*const *mut MutablePage>::new_T_56(position),
        );
        true
    }

    pub unsafe fn AddPage(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        Self::AddPageImpl(this, space, page);
    }

    pub unsafe fn AddNewSpacePage(this: *mut Self, page: *mut NormalPage) {
        let live_bytes = MutablePage::live_bytes(page as *const MutablePage);
        Heap::IncrementNewSpaceSurvivingObjectSize((*this).heap_, live_bytes);
        Heap::IncrementYoungSurvivorsCounter((*this).heap_, live_bytes);
        Self::AddPageImpl(this, NEW_SPACE, page);
        MutablePage::IncrementAgeInNewSpace(page as *mut MutablePage);
    }

    pub unsafe fn AddPageImpl(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        Self::PrepareToBeSweptPage(this, space, page);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_7444b(
            (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                .offset(Self::GetSweepSpaceIndex(space) as isize),
            page,
        );
        __atomic_base_bool_0::store(
            (&raw mut (*this).has_sweeping_work_ as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                .offset(Self::GetSweepSpaceIndex(space) as isize) as *mut __atomic_base_bool_0,
            true,
            memory_order_release,
        );
    }

    pub unsafe fn AddPromotedPage(this: *mut Self, chunk: *mut MutablePage) {
        let live_bytes = MutablePage::live_bytes(chunk);
        Heap::IncrementPromotedObjectsSize((*this).heap_, live_bytes);
        Heap::IncrementYoungSurvivorsCounter((*this).heap_, live_bytes);
        if !BasePage::is_large(chunk as *const BasePage) {
            Self::PrepareToBeIteratedPromotedPage(this, chunk as *mut NormalPage);
        } else {
            MutablePage::set_concurrent_sweeping_state(
                chunk,
                mutable_page_concurrent_sweeping_state::kPendingIteration,
            );
        }
        // This method is called only from the main thread while sweeping tasks have
        // not yet started, thus a mutex is not needed.
        vector_MutablePage_ptr::__Cr_push_back_T_7444b(
            &raw mut (*this).sweeping_list_for_promoted_page_iteration_,
            chunk,
        );
        (*this).promoted_pages_for_iteration_count_ = (*this).promoted_pages_for_iteration_count_.wrapping_add(1);
    }

    pub unsafe fn PrepareToBeSweptPage(this: *mut Self, space: AllocationSpace, page: *mut NormalPage) {
        MutablePage::set_concurrent_sweeping_state(
            page as *mut MutablePage,
            mutable_page_concurrent_sweeping_state::kPendingSweeping,
        );
        let paged_space: *mut PagedSpaceBase = if space == NEW_SPACE {
            PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap_)) as *mut PagedSpaceBase
        } else {
            Heap::paged_space((*this).heap_, space as i32) as *mut PagedSpaceBase
        };
        PagedSpaceBase::IncreaseAllocatedBytes(paged_space, MutablePage::live_bytes(page as *const MutablePage), page);
        // Set the allocated_bytes_ counter to area_size and clear the wasted_memory_
        // counter. The free operations during sweeping will decrease allocated_bytes_
        // to actual live bytes and keep track of wasted_memory_.
        MutablePage::ResetAllocationStatistics(page as *mut MutablePage);
    }

    pub unsafe fn PrepareToBeIteratedPromotedPage(this: *mut Self, page: *mut NormalPage) {
        MutablePage::set_concurrent_sweeping_state(
            page as *mut MutablePage,
            mutable_page_concurrent_sweeping_state::kPendingIteration,
        );
        // Account the whole page as allocated since it won't be in the free list.
        // TODO(v8:12612): Consider accounting for wasted bytes when checking old gen
        // size against old gen allocation limit, and treat previously unallocated
        // memory as wasted rather than allocated.
        MutablePage::ResetAllocationStatisticsForPromotedPage(page as *mut MutablePage);
        let space = MutablePage::owner(page as *const MutablePage) as *mut PagedSpace;
        PagedSpaceBase::IncreaseAllocatedBytes(
            space as *mut PagedSpaceBase,
            BasePage::allocated_bytes(page as *const BasePage),
            page,
        );
        FreeList::increase_wasted_bytes(
            Space::free_list(space as *mut Space),
            BasePage::wasted_memory(page as *const BasePage),
        );
    }

    pub unsafe fn GetSweepingPageSafe(this: *mut Self, space: AllocationSpace) -> *mut NormalPage {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let space_index = Self::GetSweepSpaceIndex(space);
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        let sweeping_list =
            (&raw mut (*this).sweeping_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a).offset(space_index as isize);
        if !__Cr_vector_NormalPage_ptr_f8e8a::empty(sweeping_list) {
            page = *__Cr_vector_NormalPage_ptr_f8e8a::back(sweeping_list);
            __Cr_vector_NormalPage_ptr_f8e8a::__Cr_pop_back_a6347(sweeping_list);
        }
        if __Cr_vector_NormalPage_ptr_f8e8a::empty(sweeping_list) {
            __atomic_base_bool_0::store(
                (&raw mut (*this).has_sweeping_work_ as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                    .offset(Self::GetSweepSpaceIndex(space) as isize) as *mut __atomic_base_bool_0,
                false,
                memory_order_release,
            );
        }
        page
    }

    pub unsafe fn GetPromotedPageSafe(this: *mut Self) -> *mut MutablePage {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut chunk: *mut MutablePage = std::ptr::null_mut::<MutablePage>();
        if !vector_MutablePage_ptr::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration_) {
            chunk = *vector_MutablePage_ptr::back(&raw mut (*this).sweeping_list_for_promoted_page_iteration_);
            vector_MutablePage_ptr::__Cr_pop_back_a6347(&raw mut (*this).sweeping_list_for_promoted_page_iteration_);
        }
        chunk
    }

    pub unsafe fn GetTracingScope(
        this: *mut Self,
        space: AllocationSpace,
        is_joining_thread: bool,
    ) -> GCTracer_Scope_ScopeId {
        if space == NEW_SPACE {
            return if is_joining_thread {
                GCTracer_Scope::MINOR_MS_SWEEP
            } else {
                GCTracer_Scope::MINOR_MS_BACKGROUND_SWEEPING
            };
        }
        if is_joining_thread { GCTracer_Scope::MC_SWEEP } else { GCTracer_Scope::MC_BACKGROUND_SWEEPING }
    }

    pub unsafe fn IsSweepingDoneForSpace(this: *const Self, space: AllocationSpace) -> bool {
        !__atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            (&raw const (*this).has_sweeping_work_ as *const __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                .offset(Self::GetSweepSpaceIndex(space) as isize) as *const __atomic_base_bool_0,
            memory_order_acquire,
        )
    }

    pub unsafe fn AddSweptPage(this: *mut Self, page: *mut NormalPage, identity: AllocationSpace) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        MutablePage::set_concurrent_sweeping_state(
            page as *mut MutablePage,
            mutable_page_concurrent_sweeping_state::kDone,
        );
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_7444b(
            (&raw mut (*this).swept_list_ as *mut __Cr_vector_NormalPage_ptr_f8e8a)
                .offset(Self::GetSweepSpaceIndex(identity) as isize),
            page,
        );
        __atomic_base_bool_0::store(
            (&raw mut (*this).has_swept_pages_ as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                .offset(Self::GetSweepSpaceIndex(identity) as isize) as *mut __atomic_base_bool_0,
            true,
            memory_order_release,
        );
        ConditionVariable::NotifyAll(&raw mut (*this).cv_page_swept_);
    }

    pub unsafe fn ShouldRefillFreelistForSpace(this: *const Self, space: AllocationSpace) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            (&raw const (*this).has_swept_pages_ as *const __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                .offset(Self::GetSweepSpaceIndex(space) as isize) as *const __atomic_base_bool_0,
            memory_order_acquire,
        )
    }

    pub unsafe fn SweepEmptyNewSpacePage(this: *mut Self, page: *mut NormalPage) {
        let paged_space: *mut PagedSpaceBase = if FlagValues::sticky_mark_bits.to_bool() {
            Heap::sticky_space((*this).heap_) as *mut PagedSpaceBase
        } else {
            PagedNewSpace::paged_space(PagedNewSpace::From(Heap::new_space((*this).heap_))) as *mut PagedSpaceBase
        };
        let start = BasePage::area_start(page as *const BasePage);
        let size = BasePage::area_size(page as *const BasePage);
        if ShouldZapGarbage() {
            AtomicZapBlock(start, size);
        }
        MutablePage::ResetAllocationStatistics(page as *mut MutablePage);
        MutablePage::ResetAgeInNewSpace(page as *mut MutablePage);
        MutablePage::ReleaseSlotSet(page as *mut MutablePage, SURVIVOR_TO_EXTERNAL_POINTER);
        BasePage::set_never_allocate_on_chunk(page as *mut BasePage, false);
        PagedSpaceBase::FreeDuringSweep(paged_space, start, size);
        PagedSpaceBase::IncreaseAllocatedBytes(paged_space, 0, page);
        PagedSpaceBase::RelinkFreeListCategories(paged_space, page);
        if Heap::ShouldReduceMemory((*this).heap_) {
            Self::ZeroOrDiscardUnusedMemory(this, page, start, size);
            // Only decrement counter when we discard unused system pages.
            let mut active_system_pages_after_sweeping = ActiveSystemPages::new();
            ActiveSystemPages::Init(
                &raw mut active_system_pages_after_sweeping,
                size_of::<MemoryChunk>(),
                MemoryAllocator::GetCommitPageSizeBits() as usize,
                NormalPage::kPageSize as usize,
            );
            // Decrement accounted memory for discarded memory.
            PagedSpaceBase::ReduceActiveSystemPages(paged_space, page, active_system_pages_after_sweeping);
        }
    }
}

impl Sweeper_PauseMajorSweepingScope {
    pub unsafe fn ctor(this: *mut Self, sweeper: *mut Sweeper) {
        (*this).sweeper_ = sweeper;
        (*this).resume_on_exit_ = Sweeper::AreMajorSweeperTasksRunning(sweeper);
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::Pause(
            &raw mut (*(*this).sweeper_).major_sweeping_state_,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).resume_on_exit_ {
            Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::Resume(
                &raw mut (*(*this).sweeper_).major_sweeping_state_,
            );
        }
    }
}

impl Sweeper {
    pub unsafe fn GetTraceIdForFlowEvent(this: *const Self, scope_id: GCTracer_Scope_ScopeId) -> usize {
        if GCTracer_Scope::NeedsYoungEpoch(scope_id) {
            Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::trace_id(
                &raw const (*this).minor_sweeping_state_,
            )
        } else {
            Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::trace_id(
                &raw const (*this).major_sweeping_state_,
            )
        }
    }
}

pub type FreeSpaceTreatmentMode = i32;
pub mod free_space_treatment_mode {
    pub const kIgnoreFreeSpace: i32 = 0;
    pub const kZapFreeSpace: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper {
    pub heap_: *mut Heap,
    pub marking_state_: *mut NonAtomicMarkingState,
    pub mutex_: Mutex,
    pub cv_page_swept_: ConditionVariable,
    pub swept_list_: [__Cr_vector_NormalPage_ptr_f8e8a; Sweeper::kNumberOfSweepingSpaces as usize],
    pub sweeping_list_: [__Cr_vector_NormalPage_ptr_f8e8a; Sweeper::kNumberOfSweepingSpaces as usize],
    pub has_sweeping_work_: [__Cr_atomic_d82f7<bool, __atomic_base_bool_0>; Sweeper::kNumberOfSweepingSpaces as usize],
    pub has_swept_pages_: [__Cr_atomic_d82f7<bool, __atomic_base_bool_0>; Sweeper::kNumberOfSweepingSpaces as usize],
    pub sweeping_list_for_promoted_page_iteration_: vector_MutablePage_ptr,
    pub main_thread_local_sweeper_: Sweeper_LocalSweeper,
    pub major_sweeping_state_: Sweeper_SweepingState<1, Sweeper_ConcurrentMajorSweeper>,
    pub minor_sweeping_state_: Sweeper_SweepingState<0, Sweeper_ConcurrentMinorSweeper>,
    /// The following fields are used for maintaining an order between iterating
    /// promoted pages and sweeping array buffer extensions.
    pub promoted_pages_for_iteration_count_: usize,
    pub iterated_promoted_pages_count_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub promoted_pages_iteration_notification_mutex_: Mutex,
    pub promoted_pages_iteration_notification_variable_: ConditionVariable,
    pub promoted_page_iteration_in_progress_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

/// When the scope is entered, the concurrent sweeping tasks
/// are preempted and are not looking at the heap objects, concurrent sweeping
/// is resumed when the scope is exited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_PauseMajorSweepingScope {
    pub sweeper_: *mut Sweeper,
    pub resume_on_exit_: bool,
}

impl rt::Destroy for Sweeper_PauseMajorSweepingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sweeper_PauseMajorSweepingScope) { Sweeper_PauseMajorSweepingScope::dtor(this) }
}

pub type Sweeper_SweepingMode = i32;
pub mod sweeper_sweeping_mode {
    pub const kEagerDuringGC: i32 = 0;
    pub const kLazyOrConcurrent: i32 = 1;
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
pub struct Sweeper_LocalSweeper {
    pub sweeper_: *mut Sweeper,
}

impl Sweeper_LocalSweeper {
    #[inline]
    pub unsafe fn new(sweeper: *mut Sweeper) -> Self { Self { sweeper_: sweeper } }
}

impl Sweeper {
    #[inline]
    pub unsafe fn major_sweeping_in_progress(this: *const Self) -> bool {
        Sweeper_SweepingState::<1, Sweeper_ConcurrentMajorSweeper>::in_progress(
            &raw const (*this).major_sweeping_state_,
        )
    }

    #[inline]
    pub unsafe fn minor_sweeping_in_progress(this: *const Self) -> bool {
        Sweeper_SweepingState::<0, Sweeper_ConcurrentMinorSweeper>::in_progress(
            &raw const (*this).minor_sweeping_state_,
        )
    }

    #[inline]
    pub unsafe fn sweeping_in_progress(this: *const Self) -> bool {
        Self::minor_sweeping_in_progress(this) || Self::major_sweeping_in_progress(this)
    }

    #[inline]
    pub unsafe fn sweeping_in_progress_for_space(this: *const Self, space: AllocationSpace) -> bool {
        if space == NEW_SPACE {
            return Self::minor_sweeping_in_progress(this);
        }
        Self::major_sweeping_in_progress(this)
    }

    pub const kNumberOfSweepingSpaces: i32 = LAST_SWEEPABLE_SPACE as i32 - FIRST_SWEEPABLE_SPACE as i32 + 1;

    #[inline]
    pub unsafe fn internal_ForAllSweepingSpaces_Lambda_Lambda_const_210_19752(
        this: *const Self,
        callback: Sweeper_StartMajorSweeping_Lambda,
    ) {
        if (*v8_flags.p()).minor_ms.to_bool() {
            Sweeper_StartMajorSweeping_Lambda::call(&raw const callback, NEW_SPACE);
        }
        Sweeper_StartMajorSweeping_Lambda::call(&raw const callback, OLD_SPACE);
        Sweeper_StartMajorSweeping_Lambda::call(&raw const callback, CODE_SPACE);
        Sweeper_StartMajorSweeping_Lambda::call(&raw const callback, SHARED_SPACE);
        Sweeper_StartMajorSweeping_Lambda::call(&raw const callback, TRUSTED_SPACE);
        Sweeper_StartMajorSweeping_Lambda::call(&raw const callback, SHARED_TRUSTED_SPACE);
    }

    #[inline]
    pub unsafe fn internal_ForAllSweepingSpaces_Lambda_Lambda_const_210_b6670(
        this: *const Self,
        callback: Sweeper_FinishMajorJobs_Lambda_928,
    ) {
        if (*v8_flags.p()).minor_ms.to_bool() {
            Sweeper_FinishMajorJobs_Lambda_928::call(&raw const callback, NEW_SPACE);
        }
        Sweeper_FinishMajorJobs_Lambda_928::call(&raw const callback, OLD_SPACE);
        Sweeper_FinishMajorJobs_Lambda_928::call(&raw const callback, CODE_SPACE);
        Sweeper_FinishMajorJobs_Lambda_928::call(&raw const callback, SHARED_SPACE);
        Sweeper_FinishMajorJobs_Lambda_928::call(&raw const callback, TRUSTED_SPACE);
        Sweeper_FinishMajorJobs_Lambda_928::call(&raw const callback, SHARED_TRUSTED_SPACE);
    }

    #[inline]
    pub unsafe fn internal_ForAllSweepingSpaces_Lambda_Lambda_const_210_230c9(
        this: *const Self,
        callback: Sweeper_FinishMajorJobs_Lambda_940,
    ) {
        if (*v8_flags.p()).minor_ms.to_bool() {
            Sweeper_FinishMajorJobs_Lambda_940::call(&raw const callback, NEW_SPACE);
        }
        Sweeper_FinishMajorJobs_Lambda_940::call(&raw const callback, OLD_SPACE);
        Sweeper_FinishMajorJobs_Lambda_940::call(&raw const callback, CODE_SPACE);
        Sweeper_FinishMajorJobs_Lambda_940::call(&raw const callback, SHARED_SPACE);
        Sweeper_FinishMajorJobs_Lambda_940::call(&raw const callback, TRUSTED_SPACE);
        Sweeper_FinishMajorJobs_Lambda_940::call(&raw const callback, SHARED_TRUSTED_SPACE);
    }

    #[inline]
    pub unsafe fn GetSweepSpaceIndex(space: AllocationSpace) -> i32 {
        (space as i32).wrapping_sub(FIRST_SWEEPABLE_SPACE as i32)
    }
}

pub type Sweeper_SweepingScope = i32;
pub mod sweeper_sweeping_scope {
    pub const kMinor: i32 = 0;
    pub const kMajor: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweepingState<const SCOPE: i32, T> {
    pub sweeper_: *mut Sweeper,
    /// Main thread can finalize sweeping, while background threads allocation
    /// slow path checks this flag to see whether it could support concurrent
    /// sweeping.
    pub in_progress_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub job_handle_: unique_ptr_JobHandle,
    pub concurrent_sweepers_: __Cr_vector_a38e9<T, allocator<T>>,
    pub trace_id_: usize,
    pub background_trace_id_: usize,
    pub should_reduce_memory_: bool,
}
