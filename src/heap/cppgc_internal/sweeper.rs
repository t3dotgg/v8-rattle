// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/sweeper.cc, src/heap/cppgc-internal/sweeper.h

use crate::include::cppgc::heap::heap_sweeping_type;
use crate::include::cppgc::internal::member_storage::CageBaseGlobal;
use crate::include::cppgc::platform::{Platform, Platform_vtable};
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, PageAllocator, PageAllocator_vtable, Task,
    TaskPriority, TaskRunner, TaskRunner_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::any_of::any_of_a666;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__algorithm::find_if::find_if_17ef;
use crate::lib::__algorithm::sort::sort_b0e4;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_FreeHandlerBase,
    unique_ptr_JobHandle, unique_ptr_SweeperImpl,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_SweptPageState_0, optional_InternalScope_0_0,
};
use crate::lib::__vector::vector::{
    SpaceStates, __Cr_vector_Block_6f0df, __Cr_vector_a38e9, vector_064c, vector_BasePage_ptr, vector_SweptPageState,
};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_bbc3b, __Cr_source_location___impl_value_dfca3, source_location,
};
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_SweeperImpl_0;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::globals::kFreeListEntrySize;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, StickyBits, sticky_bits};
use crate::src::heap::cppgc_internal::heap_config::{
    FreeMemoryHandling, SweepingConfig, SweepingConfig_CompactableSpaceHandling, free_memory_handling,
    sweeping_config_compactable_space_handling,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::memory::{CheckMemoryIsInaccessibleIsNoop, SetMemoryInaccessible};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::{NormalPageMemoryPool, PageBackend};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_InternalScope, StatsCollector_ScopeId,
};
use crate::src::heap::cppgc_internal::task_handle::{SingleThreadedHandle, SingleThreadedHandle_NonEmptyTag};
use crate::src::heap::cppgc_js::cpp_heap::SweepingOnMutatorThreadForGlobalHandlesObserver;

pub const kBackgroundBoostedPriority: TaskPriority = task_priority::kUserBlocking;

pub const kBackgroundRegularPriority: TaskPriority = task_priority::kUserVisible;

pub const kForegroundRegularPriority: TaskPriority = task_priority::kUserBlocking;

pub const kForegroundLowPriority: TaskPriority = task_priority::kUserVisible;

/// Returns true if memory discarding is requested and build config allows it.
#[inline]
pub unsafe fn ShouldDiscardMemory(free_memory_handling: FreeMemoryHandling) -> bool {
    Sweeper::CanDiscardMemory() && free_memory_handling == free_memory_handling::kReleaseMemory
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlineChecker {
    pub end_: TimeTicks,
    pub count_: usize,
}

impl DeadlineChecker {
    #[inline]
    pub unsafe fn new(end: TimeTicks) -> Self { Self { end_: end, count_: 0 } }

    #[inline]
    pub unsafe fn Check(this: *mut Self) -> bool {
        (*this).count_ = (*this).count_.wrapping_add(1);
        (*this).count_ % Self::kInterval == 0
            && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                (*this).end_.base.op_cmp(TimeTicks::Now().base),
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }

    pub const kInterval: usize = 4;
}

pub type MutatorThreadSweepingMode = i32;
pub mod mutator_thread_sweeping_mode {
    pub const kOnlyFinalizers: i32 = 0;
    pub const kAll: i32 = 1;
}

#[inline]
pub unsafe fn ToString(sweeping_mode: MutatorThreadSweepingMode) -> *const i8 {
    match sweeping_mode {
        mutator_thread_sweeping_mode::kAll => return c"all".as_ptr(),
        mutator_thread_sweeping_mode::kOnlyFinalizers => return c"only-finalizers".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeHandlerBase_vtable {
    pub destroy: unsafe fn(*mut FreeHandlerBase),
    pub delete: unsafe fn(*mut FreeHandlerBase),
    pub FreeFreeList: unsafe fn(*mut FreeHandlerBase, *mut __Cr_vector_Block_6f0df),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeHandlerBase {
    pub vptr: *const rt::Table,
}

pub static FreeHandlerBase_VTABLE: rt::Const<(rt::VTable<FreeHandlerBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FreeHandlerBase_vtable {
        destroy: FreeHandlerBase::dtor,
        delete: |p0| unsafe {
            FreeHandlerBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        FreeFreeList: |p0, p1| rt::pure_virtual(),
    },
},));

impl FreeHandlerBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const FreeHandlerBase_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardingFreeHandler {
    pub base: FreeHandlerBase,
    pub page_allocator_: *mut PageAllocator,
    pub free_list_: *mut FreeList,
    pub page_: *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardingFreeHandler_vtable {
    pub destroy: unsafe fn(*mut DiscardingFreeHandler),
    pub delete: unsafe fn(*mut DiscardingFreeHandler),
    pub FreeFreeList: unsafe fn(*mut DiscardingFreeHandler, *mut __Cr_vector_Block_6f0df),
}

pub static DiscardingFreeHandler_VTABLE: rt::Const<(rt::VTable<DiscardingFreeHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardingFreeHandler_vtable {
            destroy: DiscardingFreeHandler::dtor,
            delete: |p0| unsafe {
                DiscardingFreeHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            FreeFreeList: DiscardingFreeHandler::FreeFreeList,
        },
    },));

impl DiscardingFreeHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FreeHandlerBase::dtor(this as *mut FreeHandlerBase); }

    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, free_list: *mut FreeList, page: *mut BasePage) -> Self {
        let mut this =
            Self { base: FreeHandlerBase::new(), page_allocator_: page_allocator, free_list_: free_list, page_: page };
        this.base.vptr = &raw const DiscardingFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, block: FreeList_Block) {
        let unused_range = FreeList::AddReturningUnusedBounds((*this).free_list_, block);
        let aligned_begin_unused = RoundUp_usize(
            unused_range.first as usize,
            ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).CommitPageSize)(
                (*this).page_allocator_,
            ) as isize,
        );
        let aligned_end_unused = RoundDown_usize(
            unused_range.second as usize,
            ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).CommitPageSize)(
                (*this).page_allocator_,
            ) as isize,
        );
        if aligned_begin_unused < aligned_end_unused {
            let discarded_size = aligned_end_unused.wrapping_sub(aligned_begin_unused);
            ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DiscardSystemPages)(
                (*this).page_allocator_,
                aligned_begin_unused as *mut rt::c_void,
                aligned_end_unused.wrapping_sub(aligned_begin_unused),
            );
            BasePage::IncrementDiscardedMemory((*this).page_, discarded_size);
            StatsCollector::IncrementDiscardedMemory(
                HeapBase::stats_collector(RawHeap::heap(BaseSpace::raw_heap(BasePage::space((*this).page_)))),
                discarded_size,
            );
        }
    }

    #[inline]
    pub unsafe fn FreeFreeList(this: *mut Self, unfinalized_free_list: *mut __Cr_vector_Block_6f0df) {
        for entry in rt::values(
            __Cr_vector_Block_6f0df::begin(unfinalized_free_list).__i_,
            __Cr_vector_Block_6f0df::end(unfinalized_free_list).__i_,
        ) {
            Self::Free(this, entry);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularFreeHandler {
    pub base: FreeHandlerBase,
    pub free_list_: *mut FreeList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularFreeHandler_vtable {
    pub destroy: unsafe fn(*mut RegularFreeHandler),
    pub delete: unsafe fn(*mut RegularFreeHandler),
    pub FreeFreeList: unsafe fn(*mut RegularFreeHandler, *mut __Cr_vector_Block_6f0df),
}

pub static RegularFreeHandler_VTABLE: rt::Const<(rt::VTable<RegularFreeHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegularFreeHandler_vtable {
            destroy: RegularFreeHandler::dtor,
            delete: |p0| unsafe {
                RegularFreeHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            FreeFreeList: RegularFreeHandler::FreeFreeList,
        },
    },));

impl RegularFreeHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FreeHandlerBase::dtor(this as *mut FreeHandlerBase); }

    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, free_list: *mut FreeList, page: *mut BasePage) -> Self {
        let mut this = Self { base: FreeHandlerBase::new(), free_list_: free_list };
        this.base.vptr = &raw const RegularFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, block: FreeList_Block) { FreeList::Add((*this).free_list_, block); }

    #[inline]
    pub unsafe fn FreeFreeList(this: *mut Self, unfinalized_free_list: *mut __Cr_vector_Block_6f0df) {
        for entry in rt::values(
            __Cr_vector_Block_6f0df::begin(unfinalized_free_list).__i_,
            __Cr_vector_Block_6f0df::end(unfinalized_free_list).__i_,
        ) {
            Self::Free(this, entry);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeStack<T> {
    pub mutex_: Mutex,
    pub vector_: __Cr_vector_a38e9<T, allocator<T>>,
    pub is_empty_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

impl ThreadSafeStack<SweepingState_SweptPageState> {
    #[inline]
    pub unsafe fn local_dtor_36b76(this: *mut Self) {
        vector_SweptPageState::__Cr_dtor_3cc6b(&raw mut (*this).vector_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Push_SweptPageState(this: *mut Self, t: *mut SweepingState_SweptPageState) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_SweptPageState::push_back_SweptPageState_ref(&raw mut (*this).vector_, t);
        __atomic_base_bool_0::store(&raw mut (*this).is_empty_.base, false, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn local_Pop_ed098(
        ret: *mut __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>,
        this: *mut Self,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if vector_SweptPageState::empty(&raw const (*this).vector_) {
            __atomic_base_bool_0::store(&raw mut (*this).is_empty_.base, true, memory_order_relaxed);
            __Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::ctor_nullopt_t(
                ret, nullopt,
            );
            return;
        }
        rt::local!(top, SweepingState_SweptPageState);
        SweepingState_SweptPageState::ctor_SweptPageState_ref(
            top,
            vector_SweptPageState::back(&raw mut (*this).vector_),
        );
        let _top = rt::guard(top);
        vector_SweptPageState::__Cr_pop_back_03c7a(&raw mut (*this).vector_);
        // std::move is redundant but is needed to avoid the bug in gcc-7.
        __Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::ctor_SweptPageState_0(ret, top);
    }
}

impl ThreadSafeStack<*mut BasePage> {
    #[inline]
    pub unsafe fn local_dtor_ebc62(this: *mut Self) {
        vector_BasePage_ptr::__Cr_dtor_6810b(&raw mut (*this).vector_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, t: *mut BasePage) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_BasePage_ptr::__Cr_push_back_T_780bf(&raw mut (*this).vector_, t);
        __atomic_base_bool_0::store(&raw mut (*this).is_empty_.base, false, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn local_Pop_9d6f2(this: *mut Self) -> __Cr_optional_15d95<*mut BasePage> {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if vector_BasePage_ptr::empty(&raw const (*this).vector_) {
            __atomic_base_bool_0::store(&raw mut (*this).is_empty_.base, true, memory_order_relaxed);
            return __Cr_optional_15d95::<*mut BasePage>::__Cr_new_nullopt_t_f4201(nullopt);
        }
        let top = *vector_BasePage_ptr::back(&raw mut (*this).vector_);
        vector_BasePage_ptr::__Cr_pop_back_a6347(&raw mut (*this).vector_);
        // std::move is redundant but is needed to avoid the bug in gcc-7.
        __Cr_optional_15d95::<*mut BasePage>::__Cr_new_T_389_124fd(top)
    }

    #[inline]
    pub unsafe fn Insert___wrap_iter_BasePage_ptr_ptr(
        this: *mut Self,
        begin: __wrap_iter<*mut *mut BasePage>,
        end: __wrap_iter<*mut *mut BasePage>,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_BasePage_ptr::__Cr_insert_T_T_T_542_c4e87(
            &raw mut (*this).vector_,
            __wrap_iter::<*const *mut BasePage>::new_T_56(vector_BasePage_ptr::end(&raw mut (*this).vector_)),
            begin,
            end,
        );
        __atomic_base_bool_0::store(&raw mut (*this).is_empty_.base, false, memory_order_relaxed);
    }
}

impl<T: Copy> ThreadSafeStack<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).vector_ = __Cr_vector_a38e9::<T, allocator<T>>::new();
        (*this).is_empty_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(true);
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_empty_.base,
            memory_order_relaxed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingState {
    pub unswept_pages: ThreadSafeStack<*mut BasePage>,
    pub swept_unfinalized_pages: ThreadSafeStack<SweepingState_SweptPageState>,
}

impl SweepingState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadSafeStack::<*mut BasePage>::ctor(&raw mut (*this).unswept_pages);
        ThreadSafeStack::<SweepingState_SweptPageState>::ctor(&raw mut (*this).swept_unfinalized_pages);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ThreadSafeStack::<SweepingState_SweptPageState>::local_dtor_36b76(&raw mut (*this).swept_unfinalized_pages);
        ThreadSafeStack::<*mut BasePage>::local_dtor_ebc62(&raw mut (*this).unswept_pages);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingState_SweptPageState {
    pub page: *mut BasePage,
    /// The list of unfinalized objects may be extremely big. To save on space,
    /// if cage is enabled, the list of unfinalized objects is stored inlined in
    /// HeapObjectHeader.
    pub unfinalized_objects_head: *mut HeapObjectHeader,
    pub cached_free_list: FreeList,
    pub unfinalized_free_list: __Cr_vector_Block_6f0df,
    pub is_empty: bool,
    pub largest_new_free_list_entry: usize,
}

impl rt::Destroy for SweepingState_SweptPageState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SweepingState_SweptPageState) { SweepingState_SweptPageState::dtor(this) }
}

impl SweepingState_SweptPageState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).page = std::ptr::null_mut::<BasePage>();
        (*this).unfinalized_objects_head = std::ptr::null_mut::<HeapObjectHeader>();
        FreeList::ctor(&raw mut (*this).cached_free_list);
        (*this).unfinalized_free_list = __Cr_vector_Block_6f0df::new();
        (*this).is_empty = false;
        (*this).largest_new_free_list_entry = 0;
    }

    #[inline]
    pub unsafe fn ctor_SweptPageState_ref(this: *mut Self, p1: *mut Self) {
        (*this).page = (*p1).page;
        (*this).unfinalized_objects_head = (*p1).unfinalized_objects_head;
        FreeList::ctor_FreeList_ref(&raw mut (*this).cached_free_list, &raw mut (*p1).cached_free_list);
        (*this).unfinalized_free_list = __Cr_vector_Block_6f0df::__Cr_new_T_8c437(&raw mut (*p1).unfinalized_free_list);
        (*this).is_empty = (*p1).is_empty;
        (*this).largest_new_free_list_entry = (*p1).largest_new_free_list_entry;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Block_6f0df::__Cr_dtor_6810b(&raw mut (*this).unfinalized_free_list);
    }
}

pub unsafe fn StickyUnmark(header: *mut HeapObjectHeader, sticky_bits: StickyBits) {
    // Young generation in Oilpan uses sticky mark bits.
    if sticky_bits == sticky_bits::kDisabled {
        HeapObjectHeader::Unmark_1(header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderBase {
    pub result_: InlinedFinalizationBuilderBase_ResultType,
}

impl InlinedFinalizationBuilderBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { InlinedFinalizationBuilderBase_ResultType::ctor(&raw mut (*this).result_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderBase_ResultType {
    pub is_empty: bool,
    pub largest_new_free_list_entry: usize,
    pub free_list: FreeList,
}

impl InlinedFinalizationBuilderBase_ResultType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).is_empty = false;
        (*this).largest_new_free_list_entry = 0;
        FreeList::ctor(&raw mut (*this).free_list);
    }

    #[inline]
    pub unsafe fn ctor_ResultType_ref(this: *mut Self, p1: *mut Self) {
        (*this).is_empty = (*p1).is_empty;
        (*this).largest_new_free_list_entry = (*p1).largest_new_free_list_entry;
        FreeList::ctor_FreeList_ref(&raw mut (*this).free_list, &raw mut (*p1).free_list);
    }
}

/// Builder that finalizes objects and defers freelist merging until sweeping is
/// done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilder_DiscardingFreeHandler {
    pub base_DiscardingFreeHandler: DiscardingFreeHandler,
    pub base_InlinedFinalizationBuilderBase: InlinedFinalizationBuilderBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilder_vtable<FreeHandler, T> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub FreeFreeList: unsafe fn(*mut T, *mut __Cr_vector_Block_6f0df),
    pub _of: std::marker::PhantomData<FreeHandler>,
}

pub static InlinedFinalizationBuilder_DiscardingFreeHandler_VTABLE: rt::Const<(
    rt::VTable<
        InlinedFinalizationBuilder_vtable<DiscardingFreeHandler, InlinedFinalizationBuilder_DiscardingFreeHandler>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InlinedFinalizationBuilder_vtable::<DiscardingFreeHandler, InlinedFinalizationBuilder_DiscardingFreeHandler> {
        destroy: InlinedFinalizationBuilder_DiscardingFreeHandler::dtor,
        delete: |p0| unsafe {
            InlinedFinalizationBuilder_DiscardingFreeHandler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        FreeFreeList: |p0, p1| unsafe { DiscardingFreeHandler::FreeFreeList(p0 as *mut DiscardingFreeHandler, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl InlinedFinalizationBuilder_DiscardingFreeHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiscardingFreeHandler::dtor(this as *mut DiscardingFreeHandler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        InlinedFinalizationBuilderBase::ctor(&raw mut (*this).base_InlinedFinalizationBuilderBase);
        (*this).base_DiscardingFreeHandler.base.vptr =
            &raw const InlinedFinalizationBuilder_DiscardingFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut DiscardingFreeHandler) = DiscardingFreeHandler::new(
            page_allocator,
            &raw mut (*this).base_InlinedFinalizationBuilderBase.result_.free_list,
            page,
        );
        (*this).base_DiscardingFreeHandler.base.vptr =
            &raw const InlinedFinalizationBuilder_DiscardingFreeHandler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn AddFinalizer(this: *mut Self, header: *mut HeapObjectHeader, size: usize) {
        HeapObjectHeader::Finalize(header);
        SetMemoryInaccessible(header as *mut rt::c_void, size);
    }

    #[inline]
    pub unsafe fn AddFreeListEntry(this: *mut Self, start: *mut u8, size: usize) {
        DiscardingFreeHandler::Free(
            this as *mut DiscardingFreeHandler,
            FreeList_Block { address: start as *mut rt::c_void, size },
        );
        (*this).base_InlinedFinalizationBuilderBase.result_.largest_new_free_list_entry =
            (*this).base_InlinedFinalizationBuilderBase.result_.largest_new_free_list_entry.max(size);
    }

    #[inline]
    pub unsafe fn GetResult(this: *mut Self, is_empty: bool) -> *mut InlinedFinalizationBuilderBase_ResultType {
        (*this).base_InlinedFinalizationBuilderBase.result_.is_empty = is_empty;
        &raw mut (*this).base_InlinedFinalizationBuilderBase.result_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilder_RegularFreeHandler {
    pub base_RegularFreeHandler: RegularFreeHandler,
    pub base_InlinedFinalizationBuilderBase: InlinedFinalizationBuilderBase,
}

pub static InlinedFinalizationBuilder_RegularFreeHandler_VTABLE: rt::Const<(
    rt::VTable<InlinedFinalizationBuilder_vtable<RegularFreeHandler, InlinedFinalizationBuilder_RegularFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InlinedFinalizationBuilder_vtable::<RegularFreeHandler, InlinedFinalizationBuilder_RegularFreeHandler> {
        destroy: InlinedFinalizationBuilder_RegularFreeHandler::dtor,
        delete: |p0| unsafe {
            InlinedFinalizationBuilder_RegularFreeHandler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        FreeFreeList: |p0, p1| unsafe { RegularFreeHandler::FreeFreeList(p0 as *mut RegularFreeHandler, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl InlinedFinalizationBuilder_RegularFreeHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegularFreeHandler::dtor(this as *mut RegularFreeHandler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        InlinedFinalizationBuilderBase::ctor(&raw mut (*this).base_InlinedFinalizationBuilderBase);
        (*this).base_RegularFreeHandler.base.vptr =
            &raw const InlinedFinalizationBuilder_RegularFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut RegularFreeHandler) = RegularFreeHandler::new(
            page_allocator,
            &raw mut (*this).base_InlinedFinalizationBuilderBase.result_.free_list,
            page,
        );
        (*this).base_RegularFreeHandler.base.vptr =
            &raw const InlinedFinalizationBuilder_RegularFreeHandler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn AddFinalizer(this: *mut Self, header: *mut HeapObjectHeader, size: usize) {
        HeapObjectHeader::Finalize(header);
        SetMemoryInaccessible(header as *mut rt::c_void, size);
    }

    #[inline]
    pub unsafe fn AddFreeListEntry(this: *mut Self, start: *mut u8, size: usize) {
        RegularFreeHandler::Free(
            this as *mut RegularFreeHandler,
            FreeList_Block { address: start as *mut rt::c_void, size },
        );
        (*this).base_InlinedFinalizationBuilderBase.result_.largest_new_free_list_entry =
            (*this).base_InlinedFinalizationBuilderBase.result_.largest_new_free_list_entry.max(size);
    }

    #[inline]
    pub unsafe fn GetResult(this: *mut Self, is_empty: bool) -> *mut InlinedFinalizationBuilderBase_ResultType {
        (*this).base_InlinedFinalizationBuilderBase.result_.is_empty = is_empty;
        &raw mut (*this).base_InlinedFinalizationBuilderBase.result_
    }
}

/// Builder that produces results for deferred processing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationBuilder<FreeHandler> {
    pub base: FreeHandler,
    pub result_: SweepingState_SweptPageState,
    pub current_unfinalized_: *mut HeapObjectHeader,
    pub found_finalizer_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationBuilder_vtable<FreeHandler> {
    pub destroy: unsafe fn(*mut DeferredFinalizationBuilder<FreeHandler>),
    pub delete: unsafe fn(*mut DeferredFinalizationBuilder<FreeHandler>),
    pub FreeFreeList: unsafe fn(*mut DeferredFinalizationBuilder<FreeHandler>, *mut __Cr_vector_Block_6f0df),
}

impl rt::Destroy for DeferredFinalizationBuilder<DiscardingFreeHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredFinalizationBuilder<DiscardingFreeHandler>) {
        DeferredFinalizationBuilder::<DiscardingFreeHandler>::local_dtor_3f380(this)
    }
}

pub static DeferredFinalizationBuilder_DiscardingFreeHandler_VTABLE: rt::Const<(
    rt::VTable<DeferredFinalizationBuilder_vtable<DiscardingFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredFinalizationBuilder_vtable::<DiscardingFreeHandler> {
        destroy: DeferredFinalizationBuilder::<DiscardingFreeHandler>::local_dtor_3f380,
        delete: |p0| unsafe {
            DeferredFinalizationBuilder::<DiscardingFreeHandler>::local_dtor_3f380(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        FreeFreeList: |p0, p1| unsafe { DiscardingFreeHandler::FreeFreeList(p0 as *mut DiscardingFreeHandler, p1) },
    },
},));

impl DeferredFinalizationBuilder<DiscardingFreeHandler> {
    #[inline]
    pub unsafe fn local_dtor_3f380(this: *mut Self) {
        SweepingState_SweptPageState::dtor(&raw mut (*this).result_);
        DiscardingFreeHandler::dtor(this as *mut DiscardingFreeHandler);
    }

    #[inline]
    pub unsafe fn local_ctor_BasePage_ref_PageAllocator_ref_829e7(
        this: *mut Self,
        page: *mut BasePage,
        page_allocator: *mut PageAllocator,
    ) {
        (*this).base.base.vptr =
            &raw const DeferredFinalizationBuilder_DiscardingFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut DiscardingFreeHandler) =
            DiscardingFreeHandler::new(page_allocator, &raw mut (*this).result_.cached_free_list, page);
        (*this).base.base.vptr =
            &raw const DeferredFinalizationBuilder_DiscardingFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        SweepingState_SweptPageState::ctor(&raw mut (*this).result_);
        (*this).current_unfinalized_ = std::ptr::null_mut::<HeapObjectHeader>();
        (*this).found_finalizer_ = false;
        (*this).result_.page = page;
    }

    #[inline]
    pub unsafe fn local_AddFreeListEntry_u8_ptr_usize_98844(this: *mut Self, start: *mut u8, size: usize) {
        if (*this).found_finalizer_ {
            __Cr_vector_Block_6f0df::__Cr_push_back_T_780bf(
                &raw mut (*this).result_.unfinalized_free_list,
                FreeList_Block { address: start as *mut rt::c_void, size },
            );
        } else {
            DiscardingFreeHandler::Free(
                this as *mut DiscardingFreeHandler,
                FreeList_Block { address: start as *mut rt::c_void, size },
            );
        }
        (*this).result_.largest_new_free_list_entry = (*this).result_.largest_new_free_list_entry.max(size);
        (*this).found_finalizer_ = false;
    }
}

impl rt::Destroy for DeferredFinalizationBuilder<RegularFreeHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredFinalizationBuilder<RegularFreeHandler>) {
        DeferredFinalizationBuilder::<RegularFreeHandler>::local_dtor_349d8(this)
    }
}

pub static DeferredFinalizationBuilder_RegularFreeHandler_VTABLE: rt::Const<(
    rt::VTable<DeferredFinalizationBuilder_vtable<RegularFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredFinalizationBuilder_vtable::<RegularFreeHandler> {
        destroy: DeferredFinalizationBuilder::<RegularFreeHandler>::local_dtor_349d8,
        delete: |p0| unsafe {
            DeferredFinalizationBuilder::<RegularFreeHandler>::local_dtor_349d8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        FreeFreeList: |p0, p1| unsafe { RegularFreeHandler::FreeFreeList(p0 as *mut RegularFreeHandler, p1) },
    },
},));

impl DeferredFinalizationBuilder<RegularFreeHandler> {
    #[inline]
    pub unsafe fn local_dtor_349d8(this: *mut Self) {
        SweepingState_SweptPageState::dtor(&raw mut (*this).result_);
        RegularFreeHandler::dtor(this as *mut RegularFreeHandler);
    }

    #[inline]
    pub unsafe fn local_ctor_BasePage_ref_PageAllocator_ref_bd995(
        this: *mut Self,
        page: *mut BasePage,
        page_allocator: *mut PageAllocator,
    ) {
        (*this).base.base.vptr =
            &raw const DeferredFinalizationBuilder_RegularFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut RegularFreeHandler) =
            RegularFreeHandler::new(page_allocator, &raw mut (*this).result_.cached_free_list, page);
        (*this).base.base.vptr =
            &raw const DeferredFinalizationBuilder_RegularFreeHandler_VTABLE.0.0.slots as *const rt::Table;
        SweepingState_SweptPageState::ctor(&raw mut (*this).result_);
        (*this).current_unfinalized_ = std::ptr::null_mut::<HeapObjectHeader>();
        (*this).found_finalizer_ = false;
        (*this).result_.page = page;
    }

    #[inline]
    pub unsafe fn local_AddFreeListEntry_u8_ptr_usize_e369f(this: *mut Self, start: *mut u8, size: usize) {
        if (*this).found_finalizer_ {
            __Cr_vector_Block_6f0df::__Cr_push_back_T_780bf(
                &raw mut (*this).result_.unfinalized_free_list,
                FreeList_Block { address: start as *mut rt::c_void, size },
            );
        } else {
            RegularFreeHandler::Free(
                this as *mut RegularFreeHandler,
                FreeList_Block { address: start as *mut rt::c_void, size },
            );
        }
        (*this).result_.largest_new_free_list_entry = (*this).result_.largest_new_free_list_entry.max(size);
        (*this).found_finalizer_ = false;
    }
}

impl<FreeHandler: Copy> DeferredFinalizationBuilder<FreeHandler> {
    #[inline]
    pub unsafe fn AddFinalizer(this: *mut Self, header: *mut HeapObjectHeader, size: usize) {
        if HeapObjectHeader::IsFinalizable(header) {
            if (*this).current_unfinalized_.is_null() {
                (*this).current_unfinalized_ = header;
                (*this).result_.unfinalized_objects_head = header;
            } else {
                HeapObjectHeader::SetNextUnfinalized((*this).current_unfinalized_, header);
                (*this).current_unfinalized_ = header;
            }
            (*this).found_finalizer_ = true;
        } else {
            SetMemoryInaccessible(header as *mut rt::c_void, size);
        }
    }

    #[inline]
    pub unsafe fn GetResult(this: *mut Self, is_empty: bool) -> *mut SweepingState_SweptPageState {
        (*this).result_.is_empty = is_empty;
        &raw mut (*this).result_
    }
}

pub unsafe fn SweepNormalPage_0a5c(
    ret: *mut SweepingState_SweptPageState,
    page: *mut NormalPage,
    page_allocator: *mut PageAllocator,
    sticky_bits: StickyBits,
) {
    rt::local!(builder, DeferredFinalizationBuilder<DiscardingFreeHandler>);
    DeferredFinalizationBuilder::<DiscardingFreeHandler>::local_ctor_BasePage_ref_PageAllocator_ref_829e7(
        builder,
        page as *mut BasePage,
        page_allocator,
    );
    let _builder = rt::guard(builder);
    let bitmap = NormalPage::object_start_bitmap(page);
    let mut live_bytes: usize = 0;
    let mut start_of_gap = NormalPage::PayloadStart(page);
    let clear_bit_if_coalesced_entry = SweepNormalPage_Lambda::<DeferredFinalizationBuilder<DiscardingFreeHandler>> {
        bitmap,
        start_of_gap: &raw mut start_of_gap,
        _of: std::marker::PhantomData,
    };
    let mut begin = NormalPage::PayloadStart(page);
    let end = NormalPage::PayloadEnd(page);
    while begin != end {
        ObjectStartBitmap::SetBit::<1>(bitmap, begin);
        let header = begin as *mut HeapObjectHeader;
        let size = HeapObjectHeader::AllocatedSize_0(header);
        // Check if this is a free list entry.
        if HeapObjectHeader::IsFree_1(header) {
            SetMemoryInaccessible(header as *mut rt::c_void, kFreeListEntrySize.min(size));
            // This prevents memory from being discarded in configurations where
            // `CheckMemoryIsInaccessibleIsNoop()` is false.
            SweepNormalPage_Lambda::<DeferredFinalizationBuilder<DiscardingFreeHandler>>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !HeapObjectHeader::IsMarked_1(header) {
            DeferredFinalizationBuilder::<DiscardingFreeHandler>::AddFinalizer(builder, header, size);
            SweepNormalPage_Lambda::<DeferredFinalizationBuilder<DiscardingFreeHandler>>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // The object is alive.
        let header_address = header as *mut u8;
        if start_of_gap != header_address {
            let new_free_list_entry_size = rt::ptr_diff(header_address, start_of_gap) as usize;
            DeferredFinalizationBuilder::<DiscardingFreeHandler>::local_AddFreeListEntry_u8_ptr_usize_98844(
                builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
        }
        StickyUnmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    let _cmp = CmpEQImpl_bool_bool(is_empty, BasePage::marked_bytes(page as *const BasePage) == 0);
    rt::check!(_cmp, V8_Fatal, c"is_empty == page->marked_bytes() == 0");
    rt::check!(
        !is_empty || start_of_gap == NormalPage::PayloadStart(page),
        V8_Fatal,
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != NormalPage::PayloadEnd(page) {
        DeferredFinalizationBuilder::<DiscardingFreeHandler>::local_AddFreeListEntry_u8_ptr_usize_98844(
            builder,
            start_of_gap,
            rt::ptr_diff(NormalPage::PayloadEnd(page), start_of_gap) as usize,
        );
        ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
    }
    NormalPage::SetAllocatedBytesAtLastGC(page, live_bytes);
    BasePage::ResetMarkedBytes(
        page as *mut BasePage,
        if sticky_bits == sticky_bits::kDisabled { 0 } else { live_bytes },
    );
    SweepingState_SweptPageState::ctor_SweptPageState_ref(
        ret,
        DeferredFinalizationBuilder::<DiscardingFreeHandler>::GetResult(builder, is_empty),
    );
}

pub unsafe fn SweepNormalPage_97f5(
    ret: *mut SweepingState_SweptPageState,
    page: *mut NormalPage,
    page_allocator: *mut PageAllocator,
    sticky_bits: StickyBits,
) {
    rt::local!(builder, DeferredFinalizationBuilder<RegularFreeHandler>);
    DeferredFinalizationBuilder::<RegularFreeHandler>::local_ctor_BasePage_ref_PageAllocator_ref_bd995(
        builder,
        page as *mut BasePage,
        page_allocator,
    );
    let _builder = rt::guard(builder);
    let bitmap = NormalPage::object_start_bitmap(page);
    let mut live_bytes: usize = 0;
    let mut start_of_gap = NormalPage::PayloadStart(page);
    let clear_bit_if_coalesced_entry = SweepNormalPage_Lambda::<DeferredFinalizationBuilder<RegularFreeHandler>> {
        bitmap,
        start_of_gap: &raw mut start_of_gap,
        _of: std::marker::PhantomData,
    };
    let mut begin = NormalPage::PayloadStart(page);
    let end = NormalPage::PayloadEnd(page);
    while begin != end {
        ObjectStartBitmap::SetBit::<1>(bitmap, begin);
        let header = begin as *mut HeapObjectHeader;
        let size = HeapObjectHeader::AllocatedSize_0(header);
        // Check if this is a free list entry.
        if HeapObjectHeader::IsFree_1(header) {
            SetMemoryInaccessible(header as *mut rt::c_void, kFreeListEntrySize.min(size));
            // This prevents memory from being discarded in configurations where
            // `CheckMemoryIsInaccessibleIsNoop()` is false.
            SweepNormalPage_Lambda::<DeferredFinalizationBuilder<RegularFreeHandler>>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !HeapObjectHeader::IsMarked_1(header) {
            DeferredFinalizationBuilder::<RegularFreeHandler>::AddFinalizer(builder, header, size);
            SweepNormalPage_Lambda::<DeferredFinalizationBuilder<RegularFreeHandler>>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // The object is alive.
        let header_address = header as *mut u8;
        if start_of_gap != header_address {
            let new_free_list_entry_size = rt::ptr_diff(header_address, start_of_gap) as usize;
            DeferredFinalizationBuilder::<RegularFreeHandler>::local_AddFreeListEntry_u8_ptr_usize_e369f(
                builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
        }
        StickyUnmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    let _cmp = CmpEQImpl_bool_bool(is_empty, BasePage::marked_bytes(page as *const BasePage) == 0);
    rt::check!(_cmp, V8_Fatal, c"is_empty == page->marked_bytes() == 0");
    rt::check!(
        !is_empty || start_of_gap == NormalPage::PayloadStart(page),
        V8_Fatal,
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != NormalPage::PayloadEnd(page) {
        DeferredFinalizationBuilder::<RegularFreeHandler>::local_AddFreeListEntry_u8_ptr_usize_e369f(
            builder,
            start_of_gap,
            rt::ptr_diff(NormalPage::PayloadEnd(page), start_of_gap) as usize,
        );
        ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
    }
    NormalPage::SetAllocatedBytesAtLastGC(page, live_bytes);
    BasePage::ResetMarkedBytes(
        page as *mut BasePage,
        if sticky_bits == sticky_bits::kDisabled { 0 } else { live_bytes },
    );
    SweepingState_SweptPageState::ctor_SweptPageState_ref(
        ret,
        DeferredFinalizationBuilder::<RegularFreeHandler>::GetResult(builder, is_empty),
    );
}

pub unsafe fn SweepNormalPage_a1bd(
    ret: *mut InlinedFinalizationBuilderBase_ResultType,
    page: *mut NormalPage,
    page_allocator: *mut PageAllocator,
    sticky_bits: StickyBits,
) {
    rt::local!(builder, InlinedFinalizationBuilder_DiscardingFreeHandler);
    InlinedFinalizationBuilder_DiscardingFreeHandler::ctor(builder, page as *mut BasePage, page_allocator);
    let bitmap = NormalPage::object_start_bitmap(page);
    let mut live_bytes: usize = 0;
    let mut start_of_gap = NormalPage::PayloadStart(page);
    let clear_bit_if_coalesced_entry = SweepNormalPage_Lambda::<InlinedFinalizationBuilder_DiscardingFreeHandler> {
        bitmap,
        start_of_gap: &raw mut start_of_gap,
        _of: std::marker::PhantomData,
    };
    let mut begin = NormalPage::PayloadStart(page);
    let end = NormalPage::PayloadEnd(page);
    while begin != end {
        ObjectStartBitmap::SetBit::<1>(bitmap, begin);
        let header = begin as *mut HeapObjectHeader;
        let size = HeapObjectHeader::AllocatedSize_0(header);
        // Check if this is a free list entry.
        if HeapObjectHeader::IsFree_1(header) {
            SetMemoryInaccessible(header as *mut rt::c_void, kFreeListEntrySize.min(size));
            // This prevents memory from being discarded in configurations where
            // `CheckMemoryIsInaccessibleIsNoop()` is false.
            SweepNormalPage_Lambda::<InlinedFinalizationBuilder_DiscardingFreeHandler>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !HeapObjectHeader::IsMarked_1(header) {
            InlinedFinalizationBuilder_DiscardingFreeHandler::AddFinalizer(builder, header, size);
            SweepNormalPage_Lambda::<InlinedFinalizationBuilder_DiscardingFreeHandler>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // The object is alive.
        let header_address = header as *mut u8;
        if start_of_gap != header_address {
            let new_free_list_entry_size = rt::ptr_diff(header_address, start_of_gap) as usize;
            InlinedFinalizationBuilder_DiscardingFreeHandler::AddFreeListEntry(
                builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
        }
        StickyUnmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    let _cmp = CmpEQImpl_bool_bool(is_empty, BasePage::marked_bytes(page as *const BasePage) == 0);
    rt::check!(_cmp, V8_Fatal, c"is_empty == page->marked_bytes() == 0");
    rt::check!(
        !is_empty || start_of_gap == NormalPage::PayloadStart(page),
        V8_Fatal,
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != NormalPage::PayloadEnd(page) {
        InlinedFinalizationBuilder_DiscardingFreeHandler::AddFreeListEntry(
            builder,
            start_of_gap,
            rt::ptr_diff(NormalPage::PayloadEnd(page), start_of_gap) as usize,
        );
        ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
    }
    NormalPage::SetAllocatedBytesAtLastGC(page, live_bytes);
    BasePage::ResetMarkedBytes(
        page as *mut BasePage,
        if sticky_bits == sticky_bits::kDisabled { 0 } else { live_bytes },
    );
    InlinedFinalizationBuilderBase_ResultType::ctor_ResultType_ref(
        ret,
        InlinedFinalizationBuilder_DiscardingFreeHandler::GetResult(builder, is_empty),
    );
}

pub unsafe fn SweepNormalPage_5966(
    ret: *mut InlinedFinalizationBuilderBase_ResultType,
    page: *mut NormalPage,
    page_allocator: *mut PageAllocator,
    sticky_bits: StickyBits,
) {
    rt::local!(builder, InlinedFinalizationBuilder_RegularFreeHandler);
    InlinedFinalizationBuilder_RegularFreeHandler::ctor(builder, page as *mut BasePage, page_allocator);
    let bitmap = NormalPage::object_start_bitmap(page);
    let mut live_bytes: usize = 0;
    let mut start_of_gap = NormalPage::PayloadStart(page);
    let clear_bit_if_coalesced_entry = SweepNormalPage_Lambda::<InlinedFinalizationBuilder_RegularFreeHandler> {
        bitmap,
        start_of_gap: &raw mut start_of_gap,
        _of: std::marker::PhantomData,
    };
    let mut begin = NormalPage::PayloadStart(page);
    let end = NormalPage::PayloadEnd(page);
    while begin != end {
        ObjectStartBitmap::SetBit::<1>(bitmap, begin);
        let header = begin as *mut HeapObjectHeader;
        let size = HeapObjectHeader::AllocatedSize_0(header);
        // Check if this is a free list entry.
        if HeapObjectHeader::IsFree_1(header) {
            SetMemoryInaccessible(header as *mut rt::c_void, kFreeListEntrySize.min(size));
            // This prevents memory from being discarded in configurations where
            // `CheckMemoryIsInaccessibleIsNoop()` is false.
            SweepNormalPage_Lambda::<InlinedFinalizationBuilder_RegularFreeHandler>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !HeapObjectHeader::IsMarked_1(header) {
            InlinedFinalizationBuilder_RegularFreeHandler::AddFinalizer(builder, header, size);
            SweepNormalPage_Lambda::<InlinedFinalizationBuilder_RegularFreeHandler>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // The object is alive.
        let header_address = header as *mut u8;
        if start_of_gap != header_address {
            let new_free_list_entry_size = rt::ptr_diff(header_address, start_of_gap) as usize;
            InlinedFinalizationBuilder_RegularFreeHandler::AddFreeListEntry(
                builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
        }
        StickyUnmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    let _cmp = CmpEQImpl_bool_bool(is_empty, BasePage::marked_bytes(page as *const BasePage) == 0);
    rt::check!(_cmp, V8_Fatal, c"is_empty == page->marked_bytes() == 0");
    rt::check!(
        !is_empty || start_of_gap == NormalPage::PayloadStart(page),
        V8_Fatal,
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != NormalPage::PayloadEnd(page) {
        InlinedFinalizationBuilder_RegularFreeHandler::AddFreeListEntry(
            builder,
            start_of_gap,
            rt::ptr_diff(NormalPage::PayloadEnd(page), start_of_gap) as usize,
        );
        ObjectStartBitmap::SetBit::<1>(bitmap, start_of_gap);
    }
    NormalPage::SetAllocatedBytesAtLastGC(page, live_bytes);
    BasePage::ResetMarkedBytes(
        page as *mut BasePage,
        if sticky_bits == sticky_bits::kDisabled { 0 } else { live_bytes },
    );
    InlinedFinalizationBuilderBase_ResultType::ctor_ResultType_ref(
        ret,
        InlinedFinalizationBuilder_RegularFreeHandler::GetResult(builder, is_empty),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepNormalPage_Lambda<FinalizationBuilder> {
    pub bitmap: *mut ObjectStartBitmap,
    pub start_of_gap: *mut *mut u8,
    pub _of: std::marker::PhantomData<FinalizationBuilder>,
}

impl<FinalizationBuilder: Copy> SweepNormalPage_Lambda<FinalizationBuilder> {
    #[inline]
    pub unsafe fn call(this: *const Self, address: *mut u8) {
        if address != *(*this).start_of_gap {
            // Clear only if not the first freed entry.
            ObjectStartBitmap::ClearBit::<1>((*this).bitmap, address);
        } else {
            // Otherwise, set the bit.
            ObjectStartBitmap::SetBit::<1>((*this).bitmap, address);
        }
    }
}

pub static kSweepWithoutSpaceAssignment: rt::Const<*mut BaseSpace> = rt::Const::new(std::ptr::null_mut::<BaseSpace>());

pub type EmptyPageHandling = i32;
pub mod empty_page_handling {
    pub const kDestroy: i32 = 0;
    pub const kReturn: i32 = 1;
}

/// SweepFinalizer is responsible for heap/space/page finalization. Finalization
/// is defined as a step following concurrent sweeping which:
/// - calls finalizers;
/// - returns (unmaps) empty pages;
/// - merges freelists to the space's freelist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepFinalizer {
    pub platform_: *mut Platform,
    pub stats_collector_: *mut StatsCollector,
    pub space_: *mut BaseSpace,
    pub unused_destroyed_normal_pages_: *mut usize,
    /// Largest consecutive block of memory. This is the largest free list entry
    /// for normal pages and the largest page size for large objects.
    pub largest_consecutive_block_: usize,
    pub free_memory_handling_: FreeMemoryHandling,
    pub empty_page_handling_: EmptyPageHandling,
}

impl SweepFinalizer {
    #[inline]
    pub unsafe fn new(
        platform: *mut Platform,
        stats_collector: *mut StatsCollector,
        space: *mut BaseSpace,
        unused_destroyed_normal_pages: *mut usize,
        free_memory_handling: FreeMemoryHandling,
        empty_page_handling_type: EmptyPageHandling,
    ) -> Self {
        Self {
            platform_: platform,
            stats_collector_: stats_collector,
            space_: space,
            unused_destroyed_normal_pages_: unused_destroyed_normal_pages,
            largest_consecutive_block_: 0,
            free_memory_handling_: free_memory_handling,
            empty_page_handling_: empty_page_handling_type,
        }
    }

    /// Finalizes all space states, irrespective of deadlines and sizes.
    #[inline]
    pub unsafe fn Finalize(this: *mut Self, states: *mut SpaceStates) {
        for state in rt::each(SpaceStates::begin(states).__i_, SpaceStates::end(states).__i_) {
            Self::Finalize_SweepingState_ref(this, state);
        }
    }

    #[inline]
    pub unsafe fn Finalize_SweepingState_ref(this: *mut Self, state: *mut SweepingState) {
        loop {
            rt::local!(page_state, __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>);
            ThreadSafeStack::<SweepingState_SweptPageState>::local_Pop_ed098(
                page_state,
                &raw mut (*state).swept_unfinalized_pages,
            );
            let _page_state = rt::guard(page_state);
            if !__Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_to_bool_const_a816d(page_state) {
                break;
            }
            Self::FinalizePage(this, __Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_op_deref_3969b(page_state));
        }
    }

    /// Finalizes a given SweepingState with a deadline and size. Only returns
    /// true if a single memory block of at least `size` bytes was returned to the
    /// free list and false otherwise.
    #[inline]
    pub unsafe fn FinalizeWithDeadlineAndSize(
        this: *mut Self,
        scope_id: StatsCollector_ScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
        size: usize,
    ) -> bool {
        if ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(&raw const (*state).swept_unfinalized_pages) {
            return false;
        }
        let _finalize_scope = rt::scoped(StatsCollector_InternalScope::<1, 0>::new((*this).stats_collector_, scope_id));
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            rt::local!(page_state, __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>);
            ThreadSafeStack::<SweepingState_SweptPageState>::local_Pop_ed098(
                page_state,
                &raw mut (*state).swept_unfinalized_pages,
            );
            let _page_state = rt::guard(page_state);
            if !__Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_to_bool_const_a816d(page_state) {
                break;
            }
            Self::FinalizePage(this, __Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_op_deref_3969b(page_state));
            if size <= (*this).largest_consecutive_block_ {
                return true;
            }
            if DeadlineChecker::Check(&raw mut deadline_check) {
                break;
            }
        }
        false
    }

    /// Finalizes a given SweepingState with a deadline. Returns false if the
    /// deadline exceeded and true if all pages are finalized.
    #[inline]
    pub unsafe fn FinalizeWithDeadline(
        this: *mut Self,
        scope_id: StatsCollector_ScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
    ) -> bool {
        if ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(&raw const (*state).swept_unfinalized_pages) {
            return true;
        }
        let _finalize_scope = rt::scoped(StatsCollector_InternalScope::<1, 0>::new((*this).stats_collector_, scope_id));
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            rt::local!(page_state, __Cr_optional_695cf<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>);
            ThreadSafeStack::<SweepingState_SweptPageState>::local_Pop_ed098(
                page_state,
                &raw mut (*state).swept_unfinalized_pages,
            );
            let _page_state = rt::guard(page_state);
            if !__Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_to_bool_const_a816d(page_state) {
                break;
            }
            Self::FinalizePage(this, __Cr_optional_695cf::<SweepingState_SweptPageState, __optional_move_base_SweptPageState_0>::__Cr_op_deref_3969b(page_state));
            if DeadlineChecker::Check(&raw mut deadline_check) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn FinalizePage(this: *mut Self, page_state: *mut SweepingState_SweptPageState) {
        let page = (*page_state).page;
        // Call finalizers.
        let finalize_header = SweepFinalizer_FinalizePage_Lambda { _empty: 0 };
        let cage_base = CageBaseGlobal::Get();
        let mut next_unfinalized: *mut HeapObjectHeader = std::ptr::null_mut::<HeapObjectHeader>();
        let mut unfinalized_header = (*page_state).unfinalized_objects_head;
        while !unfinalized_header.is_null() {
            next_unfinalized = (*unfinalized_header).GetNextUnfinalized(cage_base);
            SweepFinalizer_FinalizePage_Lambda::call(&raw const finalize_header, unfinalized_header);
            unfinalized_header = next_unfinalized;
        }
        // Unmap page if empty.
        if (*page_state).is_empty {
            if (*this).empty_page_handling_ == empty_page_handling::kDestroy {
                if !BasePage::is_large(page) {
                    *(*this).unused_destroyed_normal_pages_ = (*(*this).unused_destroyed_normal_pages_).wrapping_add(1);
                } else {
                    // Normal pages are added to the page pool when destroyed and thus
                    // cannot be used for a large page allocation.
                    (*this).largest_consecutive_block_ =
                        LargePage::PayloadSize(LargePage::internal_From_BasePage_ptr_458e0(page))
                            .max((*this).largest_consecutive_block_);
                }
                BasePage::Destroy(page);
                return;
            }
            // Otherwise, we currently sweep on allocation. Reinitialize the empty
            // page and return it right away.
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            // If a space has been assigned to the finalizer, then repurpose empty
            // pages for that space. Otherwise just retain the current space for an
            // empty page.
            if !(*this).space_.is_null() {
                BasePage::ChangeOwner(normal_page as *mut BasePage, (*this).space_);
            }
            FreeList::Clear(&raw mut (*page_state).cached_free_list);
            FreeList::Add(
                &raw mut (*page_state).cached_free_list,
                FreeList_Block {
                    address: NormalPage::PayloadStart(normal_page) as *mut rt::c_void,
                    size: NormalPage::PayloadSize(),
                },
            );
            __Cr_vector_Block_6f0df::__Cr_clear_b473f(&raw mut (*page_state).unfinalized_free_list);
            (*page_state).largest_new_free_list_entry = NormalPage::PayloadSize();
        }
        // We either swept a non-empty page for which the space should already match
        // or we swept an empty page for which the owner was changed.
        // Merge freelists without finalizers.
        let space_freelist =
            NormalPageSpace::free_list(NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(page)));
        FreeList::Append(space_freelist, &raw mut (*page_state).cached_free_list);
        // Merge freelist with finalizers.
        if !__Cr_vector_Block_6f0df::empty(&raw const (*page_state).unfinalized_free_list) {
            let mut handler: unique_ptr_FreeHandlerBase = if ShouldDiscardMemory((*this).free_memory_handling_) {
                unique_ptr_FreeHandlerBase::new_165(rt::new_at(
                    rt::operator_new(size_of::<DiscardingFreeHandler>()) as *mut DiscardingFreeHandler,
                    DiscardingFreeHandler::new(
                        ((**((*this).platform_ as *const *const Platform_vtable)).GetPageAllocator)((*this).platform_),
                        space_freelist,
                        page,
                    ),
                ) as *mut FreeHandlerBase)
            } else {
                unique_ptr_FreeHandlerBase::new_165(rt::new_at(
                    rt::operator_new(size_of::<RegularFreeHandler>()) as *mut RegularFreeHandler,
                    RegularFreeHandler::new(
                        ((**((*this).platform_ as *const *const Platform_vtable)).GetPageAllocator)((*this).platform_),
                        space_freelist,
                        page,
                    ),
                ) as *mut FreeHandlerBase)
            };
            let _handler = rt::guard(&raw mut handler);
            let this_3 = handler.op_arrow();
            ((**(this_3 as *const *const FreeHandlerBase_vtable)).FreeFreeList)(
                this_3,
                &raw mut (*page_state).unfinalized_free_list,
            );
        }
        (*this).largest_consecutive_block_ =
            (*page_state).largest_new_free_list_entry.max((*this).largest_consecutive_block_);
        // After the page was fully finalized and freelists have been merged, verify
        // that the bitmap is consistent.
        // Add the page to the space.
        BaseSpace::AddPage(BasePage::space(page), page);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepFinalizer_FinalizePage_Lambda {
    pub _empty: u8,
}

impl SweepFinalizer_FinalizePage_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        let size = HeapObjectHeader::AllocatedSize_0(header);
        HeapObjectHeader::Finalize(header);
        SetMemoryInaccessible(header as *mut rt::c_void, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorThreadSweeper {
    pub platform_: *mut Platform,
    pub stats_collector_: *mut StatsCollector,
    /// Largest consecutive block of memory. This is the largest free list entry
    /// for normal pages and the largest page size for large objects.
    pub largest_consecutive_block_: usize,
    pub space_: *mut BaseSpace,
    pub unused_destroyed_normal_pages_: *mut usize,
    pub free_memory_handling_: FreeMemoryHandling,
    pub empty_page_handling_: EmptyPageHandling,
    pub sticky_bits_: StickyBits,
}

impl MutatorThreadSweeper {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        platform: *mut Platform,
        stats_collector: *mut StatsCollector,
        space: *mut BaseSpace,
        unused_destroyed_normal_pages: *mut usize,
        free_memory_handling: FreeMemoryHandling,
        empty_page_handling: EmptyPageHandling,
    ) -> Self {
        Self {
            platform_: platform,
            stats_collector_: stats_collector,
            largest_consecutive_block_: 0,
            space_: space,
            unused_destroyed_normal_pages_: unused_destroyed_normal_pages,
            free_memory_handling_: free_memory_handling,
            empty_page_handling_: empty_page_handling,
            sticky_bits_: HeapBase::sticky_bits(heap),
        }
    }

    #[inline]
    pub unsafe fn SweepLiveLargePage(page: *mut LargePage, sticky_bits: StickyBits) {
        let header = LargePage::ObjectHeader(page);
        rt::check!(HeapObjectHeader::IsMarked_0(header), V8_Fatal, c"header->IsMarked()");
        StickyUnmark(header, sticky_bits);
        if sticky_bits == sticky_bits::kDisabled {
            BasePage::ResetMarkedBytes(page as *mut BasePage, 0);
        }
        BaseSpace::AddPage(BasePage::space(page as *const BasePage), page as *mut BasePage);
    }

    #[inline]
    pub unsafe fn Sweep(this: *mut Self, states: *mut SpaceStates) {
        for state in rt::each(SpaceStates::begin(states).__i_, SpaceStates::end(states).__i_) {
            Self::Sweep_SweepingState_ref(this, state);
        }
    }

    #[inline]
    pub unsafe fn Sweep_SweepingState_ref(this: *mut Self, state: *mut SweepingState) {
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::local_Pop_9d6f2(&raw mut (*state).unswept_pages);
            if !page.__Cr_to_bool_const_b2e93() {
                break;
            }
            Self::SweepPage(this, *__Cr_optional_15d95::<*mut BasePage>::__Cr_op_deref_67575(&raw mut page));
        }
    }

    #[inline]
    pub unsafe fn SweepPage(this: *mut Self, page: *mut BasePage) {
        HeapVisitor::<Self>::internal_Traverse_BasePage_ref_f4884(this as *mut HeapVisitor<Self>, page);
    }

    /// Returns true if out of work. This implies that sweeping is done only if
    /// `sweeping_mode` is kAll.
    #[inline]
    pub unsafe fn FinalizeAndSweepWithDeadline(
        this: *mut Self,
        scope_id: StatsCollector_ScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
        sweeping_mode: MutatorThreadSweepingMode,
    ) -> bool {
        // First, prioritize finalization of pages that were swept concurrently.
        let mut finalizer = SweepFinalizer::new(
            (*this).platform_,
            (*this).stats_collector_,
            (*this).space_,
            (*this).unused_destroyed_normal_pages_,
            (*this).free_memory_handling_,
            empty_page_handling::kDestroy,
        );
        if !SweepFinalizer::FinalizeWithDeadline(&raw mut finalizer, scope_id, state, deadline) {
            return false;
        }
        if sweeping_mode != mutator_thread_sweeping_mode::kOnlyFinalizers {
            // Help out the concurrent sweeper.
            if !Self::SweepSpaceWithDeadline(this, state, deadline) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn SweepWithDeadlineAndSize(
        this: *mut Self,
        scope_id: StatsCollector_ScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
        size: usize,
    ) -> bool {
        if ThreadSafeStack::<*mut BasePage>::IsEmpty(&raw const (*state).unswept_pages) {
            return false;
        }
        let _sweep_scope = rt::scoped(StatsCollector_InternalScope::<1, 0>::new((*this).stats_collector_, scope_id));
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::local_Pop_9d6f2(&raw mut (*state).unswept_pages);
            if !page.__Cr_to_bool_const_b2e93() {
                break;
            }
            Self::SweepPage(this, *__Cr_optional_15d95::<*mut BasePage>::__Cr_op_deref_67575(&raw mut page));
            if size <= (*this).largest_consecutive_block_ {
                return true;
            }
            if DeadlineChecker::Check(&raw mut deadline_check) {
                break;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn SweepSpaceWithDeadline(this: *mut Self, state: *mut SweepingState, deadline: TimeTicks) -> bool {
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::local_Pop_9d6f2(&raw mut (*state).unswept_pages);
            if !page.__Cr_to_bool_const_b2e93() {
                break;
            }
            HeapVisitor::<Self>::internal_Traverse_BasePage_ref_f4884(
                this as *mut HeapVisitor<Self>,
                *__Cr_optional_15d95::<*mut BasePage>::__Cr_op_deref_67575(&raw mut page),
            );
            if DeadlineChecker::Check(&raw mut deadline_check) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        if ShouldDiscardMemory((*this).free_memory_handling_) {
            BasePage::ResetDiscardedMemory(page as *mut BasePage);
        }
        rt::local!(result, InlinedFinalizationBuilderBase_ResultType);
        if ShouldDiscardMemory((*this).free_memory_handling_) {
            SweepNormalPage_a1bd(
                result,
                page,
                ((**((*this).platform_ as *const *const Platform_vtable)).GetPageAllocator)((*this).platform_),
                (*this).sticky_bits_,
            );
        } else {
            SweepNormalPage_5966(
                result,
                page,
                ((**((*this).platform_ as *const *const Platform_vtable)).GetPageAllocator)((*this).platform_),
                (*this).sticky_bits_,
            );
        }
        if (*result).is_empty && (*this).empty_page_handling_ == empty_page_handling::kDestroy {
            NormalPage::Destroy(page);
            *(*this).unused_destroyed_normal_pages_ = (*(*this).unused_destroyed_normal_pages_).wrapping_add(1);
        } else {
            if !(*this).space_.is_null() {
                BasePage::ChangeOwner(page as *mut BasePage, (*this).space_);
            }
            let target_space =
                NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(page as *const BasePage));
            BaseSpace::AddPage(target_space as *mut BaseSpace, page as *mut BasePage);
            if (*result).is_empty {
                FreeList::Add(
                    NormalPageSpace::free_list(target_space),
                    FreeList_Block {
                        address: NormalPage::PayloadStart(page) as *mut rt::c_void,
                        size: NormalPage::PayloadSize(),
                    },
                );
            } else {
                FreeList::Append(NormalPageSpace::free_list(target_space), &raw mut (*result).free_list);
            }
            // Verify that the bitmap is consistent with headers.
            (*this).largest_consecutive_block_ =
                (if (*result).is_empty { NormalPage::PayloadSize() } else { (*result).largest_new_free_list_entry })
                    .max((*this).largest_consecutive_block_);
        }
        true
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        let header = LargePage::ObjectHeader(page);
        rt::check!(!HeapObjectHeader::IsMarked_0(header), V8_Fatal, c"!header->IsMarked()");
        HeapObjectHeader::Finalize(header);
        (*this).largest_consecutive_block_ = LargePage::PayloadSize(page).max((*this).largest_consecutive_block_);
        LargePage::Destroy(page);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTask {
    pub base: JobTask,
    pub heap_: *mut HeapBase,
    pub page_allocator_: *mut PageAllocator,
    pub space_states_: *mut SpaceStates,
    pub empty_normal_pages_: *mut SweepingState,
    pub empty_large_pages_: *mut SweepingState,
    pub current_sweeping_state_: *mut SweepingState,
    pub is_completed_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub free_memory_handling_: FreeMemoryHandling,
    pub sticky_bits_: StickyBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTask_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweepTask),
    pub delete: unsafe fn(*mut ConcurrentSweepTask),
    pub Run: unsafe fn(*mut ConcurrentSweepTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ConcurrentSweepTask, usize) -> usize,
}

pub static ConcurrentSweepTask_VTABLE: rt::Const<(rt::VTable<ConcurrentSweepTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSweepTask_vtable {
            destroy: ConcurrentSweepTask::dtor,
            delete: |p0| unsafe {
                ConcurrentSweepTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentSweepTask::Run,
            GetMaxConcurrency: ConcurrentSweepTask::GetMaxConcurrency,
        },
    },));

impl ConcurrentSweepTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        platform: *mut Platform,
        heap: *mut HeapBase,
        space_states: *mut SpaceStates,
        empty_normal_pages: *mut SweepingState,
        empty_large_pages: *mut SweepingState,
        free_memory_handling: FreeMemoryHandling,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap_: heap,
            page_allocator_: ((**(platform as *const *const Platform_vtable)).GetPageAllocator)(platform),
            space_states_: space_states,
            empty_normal_pages_: empty_normal_pages,
            empty_large_pages_: empty_large_pages,
            current_sweeping_state_: std::ptr::null_mut::<SweepingState>(),
            is_completed_: __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false),
            free_memory_handling_: free_memory_handling,
            sticky_bits_: HeapBase::sticky_bits(heap),
        };
        this.base.vptr = &raw const ConcurrentSweepTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 1>::new(
            HeapBase::stats_collector((*this).heap_),
            StatsCollector::kConcurrentSweep,
        ));
        // Sweep empty normal pages first. These pages can be reused across all
        // regular spaces.
        if !Self::SweepStateOrYield(this, delegate, (*this).empty_normal_pages_) {
            return;
        }
        for state in
            rt::each(SpaceStates::begin((*this).space_states_).__i_, SpaceStates::end((*this).space_states_).__i_)
        {
            if !Self::SweepStateOrYield(this, delegate, state) {
                return;
            }
        }
        // Sweep empty large pages last. They generally cannot be reused.
        // TODO(mlippautz): We could split them into pages that can be split up for
        // normal pages.
        if !Self::SweepStateOrYield(this, delegate, (*this).empty_large_pages_) {
            return;
        }
        __atomic_base_bool_0::store(&raw mut (*this).is_completed_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        (if __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_completed_.base,
            memory_order_relaxed,
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }

    /// Returns true if sweeping completed, or false if it yielded.
    #[inline]
    pub unsafe fn SweepStateOrYield(this: *mut Self, delegate: *mut JobDelegate, state: *mut SweepingState) -> bool {
        (*this).current_sweeping_state_ = state;
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::local_Pop_9d6f2(&raw mut (*state).unswept_pages);
            if !page.__Cr_to_bool_const_b2e93() {
                break;
            }
            HeapVisitor::<Self>::internal_Traverse_BasePage_ref_31050(
                this as *mut HeapVisitor<Self>,
                *__Cr_optional_15d95::<*mut BasePage>::__Cr_op_deref_67575(&raw mut page),
            );
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return false;
            }
        }
        (*this).current_sweeping_state_ = std::ptr::null_mut::<SweepingState>();
        true
    }

    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        if ShouldDiscardMemory((*this).free_memory_handling_) {
            BasePage::ResetDiscardedMemory(page as *mut BasePage);
        }
        rt::local!(sweep_result, SweepingState_SweptPageState);
        if ShouldDiscardMemory((*this).free_memory_handling_) {
            SweepNormalPage_0a5c(sweep_result, page, (*this).page_allocator_, (*this).sticky_bits_);
        } else {
            SweepNormalPage_97f5(sweep_result, page, (*this).page_allocator_, (*this).sticky_bits_);
        }
        let _sweep_result = rt::guard(sweep_result);
        {
            rt::temp!(t_1, SweepingState_SweptPageState);
            ThreadSafeStack::<SweepingState_SweptPageState>::Push_SweptPageState(
                &raw mut (*(*this).current_sweeping_state_).swept_unfinalized_pages,
                {
                    SweepingState_SweptPageState::ctor_SweptPageState_ref(t_1.p(), sweep_result);
                    t_1.live()
                },
            );
        }
        true
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        let header = LargePage::ObjectHeader(page);
        rt::check!(!HeapObjectHeader::IsMarked_0(header), V8_Fatal, c"!header->IsMarked()");
        let unfinalized_objects: *mut HeapObjectHeader = if HeapObjectHeader::IsFinalizable(header) {
            LargePage::ObjectHeader(page)
        } else {
            std::ptr::null_mut::<HeapObjectHeader>()
        };
        // Avoid directly destroying large pages here as counter updates and
        // backend access in BasePage::Destroy() are not concurrency safe.
        {
            rt::temp!(t_1, SweepingState_SweptPageState);
            ThreadSafeStack::<SweepingState_SweptPageState>::Push_SweptPageState(
                &raw mut (*(*this).current_sweeping_state_).swept_unfinalized_pages,
                {
                    let v_2 = t_1.p();
                    (*v_2).page = page as *mut BasePage;
                    (*v_2).unfinalized_objects_head = unfinalized_objects;
                    FreeList::ctor(&raw mut (*v_2).cached_free_list);
                    (*v_2).unfinalized_free_list = __Cr_vector_Block_6f0df::new();
                    (*v_2).is_empty = true;
                    (*v_2).largest_new_free_list_entry = 0;
                    t_1.live()
                },
            );
        }
        true
    }
}

/// This visitor starts sweeping.
///
/// Normal spaces:
/// - Clears free lists.
/// - Moves all pages to local state (SpaceStates).
/// - ASAN: Poisons all unmarked object payloads.
///
/// Large spaces:
/// - Directly sweeps live objects and returns pages to the space.
/// - Moves dead objects to local state (SpaceStates).
/// - ASAN: Poisons all unmarked object payloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForSweepVisitor {
    pub heap_: *mut HeapBase,
    pub space_states_: *mut SpaceStates,
    pub empty_normal_pages_: *mut SweepingState,
    pub empty_large_pages_: *mut SweepingState,
    pub compactable_space_handling_: SweepingConfig_CompactableSpaceHandling,
}

impl PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        space_states: *mut SpaceStates,
        empty_normal_pages: *mut SweepingState,
        empty_large_pages: *mut SweepingState,
        compactable_space_handling: SweepingConfig_CompactableSpaceHandling,
    ) -> Self {
        Self {
            heap_: heap,
            space_states_: space_states,
            empty_normal_pages_: empty_normal_pages,
            empty_large_pages_: empty_large_pages,
            compactable_space_handling_: compactable_space_handling,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, raw_heap: *mut RawHeap) {
        {
            rt::temp!(t_1, SpaceStates);
            SpaceStates::op_assign_SpaceStates_ref((*this).space_states_, {
                SpaceStates::__Cr_ctor_usize_b202f(t_1.p(), RawHeap::size(raw_heap));
                t_1.live()
            });
        }
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_86388(this as *mut HeapVisitor<Self>, raw_heap);
    }

    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        if (*this).compactable_space_handling_ == sweeping_config_compactable_space_handling::kIgnore
            && BaseSpace::is_compactable(space as *const BaseSpace)
        {
            return true;
        }
        rt::check!(
            (*NormalPageSpace::linear_allocation_buffer(space)).size() == 0,
            V8_Fatal,
            c"!space.linear_allocation_buffer().size()"
        );
        FreeList::Clear(NormalPageSpace::free_list(space));
        rt::local!(space_pages, vector_BasePage_ptr);
        BaseSpace::RemoveAllPages(space_pages, space as *mut BaseSpace);
        let _space_pages = rt::guard(space_pages);
        sort_b0e4(
            vector_BasePage_ptr::begin(space_pages),
            vector_BasePage_ptr::end(space_pages),
            PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927 { _empty: 0 },
        );
        let first_non_empty_page = find_if_17ef(
            vector_BasePage_ptr::begin(space_pages),
            vector_BasePage_ptr::end(space_pages),
            PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932 { _empty: 0 },
        );
        ThreadSafeStack::<*mut BasePage>::Insert___wrap_iter_BasePage_ptr_ptr(
            &raw mut (*(*this).empty_normal_pages_).unswept_pages,
            vector_BasePage_ptr::begin(space_pages),
            first_non_empty_page,
        );
        ThreadSafeStack::<*mut BasePage>::Insert___wrap_iter_BasePage_ptr_ptr(
            &raw mut (*SpaceStates::op_index((*this).space_states_, BaseSpace::index(space as *const BaseSpace)))
                .unswept_pages,
            first_non_empty_page,
            vector_BasePage_ptr::end(space_pages),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927 {
    pub _empty: u8,
}

impl PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const BasePage, b: *const BasePage) -> bool {
        BasePage::marked_bytes(a) < BasePage::marked_bytes(b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932 {
    pub _empty: u8,
}

impl PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932 {
    #[inline]
    pub unsafe fn call(this: *const Self, page: *const BasePage) -> bool { BasePage::marked_bytes(page) != 0 }
}

impl PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, space: *mut LargePageSpace) -> bool {
        rt::local!(space_pages, vector_BasePage_ptr);
        BaseSpace::RemoveAllPages(space_pages, space as *mut BaseSpace);
        let _space_pages = rt::guard(space_pages);
        for page in rt::values(vector_BasePage_ptr::begin(space_pages).__i_, vector_BasePage_ptr::end(space_pages).__i_)
        {
            if BasePage::marked_bytes(page) != 0 {
                MutatorThreadSweeper::SweepLiveLargePage(
                    LargePage::internal_From_BasePage_ptr_458e0(page),
                    HeapBase::sticky_bits((*this).heap_),
                );
            } else {
                ThreadSafeStack::<*mut BasePage>::Push(&raw mut (*(*this).empty_large_pages_).unswept_pages, page);
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweeperImpl {
    pub heap_: *mut RawHeap,
    pub page_pool_: *mut NormalPageMemoryPool,
    pub stats_collector_: *mut StatsCollector,
    pub space_states_: SpaceStates,
    /// States for empty normal pages. These pages do have a space as owner which
    /// is updated as soon as the page is reused for a specific space.
    pub empty_normal_pages_: SweepingState,
    /// States for empty large pages.
    /// TODO(372512096): This can be further split into LO pages that are less than
    /// a regular page size and those that are multiple, where larger sizes can
    /// contribute to `unused_destroyed_normal_pages_`.
    pub empty_large_pages_: SweepingState,
    /// Number of pages that have been destroyed and have not been reused by the
    /// allocator yet. We assume that returning early on
    /// SweepForAllocationIfRunning() causes such pages to be picked up.
    pub unused_destroyed_normal_pages_: usize,
    pub platform_: *mut Platform,
    pub foreground_task_runner_: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub low_priority_foreground_task_runner_: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub config_: SweepingConfig,
    pub incremental_sweeper_handle_: SingleThreadedHandle,
    pub incremental_sweeper_low_priority_handle_: SingleThreadedHandle,
    pub concurrent_sweeper_handle_: unique_ptr_JobHandle,
    pub mutator_thread_sweeping_observers_: vector_064c,
    /// Indicates whether a low priority task has been invoked since the last
    /// scheduling of an incremental task.
    pub low_priority_task_ran_: bool,
    /// Indicates whether the sweeping phase is in progress.
    pub is_in_progress_: bool,
    pub notify_done_pending_: bool,
    /// Indicates whether whether the sweeper (or its finalization) is currently
    /// running on the main thread.
    pub is_sweeping_on_mutator_thread_: bool,
}

impl Sweeper_SweeperImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap_ = HeapBase::raw_heap(heap);
        (*this).page_pool_ = PageBackend::page_pool(HeapBase::page_backend(heap));
        (*this).stats_collector_ = HeapBase::stats_collector(heap);
        (*this).space_states_ = SpaceStates::new();
        SweepingState::ctor(&raw mut (*this).empty_normal_pages_);
        SweepingState::ctor(&raw mut (*this).empty_large_pages_);
        (*this).unused_destroyed_normal_pages_ = 0;
        (*this).platform_ = HeapBase::platform(heap);
        (*this).foreground_task_runner_ = shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_2f63b();
        (*this).low_priority_foreground_task_runner_ = shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_2f63b();
        (*this).config_ = SweepingConfig::new();
        (*this).incremental_sweeper_handle_ = SingleThreadedHandle::new();
        (*this).incremental_sweeper_low_priority_handle_ = SingleThreadedHandle::new();
        (*this).concurrent_sweeper_handle_ = unique_ptr_JobHandle::new_157();
        (*this).mutator_thread_sweeping_observers_ = vector_064c::new();
        (*this).low_priority_task_ran_ = false;
        (*this).is_in_progress_ = false;
        (*this).notify_done_pending_ = false;
        (*this).is_sweeping_on_mutator_thread_ = false;
        rt::check!(!(*this).platform_.is_null(), V8_Fatal, c"(platform_) != nullptr");
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::CancelAllSweepingTasks(this);
        vector_064c::__Cr_dtor_6810b(&raw mut (*this).mutator_thread_sweeping_observers_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).concurrent_sweeper_handle_);
        SingleThreadedHandle::dtor(&raw mut (*this).incremental_sweeper_low_priority_handle_);
        SingleThreadedHandle::dtor(&raw mut (*this).incremental_sweeper_handle_);
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).low_priority_foreground_task_runner_);
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).foreground_task_runner_);
        SweepingState::dtor(&raw mut (*this).empty_large_pages_);
        SweepingState::dtor(&raw mut (*this).empty_normal_pages_);
        SpaceStates::__Cr_dtor_7963e(&raw mut (*this).space_states_);
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self, config: SweepingConfig) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            (*this).stats_collector_,
            StatsCollector::kAtomicSweep,
        ));
        (*this).is_in_progress_ = true;
        (*this).config_ = config;
        if !(*this).foreground_task_runner_.__Cr_to_bool_const_8afed() {
            // The sweeper is already initialized when the platform may not be able to
            // return a foreground task runner. Lazily initialize the runners on first
            // sweep.
            shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).foreground_task_runner_,
                &mut rt::scoped(((**((*this).platform_ as *const *const Platform_vtable)).GetForegroundTaskRunner_2)(
                    (*this).platform_,
                    kForegroundRegularPriority,
                ))
                .0,
            );
            shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).low_priority_foreground_task_runner_,
                &mut rt::scoped(((**((*this).platform_ as *const *const Platform_vtable)).GetForegroundTaskRunner_2)(
                    (*this).platform_,
                    kForegroundLowPriority,
                ))
                .0,
            );
            // Having a low priority runner implies having a regular runner as well.
            rt::check!(
                (*this).low_priority_foreground_task_runner_.get().is_null()
                    || !(*this).foreground_task_runner_.get().is_null(),
                V8_Fatal,
                c"low_priority_foreground_task_runner_.get() implies foreground_task_runner_.get()"
            );
            let supports_non_nestable_tasks = Sweeper_SweeperImpl_Start_Lambda { _empty: 0 };
            if !Sweeper_SweeperImpl_Start_Lambda::call(
                &raw const supports_non_nestable_tasks,
                &raw const (*this).foreground_task_runner_,
            ) || !Sweeper_SweeperImpl_Start_Lambda::call(
                &raw const supports_non_nestable_tasks,
                &raw const (*this).low_priority_foreground_task_runner_,
            ) {
                shared_ptr::<TaskRunner, *mut TaskRunner>::reset(&raw mut (*this).foreground_task_runner_);
                shared_ptr::<TaskRunner, *mut TaskRunner>::reset(&raw mut (*this).low_priority_foreground_task_runner_);
            }
        }
        if ShouldDiscardMemory((*this).config_.free_memory_handling) {
            // The discarded counter will be recomputed.
            StatsCollector::ResetDiscardedMemory(HeapBase::stats_collector(RawHeap::heap((*this).heap_)));
        }
        PrepareForSweepVisitor::Run(
            &mut PrepareForSweepVisitor::new(
                RawHeap::heap((*this).heap_),
                &raw mut (*this).space_states_,
                &raw mut (*this).empty_normal_pages_,
                &raw mut (*this).empty_large_pages_,
                config.compactable_space_handling,
            ),
            (*this).heap_,
        );
        if config.sweeping_type >= heap_sweeping_type::kIncremental {
            Self::ScheduleLowPriorityIncrementalSweeping(this, __Cr_optional_15d95::<TimeDelta>::__Cr_new_0c043());
            Self::ScheduleIncrementalSweeping(
                this,
                __Cr_optional_15d95::<TimeDelta>::__Cr_new_T_389_124fd(
                    Self::kDelayWhileLowPrioritySweepingMakesProgress,
                ),
            );
        }
        if config.sweeping_type >= heap_sweeping_type::kIncrementalAndConcurrent {
            Self::ScheduleConcurrentSweeping(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweeperImpl_Start_Lambda {
    pub _empty: u8,
}

impl Sweeper_SweeperImpl_Start_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, runner: *const shared_ptr<TaskRunner, *mut TaskRunner>) -> bool {
        (*runner).__Cr_to_bool_const_8afed()
            && {
                let this_1 = (*runner).op_arrow() as *const TaskRunner;
                ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1)
            }
            && {
                let this_2 = (*runner).op_arrow() as *const TaskRunner;
                ((**(this_2 as *const *const TaskRunner_vtable)).NonNestableDelayedTasksEnabled)(this_2)
            }
    }
}

impl Sweeper_SweeperImpl {
    #[inline]
    pub unsafe fn SweepForTask(this: *mut Self, max_duration: TimeDelta) {
        // Before sweeping in a task, handle low priority sweeping cases. These are
        // no-ops if low priority sweeping is not running.
        if (*this).low_priority_task_ran_ {
            // Low priority task made progress. Reschedule with delay.
            Self::ScheduleIncrementalSweeping(
                this,
                __Cr_optional_15d95::<TimeDelta>::__Cr_new_T_389_124fd(
                    Self::kDelayWhileLowPrioritySweepingMakesProgress,
                ),
            );
            return;
        }
        // Low priority sweeping is not running or not being invoked on time.
        match Self::SweepInForegroundTaskImpl(this, max_duration, StatsCollector::kSweepInTask) {
            sweeper_sweeper_impl_sweep_result::kFullyDone => return,
            sweeper_sweeper_impl_sweep_result::kInProgress => {
                Self::ScheduleIncrementalSweeping(
                    this,
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_T_389_124fd(Self::kDelayForRegularPrioritySweeping),
                );
                return;
            }
            sweeper_sweeper_impl_sweep_result::kMainThreadDoneConcurrentInProgress => {
                // Throttle incremental sweeping while the concurrent Job is still
                // making progress.
                Self::ScheduleIncrementalSweeping(
                    this,
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_T_389_124fd(
                        Self::kDelayWhileConcurrentSweepingMakesProgress,
                    ),
                );
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SweepForLowPriorityTask(this: *mut Self, max_duration: TimeDelta) {
        (*this).low_priority_task_ran_ = true;
        match Self::SweepInForegroundTaskImpl(this, max_duration, StatsCollector::kSweepInLowPriorityTask) {
            sweeper_sweeper_impl_sweep_result::kFullyDone => return,
            sweeper_sweeper_impl_sweep_result::kInProgress => {
                // More work to do. Continue sweeping with low priority.
                Self::ScheduleLowPriorityIncrementalSweeping(this, __Cr_optional_15d95::<TimeDelta>::__Cr_new_0c043());
                return;
            }
            sweeper_sweeper_impl_sweep_result::kMainThreadDoneConcurrentInProgress => {
                Self::ScheduleLowPriorityIncrementalSweeping(
                    this,
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_T_389_124fd(
                        Self::kDelayWhileLowPrioritySweepingMakesProgress,
                    ),
                );
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SweepForLargeAllocation(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        // Bail out if there's no empty large pages that could be freed and be
        // reused for a large allocation.
        if ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(
            &raw const (*this).empty_large_pages_.swept_unfinalized_pages,
        ) && ThreadSafeStack::<*mut BasePage>::IsEmpty(&raw const (*this).empty_large_pages_.unswept_pages)
        {
            return false;
        }
        let _incremental_sweep_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            (*this).stats_collector_,
            StatsCollector::kIncrementalSweep,
        ));
        let _sweep_on_allocation_scope = rt::scoped(StatsCollector_InternalScope::<1, 0>::new(
            (*this).stats_collector_,
            StatsCollector::kSweepOnAllocation,
        ));
        rt::local!(sweeping_in_progress, Sweeper_SweeperImpl_MutatorThreadSweepingScope);
        Sweeper_SweeperImpl_MutatorThreadSweepingScope::ctor(sweeping_in_progress, this);
        let _sweeping_in_progress = rt::guard(sweeping_in_progress);
        let deadline = TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(max_duration);
        let mut finalizer = SweepFinalizer::new(
            (*this).platform_,
            (*this).stats_collector_,
            space,
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kDestroy,
        );
        // Check empty pages first. Try to just finalize a page without sweeping.
        // If there's a single page in there we will use it.
        if SweepFinalizer::FinalizeWithDeadlineAndSize(
            &raw mut finalizer,
            StatsCollector::kSweepFinalizeEmptyPages,
            &raw mut (*this).empty_large_pages_,
            deadline,
            size,
        ) {
            return true;
        }
        let mut sweeper = MutatorThreadSweeper::new(
            RawHeap::heap((*this).heap_),
            (*this).platform_,
            (*this).stats_collector_,
            space,
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kDestroy,
        );
        // Sweeping an empty page in case there's nothing with finalizers. If
        // there's a single page in there we will use it.
        if MutatorThreadSweeper::SweepWithDeadlineAndSize(
            &raw mut sweeper,
            StatsCollector::kSweepEmptyPages,
            &raw mut (*this).empty_large_pages_,
            deadline,
            size,
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn SweepForNormalAllocation(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        if (*this).unused_destroyed_normal_pages_ > 0 && NormalPageMemoryPool::pooled((*this).page_pool_) > 0 {
            (*this).unused_destroyed_normal_pages_ = (*this).unused_destroyed_normal_pages_.wrapping_sub(1);
            // Destroyed pages during sweeping in tasks are generally sitting in the
            // page pool and can be reused without increasing memory footprint.
            return false;
        }
        let space_state = SpaceStates::op_index(&raw mut (*this).space_states_, BaseSpace::index(space));
        // Bail out if there's no empty pages and no pages to be processed for the
        // specific space at this moment.
        if ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(
            &raw const (*this).empty_normal_pages_.swept_unfinalized_pages,
        ) && ThreadSafeStack::<*mut BasePage>::IsEmpty(&raw const (*this).empty_normal_pages_.unswept_pages)
            && ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(
                &raw const (*space_state).swept_unfinalized_pages,
            )
            && ThreadSafeStack::<*mut BasePage>::IsEmpty(&raw const (*space_state).unswept_pages)
        {
            return false;
        }
        let _incremental_sweep_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            (*this).stats_collector_,
            StatsCollector::kIncrementalSweep,
        ));
        let _sweep_on_allocation_scope = rt::scoped(StatsCollector_InternalScope::<1, 0>::new(
            (*this).stats_collector_,
            StatsCollector::kSweepOnAllocation,
        ));
        rt::local!(sweeping_in_progress, Sweeper_SweeperImpl_MutatorThreadSweepingScope);
        Sweeper_SweeperImpl_MutatorThreadSweepingScope::ctor(sweeping_in_progress, this);
        let _sweeping_in_progress = rt::guard(sweeping_in_progress);
        let deadline = TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(max_duration);
        let mut finalizer = SweepFinalizer::new(
            (*this).platform_,
            (*this).stats_collector_,
            space,
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kReturn,
        );
        // Check empty pages first. Try to just finalize a page without sweeping.
        // If there's a single page in there we will use it.
        if SweepFinalizer::FinalizeWithDeadlineAndSize(
            &raw mut finalizer,
            StatsCollector::kSweepFinalizeEmptyPages,
            &raw mut (*this).empty_normal_pages_,
            deadline,
            size,
        ) {
            return true;
        }
        let mut sweeper = MutatorThreadSweeper::new(
            RawHeap::heap((*this).heap_),
            (*this).platform_,
            (*this).stats_collector_,
            space,
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kReturn,
        );
        // Sweeping an empty page in case there's nothing with finalizers. If
        // there's a single page in there we will use it.
        if MutatorThreadSweeper::SweepWithDeadlineAndSize(
            &raw mut sweeper,
            StatsCollector::kSweepEmptyPages,
            &raw mut (*this).empty_normal_pages_,
            deadline,
            size,
        ) {
            return true;
        }
        // Process unfinalized non-empty pages as finalizing a page is generally
        // faster than sweeping.
        if SweepFinalizer::FinalizeWithDeadlineAndSize(
            &raw mut finalizer,
            StatsCollector::kSweepFinalizeSweptPages,
            space_state,
            deadline,
            size,
        ) {
            return true;
        }
        // Then, if no matching slot is found in the unfinalized pages, search the
        // unswept page. This also helps out the concurrent sweeper.
        if MutatorThreadSweeper::SweepWithDeadlineAndSize(
            &raw mut sweeper,
            StatsCollector::kSweepPages,
            space_state,
            deadline,
            size,
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn SweepForAllocationIfRunning(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        if !(*this).is_in_progress_ {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if (*this).is_sweeping_on_mutator_thread_ {
            return false;
        }
        if BaseSpace::is_large(space) {
            Self::SweepForLargeAllocation(this, space, size, max_duration)
        } else {
            Self::SweepForNormalAllocation(this, space, size, max_duration)
        }
    }

    #[inline]
    pub unsafe fn FinishIfRunning(this: *mut Self) -> bool {
        if !(*this).is_in_progress_ {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if (*this).is_sweeping_on_mutator_thread_ {
            return false;
        }
        {
            let mut stats_scope = optional_InternalScope_0_0::__Cr_new_5e35f();
            let _stats_scope = rt::guard(&raw mut stats_scope);
            if (*this).config_.sweeping_type != heap_sweeping_type::kAtomic {
                optional_InternalScope_0_0::emplace_StatsCollector_ptr_ref_ScopeId_0(
                    &raw mut stats_scope,
                    &raw const (*this).stats_collector_,
                    &mut StatsCollector::kIncrementalSweep,
                );
            }
            let _inner_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                (*this).stats_collector_,
                StatsCollector::kSweepFinish,
            ));
            if (*this).concurrent_sweeper_handle_.to_bool()
                && {
                    let this_1 = (*this).concurrent_sweeper_handle_.op_arrow();
                    ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
                }
                && {
                    let this_2 = (*this).concurrent_sweeper_handle_.op_arrow() as *const JobHandle;
                    ((**(this_2 as *const *const JobHandle_vtable)).UpdatePriorityEnabled)(this_2)
                }
            {
                let this_3 = (*this).concurrent_sweeper_handle_.op_arrow();
                ((**(this_3 as *const *const JobHandle_vtable)).UpdatePriority)(this_3, kBackgroundBoostedPriority);
            }
            Self::Finish(this);
        }
        Self::NotifyDone(this);
        true
    }

    #[inline]
    pub unsafe fn IsConcurrentSweepingDone(this: *const Self) -> bool {
        !(*this).concurrent_sweeper_handle_.to_bool()
            || !{
                let this_1 = (*this).concurrent_sweeper_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
            || !{
                let this_2 = (*this).concurrent_sweeper_handle_.op_arrow();
                ((**(this_2 as *const *const JobHandle_vtable)).IsActive)(this_2)
            }
    }

    #[inline]
    pub unsafe fn FinishIfOutOfWork(this: *mut Self) {
        if !(*this).is_in_progress_ || (*this).is_sweeping_on_mutator_thread_ {
            return;
        }
        // We only finish through this method if concurrent sweeping is enabled but
        // not running anymore. All other paths finish sweeping through incremental
        // steps.
        if !(*this).concurrent_sweeper_handle_.to_bool()
            || !{
                let this_1 = (*this).concurrent_sweeper_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
            || {
                let this_2 = (*this).concurrent_sweeper_handle_.op_arrow();
                ((**(this_2 as *const *const JobHandle_vtable)).IsActive)(this_2)
            }
        {
            return;
        }
        // At this point we know that the concurrent sweeping task has run
        // out-of-work: all pages are swept. The main thread still needs to finalize
        // swept pages.
        if any_of_a666(
            SpaceStates::begin(&raw mut (*this).space_states_),
            SpaceStates::end(&raw mut (*this).space_states_),
            Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda { _empty: 0 },
        ) {
            return;
        }
        if !ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(
            &raw const (*this).empty_normal_pages_.swept_unfinalized_pages,
        ) || !ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(
            &raw const (*this).empty_large_pages_.swept_unfinalized_pages,
        ) {
            return;
        }
        // All pages have also been finalized. Finalizing pages likely occurred on
        // allocation, in which sweeping is not finalized even though all work is
        // done.
        {
            let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                (*this).stats_collector_,
                StatsCollector::kSweepFinishIfOutOfWork,
            ));
            Self::FinalizeSweep(this);
        }
        Self::NotifyDone(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda {
    pub _empty: u8,
}

impl Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, state: *const SweepingState) -> bool {
        !ThreadSafeStack::<SweepingState_SweptPageState>::IsEmpty(&raw const (*state).swept_unfinalized_pages)
    }
}

impl Sweeper_SweeperImpl {
    #[inline]
    pub unsafe fn Finish(this: *mut Self) {
        rt::local!(sweeping_in_progress, Sweeper_SweeperImpl_MutatorThreadSweepingScope);
        Sweeper_SweeperImpl_MutatorThreadSweepingScope::ctor(sweeping_in_progress, this);
        let _sweeping_in_progress = rt::guard(sweeping_in_progress);
        // First, call finalizers on the mutator thread. This is just an
        // optimization as we need to call finalizers after sweeping as well. It
        // allows to spend the time in the concurrent sweeper for actual sweeping.
        let mut finalizer = SweepFinalizer::new(
            (*this).platform_,
            (*this).stats_collector_,
            *kSweepWithoutSpaceAssignment.p(),
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kDestroy,
        );
        SweepFinalizer::Finalize(&raw mut finalizer, &raw mut (*this).space_states_);
        SweepFinalizer::Finalize_SweepingState_ref(&raw mut finalizer, &raw mut (*this).empty_normal_pages_);
        SweepFinalizer::Finalize_SweepingState_ref(&raw mut finalizer, &raw mut (*this).empty_large_pages_);
        // Then, help out the concurrent thread.
        let mut sweeper = MutatorThreadSweeper::new(
            RawHeap::heap((*this).heap_),
            (*this).platform_,
            (*this).stats_collector_,
            *kSweepWithoutSpaceAssignment.p(),
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kDestroy,
        );
        MutatorThreadSweeper::Sweep(&raw mut sweeper, &raw mut (*this).space_states_);
        MutatorThreadSweeper::Sweep_SweepingState_ref(&raw mut sweeper, &raw mut (*this).empty_normal_pages_);
        MutatorThreadSweeper::Sweep_SweepingState_ref(&raw mut sweeper, &raw mut (*this).empty_large_pages_);
        // There's nothing left to sweep here for the main thread. The concurrent
        // sweeper may still sweep pages and create pages to be finalized after
        // joining the job.
        Self::FinalizeSweep(this);
    }

    #[inline]
    pub unsafe fn FinalizeSweep(this: *mut Self) {
        // Synchronize with the concurrent sweeper and call remaining finalizers.
        Self::SynchronizeAndFinalizeConcurrentAndIncrementalSweeping(this);
        // Clear space taken up by sweeper metadata.
        SpaceStates::__Cr_clear_16cfd(&raw mut (*this).space_states_);
        (*this).is_in_progress_ = false;
        (*this).notify_done_pending_ = true;
        (*this).unused_destroyed_normal_pages_ = 0;
    }

    #[inline]
    pub unsafe fn NotifyDone(this: *mut Self) {
        (*this).notify_done_pending_ = false;
        StatsCollector::NotifySweepingCompleted((*this).stats_collector_, (*this).config_.sweeping_type);
        if (*this).config_.free_memory_handling == free_memory_handling::kReleaseMemory {
            PageBackend::ReleasePooledPages(HeapBase::page_backend(RawHeap::heap((*this).heap_)));
        }
    }

    #[inline]
    pub unsafe fn WaitForConcurrentSweepingForTesting(this: *mut Self) {
        if (*this).concurrent_sweeper_handle_.to_bool() {
            let this_1 = (*this).concurrent_sweeper_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        }
    }

    #[inline]
    pub unsafe fn IsSweepingOnMutatorThread(this: *const Self) -> bool { (*this).is_sweeping_on_mutator_thread_ }

    #[inline]
    pub unsafe fn IsSweepingInProgress(this: *const Self) -> bool { (*this).is_in_progress_ }

    #[inline]
    pub unsafe fn PerformSweepOnMutatorThread(
        this: *mut Self,
        max_duration: TimeDelta,
        internal_scope_id: StatsCollector_ScopeId,
        sweeping_mode: MutatorThreadSweepingMode,
    ) -> bool {
        if !(*this).is_in_progress_ {
            return true;
        }
        rt::local!(sweeping_in_progress, Sweeper_SweeperImpl_MutatorThreadSweepingScope);
        Sweeper_SweeperImpl_MutatorThreadSweepingScope::ctor(sweeping_in_progress, this);
        let _sweeping_in_progress = rt::guard(sweeping_in_progress);
        {
            let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                (*this).stats_collector_,
                StatsCollector::kIncrementalSweep,
            ));
            let mut sweeper = MutatorThreadSweeper::new(
                RawHeap::heap((*this).heap_),
                (*this).platform_,
                (*this).stats_collector_,
                *kSweepWithoutSpaceAssignment.p(),
                &raw mut (*this).unused_destroyed_normal_pages_,
                (*this).config_.free_memory_handling,
                empty_page_handling::kDestroy,
            );
            {
                let _inner_stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new_ScopeId::<*const i8>(
                    (*this).stats_collector_,
                    internal_scope_id,
                    c"max_duration_ms".as_ptr(),
                    TimeDelta::InMillisecondsF(&raw const max_duration),
                    c"sweeping_mode".as_ptr(),
                    ToString(sweeping_mode),
                ));
                let deadline = TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(max_duration);
                if !MutatorThreadSweeper::FinalizeAndSweepWithDeadline(
                    &raw mut sweeper,
                    StatsCollector::kSweepFinalizeEmptyPages,
                    &raw mut (*this).empty_normal_pages_,
                    deadline,
                    sweeping_mode,
                ) {
                    return false;
                }
                for state in rt::each(
                    SpaceStates::begin(&raw mut (*this).space_states_).__i_,
                    SpaceStates::end(&raw mut (*this).space_states_).__i_,
                ) {
                    if !MutatorThreadSweeper::FinalizeAndSweepWithDeadline(
                        &raw mut sweeper,
                        StatsCollector::kSweepFinalizeSweptPages,
                        state,
                        deadline,
                        sweeping_mode,
                    ) {
                        return false;
                    }
                }
                if !MutatorThreadSweeper::FinalizeAndSweepWithDeadline(
                    &raw mut sweeper,
                    StatsCollector::kSweepFinalizeEmptyPages,
                    &raw mut (*this).empty_large_pages_,
                    deadline,
                    sweeping_mode,
                ) {
                    return false;
                }
                if sweeping_mode != mutator_thread_sweeping_mode::kAll {
                    return false;
                }
            }
            Self::FinalizeSweep(this);
        }
        Self::NotifyDone(this);
        true
    }

    #[inline]
    pub unsafe fn AddMutatorThreadSweepingObserver(
        this: *mut Self,
        observer: *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) {
        vector_064c::__Cr_push_back_T_7444b(&raw mut (*this).mutator_thread_sweeping_observers_, observer);
    }

    #[inline]
    pub unsafe fn RemoveMutatorThreadSweepingObserver(
        this: *mut Self,
        observer: *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) {
        let it = __Cr_find_T_T_T_232_a6d55::<Sweeper_SweepingOnMutatorThreadObserver>(
            vector_064c::begin(&raw mut (*this).mutator_thread_sweeping_observers_),
            vector_064c::end(&raw mut (*this).mutator_thread_sweeping_observers_),
            &raw const observer,
        );
        vector_064c::__Cr_erase_T_95407(
            &raw mut (*this).mutator_thread_sweeping_observers_,
            __wrap_iter::<*const *mut Sweeper_SweepingOnMutatorThreadObserver>::new_T_56(it),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweeperImpl_MutatorThreadSweepingScope {
    pub sweeper_: *mut Sweeper_SweeperImpl,
}

impl rt::Destroy for Sweeper_SweeperImpl_MutatorThreadSweepingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sweeper_SweeperImpl_MutatorThreadSweepingScope) {
        Sweeper_SweeperImpl_MutatorThreadSweepingScope::dtor(this)
    }
}

impl Sweeper_SweeperImpl_MutatorThreadSweepingScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, sweeper: *mut Sweeper_SweeperImpl) {
        (*this).sweeper_ = sweeper;
        (*(*this).sweeper_).is_sweeping_on_mutator_thread_ = true;
        for observer in rt::values(
            vector_064c::begin(&raw mut (*(*this).sweeper_).mutator_thread_sweeping_observers_).__i_,
            vector_064c::end(&raw mut (*(*this).sweeper_).mutator_thread_sweeping_observers_).__i_,
        ) {
            SweepingOnMutatorThreadForGlobalHandlesObserver::Start(
                observer as *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).sweeper_).is_sweeping_on_mutator_thread_ = false;
        for observer in rt::values(
            vector_064c::begin(&raw mut (*(*this).sweeper_).mutator_thread_sweeping_observers_).__i_,
            vector_064c::end(&raw mut (*(*this).sweeper_).mutator_thread_sweeping_observers_).__i_,
        ) {
            SweepingOnMutatorThreadForGlobalHandlesObserver::End(
                observer as *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweeperImpl_IncrementalSweepTask {
    pub base: Task,
    pub sweeper_: *mut Sweeper_SweeperImpl,
    /// TODO(chromium:1056170): Change to CancelableTask.
    pub handle_: SingleThreadedHandle,
    pub priority_: TaskPriority,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweeperImpl_IncrementalSweepTask_vtable {
    pub destroy: unsafe fn(*mut Sweeper_SweeperImpl_IncrementalSweepTask),
    pub delete: unsafe fn(*mut Sweeper_SweeperImpl_IncrementalSweepTask),
    pub Run: unsafe fn(*mut Sweeper_SweeperImpl_IncrementalSweepTask),
}

pub static Sweeper_SweeperImpl_IncrementalSweepTask_VTABLE: rt::Const<(
    rt::VTable<Sweeper_SweeperImpl_IncrementalSweepTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Sweeper_SweeperImpl_IncrementalSweepTask_vtable {
        destroy: Sweeper_SweeperImpl_IncrementalSweepTask::dtor,
        delete: |p0| unsafe {
            Sweeper_SweeperImpl_IncrementalSweepTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Sweeper_SweeperImpl_IncrementalSweepTask::Run,
    },
},));

impl Sweeper_SweeperImpl_IncrementalSweepTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SingleThreadedHandle::dtor(&raw mut (*this).handle_);
        Task::dtor(this as *mut Task);
    }

    pub const kMaxSweepDuration: TimeDelta = TimeDelta { delta_: 5000 };

    #[inline]
    pub unsafe fn new(sweeper: *mut Sweeper_SweeperImpl, priority: TaskPriority) -> Self {
        let mut this = Self {
            base: Task::new(),
            sweeper_: sweeper,
            handle_: SingleThreadedHandle::new_NonEmptyTag(SingleThreadedHandle_NonEmptyTag { _empty: 0 }),
            priority_: priority,
        };
        this.base.vptr = &raw const Sweeper_SweeperImpl_IncrementalSweepTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Post(
        sweeper: *mut Sweeper_SweeperImpl,
        runner: *const shared_ptr<TaskRunner, *mut TaskRunner>,
        priority: TaskPriority,
        mut delay: __Cr_optional_15d95<TimeDelta>,
    ) -> SingleThreadedHandle {
        let mut task = make_unique_T_712::<Self>(Self::new(sweeper, priority));
        let _task = rt::guard(&raw mut task);
        let mut handle = SingleThreadedHandle::new_SingleThreadedHandle_ref((*task.op_arrow()).handle_);
        let _handle = rt::guard(&raw mut handle);
        if delay.base.base.base.base.base.__Cr_has_value_const_bef97() {
            TaskRunner::PostNonNestableDelayedTask(
                (*runner).op_arrow(),
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<Self>(&raw mut task),
                TimeDelta::InSecondsF(__Cr_optional_15d95::<TimeDelta>::__Cr_op_arrow_020a9(&raw mut delay)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dfca3.p() }),
            );
        } else {
            TaskRunner::PostNonNestableTask(
                (*runner).op_arrow(),
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<Self>(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bbc3b.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        if (*this).handle_.IsCanceled() {
            return;
        }
        match (*this).priority_ {
            kForegroundRegularPriority => {
                Sweeper_SweeperImpl::SweepForTask((*this).sweeper_, Self::kMaxSweepDuration);
            }
            kForegroundLowPriority => {
                Sweeper_SweeperImpl::SweepForLowPriorityTask((*this).sweeper_, Self::kMaxSweepDuration);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

pub type Sweeper_SweeperImpl_SweepResult = i32;
pub mod sweeper_sweeper_impl_sweep_result {
    /// Sweeping is fully done.
    pub const kFullyDone: i32 = 0;
    /// Sweeping is still in progress.
    pub const kInProgress: i32 = 1;
    /// Sweeping on the main thread is done but concurrent sweepers are still
    /// making progress. This may be temporary.
    pub const kMainThreadDoneConcurrentInProgress: i32 = 2;
}

impl Sweeper_SweeperImpl {
    pub const kDelayWhileLowPrioritySweepingMakesProgress: TimeDelta = TimeDelta { delta_: 100000 };

    pub const kDelayWhileConcurrentSweepingMakesProgress: TimeDelta = TimeDelta { delta_: 5000 };

    /// We use a small delay here to allow lower priority tasks to interrupt
    /// sweeping and take over.
    pub const kDelayForRegularPrioritySweeping: TimeDelta = TimeDelta { delta_: 1000 };

    #[inline]
    pub unsafe fn SweepInForegroundTaskImpl(
        this: *mut Self,
        mut max_duration: TimeDelta,
        scope: StatsCollector_ScopeId,
    ) -> Sweeper_SweeperImpl_SweepResult {
        // First round of sweeping.
        let mut concurrent_sweep_complete = Self::IsConcurrentSweepingDone(this);
        let start = TimeTicks::Now();
        let mut main_thread_sweep_complete = Self::PerformSweepOnMutatorThread(
            this,
            max_duration,
            scope,
            if concurrent_sweep_complete {
                mutator_thread_sweeping_mode::kAll
            } else {
                mutator_thread_sweeping_mode::kOnlyFinalizers
            },
        );
        if main_thread_sweep_complete && !concurrent_sweep_complete && Self::IsConcurrentSweepingDone(this) {
            // Concurrent sweeping finished while processing the first round. Use the
            // left over time for a second round to avoid scheduling another task.
            TimeDelta::op_sub_assign(&raw mut max_duration, TimeTicks::Now().base.op_sub_TimeTicks(start));
            if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                max_duration.op_cmp(TimeDelta::FromMilliseconds(0)),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                concurrent_sweep_complete = true;
                main_thread_sweep_complete =
                    Self::PerformSweepOnMutatorThread(this, max_duration, scope, mutator_thread_sweeping_mode::kAll);
            }
        }
        if main_thread_sweep_complete {
            if !concurrent_sweep_complete {
                return sweeper_sweeper_impl_sweep_result::kMainThreadDoneConcurrentInProgress;
            } else {
                rt::check!(!(*this).is_in_progress_, V8_Fatal, c"!is_in_progress_");
                return sweeper_sweeper_impl_sweep_result::kFullyDone;
            }
        }
        sweeper_sweeper_impl_sweep_result::kInProgress
    }

    #[inline]
    pub unsafe fn ScheduleIncrementalSweeping(this: *mut Self, delay: __Cr_optional_15d95<TimeDelta>) {
        if !(*this).foreground_task_runner_.__Cr_to_bool_const_8afed() {
            return;
        }
        (*this).low_priority_task_ran_ = false;
        SingleThreadedHandle::CancelIfNonEmpty(&raw mut (*this).incremental_sweeper_handle_);
        SingleThreadedHandle::op_assign(
            &raw mut (*this).incremental_sweeper_handle_,
            &mut rt::scoped(Sweeper_SweeperImpl_IncrementalSweepTask::Post(
                this,
                &raw const (*this).foreground_task_runner_,
                kForegroundRegularPriority,
                delay,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn ScheduleLowPriorityIncrementalSweeping(this: *mut Self, delay: __Cr_optional_15d95<TimeDelta>) {
        if !(*this).low_priority_foreground_task_runner_.__Cr_to_bool_const_8afed() {
            return;
        }
        SingleThreadedHandle::CancelIfNonEmpty(&raw mut (*this).incremental_sweeper_low_priority_handle_);
        SingleThreadedHandle::op_assign(
            &raw mut (*this).incremental_sweeper_low_priority_handle_,
            &mut rt::scoped(Sweeper_SweeperImpl_IncrementalSweepTask::Post(
                this,
                &raw const (*this).low_priority_foreground_task_runner_,
                kForegroundLowPriority,
                delay,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn ScheduleConcurrentSweeping(this: *mut Self) {
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).concurrent_sweeper_handle_,
            &mut rt::scoped(((**((*this).platform_ as *const *const Platform_vtable)).PostJob)(
                (*this).platform_,
                kBackgroundRegularPriority,
                rt::same_bytes(__Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ConcurrentSweepTask>(
                    &mut rt::scoped(make_unique_T_712::<ConcurrentSweepTask>(ConcurrentSweepTask::new(
                        (*this).platform_,
                        RawHeap::heap((*this).heap_),
                        &raw mut (*this).space_states_,
                        &raw mut (*this).empty_normal_pages_,
                        &raw mut (*this).empty_large_pages_,
                        (*this).config_.free_memory_handling,
                    )))
                    .0,
                )),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn CancelAllSweepingTasks(this: *mut Self) {
        if (*this).incremental_sweeper_handle_.to_bool() {
            SingleThreadedHandle::Cancel(&raw mut (*this).incremental_sweeper_handle_);
        }
        if (*this).incremental_sweeper_low_priority_handle_.to_bool() {
            SingleThreadedHandle::Cancel(&raw mut (*this).incremental_sweeper_low_priority_handle_);
        }
        if (*this).concurrent_sweeper_handle_.to_bool() && {
            let this_1 = (*this).concurrent_sweeper_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        } {
            let this_2 = (*this).concurrent_sweeper_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Cancel)(this_2);
        }
    }

    #[inline]
    pub unsafe fn SynchronizeAndFinalizeConcurrentAndIncrementalSweeping(this: *mut Self) {
        // The precondition for this call is that actual sweeping is done. So all
        // that's left is potentially invoking finalizers.

        Self::CancelAllSweepingTasks(this);
        let mut finalizer = SweepFinalizer::new(
            (*this).platform_,
            (*this).stats_collector_,
            *kSweepWithoutSpaceAssignment.p(),
            &raw mut (*this).unused_destroyed_normal_pages_,
            (*this).config_.free_memory_handling,
            empty_page_handling::kDestroy,
        );
        SweepFinalizer::Finalize(&raw mut finalizer, &raw mut (*this).space_states_);
        SweepFinalizer::Finalize_SweepingState_ref(&raw mut finalizer, &raw mut (*this).empty_normal_pages_);
        SweepFinalizer::Finalize_SweepingState_ref(&raw mut finalizer, &raw mut (*this).empty_large_pages_);
    }
}

impl Sweeper {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap_ = heap;
        (*this).impl_ = make_unique_SweeperImpl_0(heap);
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_SweeperImpl::__Cr_dtor_e1256(&raw mut (*this).impl_); }

    /// Starts sweeping. Assumes that the heap holds no linear allocation buffers.
    /// Will not finish sweeping in case SweepingConfig::sweeping_type is
    /// SweepingType::kAtomic but rely on the caller to finish sweeping
    /// immediately.
    pub unsafe fn Start(this: *mut Self, config: SweepingConfig) {
        Sweeper_SweeperImpl::Start((*this).impl_.op_arrow(), config);
    }

    /// Returns true when sweeping was finished and false if it was not running or
    /// couldn't be finished due to being a recursive sweep call.
    pub unsafe fn FinishIfRunning(this: *mut Self) -> bool {
        Sweeper_SweeperImpl::FinishIfRunning((*this).impl_.op_arrow())
    }

    pub unsafe fn FinishIfOutOfWork(this: *mut Self) {
        Sweeper_SweeperImpl::FinishIfOutOfWork((*this).impl_.op_arrow());
    }

    pub unsafe fn WaitForConcurrentSweepingForTesting(this: *mut Self) {
        Sweeper_SweeperImpl::WaitForConcurrentSweepingForTesting((*this).impl_.op_arrow());
    }

    /// SweepForAllocationIfRunning sweeps the given `space` until a slot that can
    /// fit an allocation of `min_wanted_size` bytes is found. Returns true if a
    /// slot was found. Aborts after `max_duration`.
    pub unsafe fn SweepForAllocationIfRunning(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        Sweeper_SweeperImpl::SweepForAllocationIfRunning((*this).impl_.op_arrow(), space, size, max_duration)
    }

    pub unsafe fn IsSweepingOnMutatorThread(this: *const Self) -> bool {
        Sweeper_SweeperImpl::IsSweepingOnMutatorThread((*this).impl_.op_arrow())
    }

    pub unsafe fn IsSweepingInProgress(this: *const Self) -> bool {
        Sweeper_SweeperImpl::IsSweepingInProgress((*this).impl_.op_arrow())
    }

    /// Assist with sweeping. Returns true if sweeping is done.
    pub unsafe fn PerformSweepOnMutatorThread(
        this: *mut Self,
        max_duration: TimeDelta,
        scope_id: StatsCollector_ScopeId,
    ) -> bool {
        Sweeper_SweeperImpl::PerformSweepOnMutatorThread(
            (*this).impl_.op_arrow(),
            max_duration,
            scope_id,
            mutator_thread_sweeping_mode::kAll,
        )
    }
}

impl Sweeper_SweepingOnMutatorThreadObserver {
    pub unsafe fn ctor(this: *mut Self, sweeper: *mut Sweeper) {
        (*this).vptr = &raw const Sweeper_SweepingOnMutatorThreadObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).sweeper_ = sweeper;
        Sweeper_SweeperImpl::AddMutatorThreadSweepingObserver((*(*this).sweeper_).impl_.op_arrow(), this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Sweeper_SweepingOnMutatorThreadObserver_VTABLE.0.0.slots as *const rt::Table;
        Sweeper_SweeperImpl::RemoveMutatorThreadSweepingObserver((*(*this).sweeper_).impl_.op_arrow(), this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper {
    pub heap_: *mut HeapBase,
    pub impl_: unique_ptr_SweeperImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweepingOnMutatorThreadObserver_vtable {
    pub destroy: unsafe fn(*mut Sweeper_SweepingOnMutatorThreadObserver),
    pub delete: unsafe fn(*mut Sweeper_SweepingOnMutatorThreadObserver),
    pub Start: unsafe fn(*mut Sweeper_SweepingOnMutatorThreadObserver),
    pub End: unsafe fn(*mut Sweeper_SweepingOnMutatorThreadObserver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper_SweepingOnMutatorThreadObserver {
    pub vptr: *const rt::Table,
    pub sweeper_: *mut Sweeper,
}

pub static Sweeper_SweepingOnMutatorThreadObserver_VTABLE: rt::Const<(
    rt::VTable<Sweeper_SweepingOnMutatorThreadObserver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Sweeper_SweepingOnMutatorThreadObserver_vtable {
        destroy: Sweeper_SweepingOnMutatorThreadObserver::dtor,
        delete: |p0| unsafe {
            Sweeper_SweepingOnMutatorThreadObserver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Start: |p0| rt::pure_virtual(),
        End: |p0| rt::pure_virtual(),
    },
},));

impl Sweeper {
    #[inline]
    pub unsafe fn CanDiscardMemory() -> bool { CheckMemoryIsInaccessibleIsNoop() }
}
