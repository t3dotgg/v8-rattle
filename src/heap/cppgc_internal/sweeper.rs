// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/sweeper.cc, src/heap/cppgc-internal/sweeper.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder;
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::internal::member_storage::CageBaseGlobal;
use crate::include::cppgc::platform::{Platform, PlatformVtable};
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandle, JobHandleVtable, JobTask, PageAllocator, PageAllocatorVtable, Task,
    TaskPriority, TaskRunner, TaskRunnerVtable,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, any_of_3, find_ptr___wrap_iter_2, sort_with_comp};
use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_RELAXED, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, lt_strong_ordering_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrConcurrentSweepTask, UniquePtrFreeHandlerBase, UniquePtrIncrementalSweepTask, UniquePtrJobHandle,
    UniquePtrJobTask, UniquePtrSweeperImpl, UniquePtrTask, allocator, make_unique, make_unique_4, shared_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalInternalScope, OptionalMoveBaseSweptPageState, optional, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_68_VALUE, SOURCE_LOCATION_IMPL_835_VALUE, source_location};
use crate::lib::vector::{
    VectorBasePage, VectorFreeListBlock, VectorSweepingOnMutatorThreadObserver, VectorSweepingState,
    VectorSweptPageState, vector,
};
use crate::src::base::logging::{check, check_eq_4, check_implies, check_not_null, unreachable, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::Construct_3;
use crate::src::copies::lib::algorithm::find_if_base_page;
use crate::src::heap::collection_barrier;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::{AccessMode, FREE_LIST_ENTRY_SIZE};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, StickyBits, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::heap_config::{CompactableSpaceHandling, FreeMemoryHandling, SweepingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_statistics_collector::{VisitLargePageSpace, VisitNormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::memory::{check_memory_is_inaccessible_is_noop, set_memory_inaccessible};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::{NormalPageMemoryPool, PageBackend};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, ScopeContext, StatsCollector, StatsCollectorInternalScope, StatsCollectorInternalScopeEnabled,
    StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};
use crate::src::heap::cppgc_js::cpp_heap::SweepingOnMutatorThreadForGlobalHandlesObserver;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper {
    pub heap: *mut HeapBase,
    pub impl_: UniquePtrSweeperImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadObserver {
    pub vptr: *const rt::Table,
    pub sweeper: *mut Sweeper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadObserverVtable {
    pub destroy: unsafe fn(*mut SweepingOnMutatorThreadObserver),
    pub delete: unsafe fn(*mut SweepingOnMutatorThreadObserver),
    pub start: unsafe fn(*mut SweepingOnMutatorThreadObserver),
    pub end: unsafe fn(*mut SweepingOnMutatorThreadObserver),
}

pub static SWEEPING_ON_MUTATOR_THREAD_OBSERVER_VTABLE: rt::Const<(rt::VTable<SweepingOnMutatorThreadObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SweepingOnMutatorThreadObserverVtable {
            destroy: SweepingOnMutatorThreadObserver::destroy,
            delete: |p0| unsafe {
                SweepingOnMutatorThreadObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            start: |p0| rt::pure_virtual(),
            end: |p0| rt::pure_virtual(),
        },
    },));

impl Sweeper {
    #[inline]
    pub unsafe fn can_discard_memory() -> bool { check_memory_is_inaccessible_is_noop() }
}

pub const BACKGROUND_BOOSTED_PRIORITY: TaskPriority = TaskPriority::UserBlocking;

pub const BACKGROUND_REGULAR_PRIORITY: TaskPriority = TaskPriority::UserVisible;

pub const FOREGROUND_REGULAR_PRIORITY: TaskPriority = TaskPriority::UserBlocking;

pub const FOREGROUND_LOW_PRIORITY: TaskPriority = TaskPriority::UserVisible;

/// Returns true if memory discarding is requested and build config allows it.
#[inline]
pub unsafe fn should_discard_memory(free_memory_handling: FreeMemoryHandling) -> bool {
    Sweeper::can_discard_memory() && matches!(free_memory_handling, FreeMemoryHandling::ReleaseMemory)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlineChecker {
    pub end: TimeTicks,
    pub count: usize,
}

impl DeadlineChecker {
    #[inline]
    pub unsafe fn new(end: TimeTicks) -> Self { Self { end, count: 0 } }

    #[inline]
    pub unsafe fn check(this: *mut Self) -> bool {
        (*this).count = (*this).count.wrapping_add(1);
        (*this).count % Self::INTERVAL == 0
            && lt_strong_ordering_2((*this).end.base.cmp(TimeTicks::now().base), CmpUnspecifiedParam { _empty: 0 })
    }

    pub const INTERVAL: usize = 4;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MutatorThreadSweepingMode {
    OnlyFinalizers,
    All,
}

#[inline]
pub unsafe fn to_string(sweeping_mode: MutatorThreadSweepingMode) -> *const i8 {
    match sweeping_mode {
        MutatorThreadSweepingMode::All => c"all".as_ptr(),
        MutatorThreadSweepingMode::OnlyFinalizers => c"only-finalizers".as_ptr(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeHandlerBase {
    pub vptr: *const rt::Table,
}

impl FreeHandlerBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const FREE_HANDLER_BASE_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeHandlerBaseVtable {
    pub destroy: unsafe fn(*mut FreeHandlerBase),
    pub delete: unsafe fn(*mut FreeHandlerBase),
    pub free_free_list: unsafe fn(*mut FreeHandlerBase, *mut VectorFreeListBlock),
}

pub static FREE_HANDLER_BASE_VTABLE: rt::Const<(rt::VTable<FreeHandlerBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FreeHandlerBaseVtable {
        destroy: FreeHandlerBase::destroy,
        delete: |p0| unsafe {
            FreeHandlerBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        free_free_list: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardingFreeHandler {
    pub base: FreeHandlerBase,
    pub page_allocator: *mut PageAllocator,
    pub free_list: *mut FreeList,
    pub page: *mut BasePage,
}

impl DiscardingFreeHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FreeHandlerBase::destroy(this as *mut FreeHandlerBase); }

    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, free_list: *mut FreeList, page: *mut BasePage) -> Self {
        let mut this = Self { base: FreeHandlerBase::new(), page_allocator, free_list, page };
        this.base.vptr = &raw const DISCARDING_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, block: FreeListBlock) {
        let unused_range = FreeList::add_returning_unused_bounds((*this).free_list, block);
        let aligned_begin_unused = round_up_usize(
            unused_range.first as usize,
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).commit_page_size)((*this).page_allocator)
                as isize,
        );
        let aligned_end_unused = round_down_usize(
            unused_range.second as usize,
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).commit_page_size)((*this).page_allocator)
                as isize,
        );
        if aligned_begin_unused < aligned_end_unused {
            let discarded_size = aligned_end_unused.wrapping_sub(aligned_begin_unused);
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
                (*this).page_allocator,
                aligned_begin_unused as *mut rt::c_void,
                aligned_end_unused.wrapping_sub(aligned_begin_unused),
            );
            BasePage::increment_discarded_memory((*this).page, discarded_size);
            StatsCollector::increment_discarded_memory(
                HeapBase::stats_collector(RawHeap::heap(BaseSpace::raw_heap(BasePage::space((*this).page)))),
                discarded_size,
            );
        }
    }

    #[inline]
    pub unsafe fn free_free_list(this: *mut Self, unfinalized_free_list: *mut VectorFreeListBlock) {
        for entry in rt::values(
            VectorFreeListBlock::begin(unfinalized_free_list).__i,
            VectorFreeListBlock::end(unfinalized_free_list).__i,
        ) {
            Self::free(this, entry);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardingFreeHandlerVtable {
    pub destroy: unsafe fn(*mut DiscardingFreeHandler),
    pub delete: unsafe fn(*mut DiscardingFreeHandler),
    pub free_free_list: unsafe fn(*mut DiscardingFreeHandler, *mut VectorFreeListBlock),
}

pub static DISCARDING_FREE_HANDLER_VTABLE: rt::Const<(rt::VTable<DiscardingFreeHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardingFreeHandlerVtable {
            destroy: DiscardingFreeHandler::destroy,
            delete: |p0| unsafe {
                DiscardingFreeHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            free_free_list: DiscardingFreeHandler::free_free_list,
        },
    },));

pub trait Free: Sized {
    unsafe fn free(this: *mut Self, block: FreeListBlock);
}

impl Free for DiscardingFreeHandler {
    #[inline(always)]
    unsafe fn free(this: *mut Self, block: FreeListBlock) { DiscardingFreeHandler::free(this, block) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularFreeHandler {
    pub base: FreeHandlerBase,
    pub free_list: *mut FreeList,
}

impl RegularFreeHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FreeHandlerBase::destroy(this as *mut FreeHandlerBase); }

    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, free_list: *mut FreeList, page: *mut BasePage) -> Self {
        let mut this = Self { base: FreeHandlerBase::new(), free_list };
        this.base.vptr = &raw const REGULAR_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, block: FreeListBlock) { FreeList::add((*this).free_list, block); }

    #[inline]
    pub unsafe fn free_free_list(this: *mut Self, unfinalized_free_list: *mut VectorFreeListBlock) {
        for entry in rt::values(
            VectorFreeListBlock::begin(unfinalized_free_list).__i,
            VectorFreeListBlock::end(unfinalized_free_list).__i,
        ) {
            Self::free(this, entry);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularFreeHandlerVtable {
    pub destroy: unsafe fn(*mut RegularFreeHandler),
    pub delete: unsafe fn(*mut RegularFreeHandler),
    pub free_free_list: unsafe fn(*mut RegularFreeHandler, *mut VectorFreeListBlock),
}

pub static REGULAR_FREE_HANDLER_VTABLE: rt::Const<(rt::VTable<RegularFreeHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegularFreeHandlerVtable {
            destroy: RegularFreeHandler::destroy,
            delete: |p0| unsafe {
                RegularFreeHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            free_free_list: RegularFreeHandler::free_free_list,
        },
    },));

impl Free for RegularFreeHandler {
    #[inline(always)]
    unsafe fn free(this: *mut Self, block: FreeListBlock) { RegularFreeHandler::free(this, block) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeStack<T> {
    pub mutex: Mutex,
    pub vector: vector<T, allocator<T>>,
    pub is_empty: atomic<bool, AtomicBaseBool>,
}

impl ThreadSafeStack<SweptPageState> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorSweptPageState::destroy_2(&raw mut (*this).vector);
        Mutex::destroy(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, t: *mut SweptPageState) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorSweptPageState::push_back_move_move_3(&raw mut (*this).vector, t);
        AtomicBaseBool::store(&raw mut (*this).is_empty.base, false, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn pop(ret: *mut optional_2<SweptPageState, OptionalMoveBaseSweptPageState>, this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if VectorSweptPageState::empty(&raw const (*this).vector) {
            AtomicBaseBool::store(&raw mut (*this).is_empty.base, true, MEMORY_ORDER_RELAXED);
            optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::construct_from_nullopt_t(ret, NULLOPT);
            return;
        }
        rt::object!(top = SweptPageState::construct_move(VectorSweptPageState::back(&raw mut (*this).vector)));
        VectorSweptPageState::pop_back_2(&raw mut (*this).vector);
        // std::move is redundant but is needed to avoid the bug in gcc-7.
        optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::construct_from_v(ret, top);
    }
}

impl ThreadSafeStack<*mut BasePage> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorBasePage::destroy(&raw mut (*this).vector);
        Mutex::destroy(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, t: *mut BasePage) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorBasePage::push_back_move_move(&raw mut (*this).vector, t);
        AtomicBaseBool::store(&raw mut (*this).is_empty.base, false, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) -> optional<*mut BasePage> {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if VectorBasePage::empty(&raw const (*this).vector) {
            AtomicBaseBool::store(&raw mut (*this).is_empty.base, true, MEMORY_ORDER_RELAXED);
            return optional::from_nullopt_t_nullopt_t_3(NULLOPT);
        }
        let top = *VectorBasePage::back(&raw mut (*this).vector);
        VectorBasePage::pop_back(&raw mut (*this).vector);
        // std::move is redundant but is needed to avoid the bug in gcc-7.
        optional::from_v(top)
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        begin: __wrap_iter<*mut *mut BasePage>,
        end: __wrap_iter<*mut *mut BasePage>,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorBasePage::insert_with_last(
            &raw mut (*this).vector,
            __wrap_iter::<*const *mut BasePage>::from_ptr(VectorBasePage::end(&raw mut (*this).vector)),
            begin,
            end,
        );
        AtomicBaseBool::store(&raw mut (*this).is_empty.base, false, MEMORY_ORDER_RELAXED);
    }
}

impl<T: Copy> ThreadSafeStack<T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).vector = vector::<T, allocator<T>>::new();
        (*this).is_empty = atomic::<bool, AtomicBaseBool>::from_d(true);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).is_empty.base, MEMORY_ORDER_RELAXED)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingState {
    pub unswept_pages: ThreadSafeStack<*mut BasePage>,
    pub swept_unfinalized_pages: ThreadSafeStack<SweptPageState>,
}

impl SweepingState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadSafeStack::<*mut BasePage>::construct(&raw mut (*this).unswept_pages);
        ThreadSafeStack::<SweptPageState>::construct(&raw mut (*this).swept_unfinalized_pages);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ThreadSafeStack::<SweptPageState>::destroy(&raw mut (*this).swept_unfinalized_pages);
        ThreadSafeStack::<*mut BasePage>::destroy(&raw mut (*this).unswept_pages);
    }
}

impl Construct_3 for SweepingState {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SweepingState::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for SweepingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SweepingState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweptPageState {
    pub page: *mut BasePage,
    /// The list of unfinalized objects may be extremely big. To save on space,
    /// if cage is enabled, the list of unfinalized objects is stored inlined in
    /// HeapObjectHeader.
    pub unfinalized_objects_head: *mut HeapObjectHeader,
    pub cached_free_list: FreeList,
    pub unfinalized_free_list: VectorFreeListBlock,
    pub is_empty: bool,
    pub largest_new_free_list_entry: usize,
}

impl rt::Destroy for SweptPageState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SweptPageState) { SweptPageState::destroy(this) }
}

impl SweptPageState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).page = std::ptr::null_mut::<BasePage>();
        (*this).unfinalized_objects_head = std::ptr::null_mut::<HeapObjectHeader>();
        FreeList::construct(&raw mut (*this).cached_free_list);
        (*this).unfinalized_free_list = VectorFreeListBlock::new();
        (*this).is_empty = false;
        (*this).largest_new_free_list_entry = 0;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).page = (*p1).page;
        (*this).unfinalized_objects_head = (*p1).unfinalized_objects_head;
        FreeList::construct_move(&raw mut (*this).cached_free_list, &raw mut (*p1).cached_free_list);
        (*this).unfinalized_free_list = VectorFreeListBlock::new_move(&raw mut (*p1).unfinalized_free_list);
        (*this).is_empty = (*p1).is_empty;
        (*this).largest_new_free_list_entry = (*p1).largest_new_free_list_entry;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorFreeListBlock::destroy(&raw mut (*this).unfinalized_free_list); }
}

impl ConstructCopy<*mut SweptPageState, 0, (), (), (), (), (), (), (), (), (), (), 0> for SweptPageState {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SweptPageState::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SweptPageState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SweptPageState::destroy(this) }
}

pub unsafe fn sticky_unmark(header: *mut HeapObjectHeader, sticky_bits: StickyBits) {
    // Young generation in Oilpan uses sticky mark bits.
    if matches!(sticky_bits, StickyBits::Disabled) {
        HeapObjectHeader::unmark::<{ AccessMode::Atomic as u8 }>(header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderBase {
    pub result: InlinedFinalizationBuilderBaseResultType,
}

impl InlinedFinalizationBuilderBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InlinedFinalizationBuilderBaseResultType::construct(&raw mut (*this).result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderBaseResultType {
    pub is_empty: bool,
    pub largest_new_free_list_entry: usize,
    pub free_list: FreeList,
}

impl InlinedFinalizationBuilderBaseResultType {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).is_empty = false;
        (*this).largest_new_free_list_entry = 0;
        FreeList::construct(&raw mut (*this).free_list);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).is_empty = (*p1).is_empty;
        (*this).largest_new_free_list_entry = (*p1).largest_new_free_list_entry;
        FreeList::construct_move(&raw mut (*this).free_list, &raw mut (*p1).free_list);
    }
}

/// Builder that finalizes objects and defers freelist merging until sweeping is
/// done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderVtable<FreeHandler> {
    pub base_free_handler: FreeHandler,
    pub base_inlined_finalization_builder_base: InlinedFinalizationBuilderBase,
}

impl InlinedFinalizationBuilderVtable<DiscardingFreeHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiscardingFreeHandler::destroy(this as *mut DiscardingFreeHandler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        InlinedFinalizationBuilderBase::construct(&raw mut (*this).base_inlined_finalization_builder_base);
        (*this).base_free_handler.base.vptr =
            &raw const INLINED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut DiscardingFreeHandler) = DiscardingFreeHandler::new(
            page_allocator,
            &raw mut (*this).base_inlined_finalization_builder_base.result.free_list,
            page,
        );
        (*this).base_free_handler.base.vptr =
            &raw const INLINED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl InlinedFinalizationBuilderVtable<RegularFreeHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegularFreeHandler::destroy(this as *mut RegularFreeHandler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        InlinedFinalizationBuilderBase::construct(&raw mut (*this).base_inlined_finalization_builder_base);
        (*this).base_free_handler.base.vptr =
            &raw const INLINED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut RegularFreeHandler) = RegularFreeHandler::new(
            page_allocator,
            &raw mut (*this).base_inlined_finalization_builder_base.result.free_list,
            page,
        );
        (*this).base_free_handler.base.vptr =
            &raw const INLINED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl<FreeHandler: Copy> InlinedFinalizationBuilderVtable<FreeHandler> {
    #[inline]
    pub unsafe fn add_finalizer(this: *mut Self, header: *mut HeapObjectHeader, size: usize) {
        HeapObjectHeader::finalize(header);
        set_memory_inaccessible(header as *mut rt::c_void, size);
    }

    #[inline]
    pub unsafe fn add_free_list_entry(this: *mut Self, start: *mut u8, size: usize)
    where
        FreeHandler: Free,
    {
        <FreeHandler as Free>::free(
            this as *mut FreeHandler,
            FreeListBlock { address: start as *mut rt::c_void, size },
        );
        (*this).base_inlined_finalization_builder_base.result.largest_new_free_list_entry =
            (*this).base_inlined_finalization_builder_base.result.largest_new_free_list_entry.max(size);
    }

    #[inline]
    pub unsafe fn get_result(this: *mut Self, is_empty: bool) -> *mut InlinedFinalizationBuilderBaseResultType {
        (*this).base_inlined_finalization_builder_base.result.is_empty = is_empty;
        &raw mut (*this).base_inlined_finalization_builder_base.result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderVtable_2<FreeHandler> {
    pub destroy: unsafe fn(*mut InlinedFinalizationBuilderVtable<FreeHandler>),
    pub delete: unsafe fn(*mut InlinedFinalizationBuilderVtable<FreeHandler>),
    pub free_free_list: unsafe fn(*mut InlinedFinalizationBuilderVtable<FreeHandler>, *mut VectorFreeListBlock),
}

pub static INLINED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<InlinedFinalizationBuilderVtable_2<DiscardingFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InlinedFinalizationBuilderVtable_2::<DiscardingFreeHandler> {
        destroy: InlinedFinalizationBuilderVtable::<DiscardingFreeHandler>::destroy,
        delete: |p0| unsafe {
            InlinedFinalizationBuilderVtable::<DiscardingFreeHandler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        free_free_list: |p0, p1| unsafe { DiscardingFreeHandler::free_free_list(p0 as *mut DiscardingFreeHandler, p1) },
    },
},));

pub static INLINED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<InlinedFinalizationBuilderVtable_2<RegularFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InlinedFinalizationBuilderVtable_2::<RegularFreeHandler> {
        destroy: InlinedFinalizationBuilderVtable::<RegularFreeHandler>::destroy,
        delete: |p0| unsafe {
            InlinedFinalizationBuilderVtable::<RegularFreeHandler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        free_free_list: |p0, p1| unsafe { RegularFreeHandler::free_free_list(p0 as *mut RegularFreeHandler, p1) },
    },
},));

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator);
}

impl Construct for InlinedFinalizationBuilderVtable<DiscardingFreeHandler> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        InlinedFinalizationBuilderVtable::<DiscardingFreeHandler>::construct(this, page, page_allocator)
    }
}

impl Construct for InlinedFinalizationBuilderVtable<RegularFreeHandler> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        InlinedFinalizationBuilderVtable::<RegularFreeHandler>::construct(this, page, page_allocator)
    }
}

/// Builder that produces results for deferred processing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationBuilderVtable<FreeHandler> {
    pub base: FreeHandler,
    pub result: SweptPageState,
    pub current_unfinalized: *mut HeapObjectHeader,
    pub found_finalizer: bool,
}

impl DeferredFinalizationBuilderVtable<DiscardingFreeHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SweptPageState::destroy(&raw mut (*this).result);
        DiscardingFreeHandler::destroy(this as *mut DiscardingFreeHandler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        (*this).base.base.vptr =
            &raw const DEFERRED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut DiscardingFreeHandler) =
            DiscardingFreeHandler::new(page_allocator, &raw mut (*this).result.cached_free_list, page);
        (*this).base.base.vptr =
            &raw const DEFERRED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        SweptPageState::construct(&raw mut (*this).result);
        (*this).current_unfinalized = std::ptr::null_mut::<HeapObjectHeader>();
        (*this).found_finalizer = false;
        (*this).result.page = page;
    }
}

impl DeferredFinalizationBuilderVtable<RegularFreeHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SweptPageState::destroy(&raw mut (*this).result);
        RegularFreeHandler::destroy(this as *mut RegularFreeHandler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        (*this).base.base.vptr =
            &raw const DEFERRED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut RegularFreeHandler) =
            RegularFreeHandler::new(page_allocator, &raw mut (*this).result.cached_free_list, page);
        (*this).base.base.vptr =
            &raw const DEFERRED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        SweptPageState::construct(&raw mut (*this).result);
        (*this).current_unfinalized = std::ptr::null_mut::<HeapObjectHeader>();
        (*this).found_finalizer = false;
        (*this).result.page = page;
    }
}

impl<FreeHandler: Copy> DeferredFinalizationBuilderVtable<FreeHandler> {
    #[inline]
    pub unsafe fn add_finalizer(this: *mut Self, header: *mut HeapObjectHeader, size: usize) {
        if HeapObjectHeader::is_finalizable(header) {
            if (*this).current_unfinalized.is_null() {
                (*this).current_unfinalized = header;
                (*this).result.unfinalized_objects_head = header;
            } else {
                HeapObjectHeader::set_next_unfinalized((*this).current_unfinalized, header);
                (*this).current_unfinalized = header;
            }
            (*this).found_finalizer = true;
        } else {
            set_memory_inaccessible(header as *mut rt::c_void, size);
        }
    }

    #[inline]
    pub unsafe fn add_free_list_entry(this: *mut Self, start: *mut u8, size: usize)
    where
        FreeHandler: Free,
    {
        if (*this).found_finalizer {
            VectorFreeListBlock::push_back_move_move(
                &raw mut (*this).result.unfinalized_free_list,
                FreeListBlock { address: start as *mut rt::c_void, size },
            );
        } else {
            <FreeHandler as Free>::free(
                this as *mut FreeHandler,
                FreeListBlock { address: start as *mut rt::c_void, size },
            );
        }
        (*this).result.largest_new_free_list_entry = (*this).result.largest_new_free_list_entry.max(size);
        (*this).found_finalizer = false;
    }

    #[inline]
    pub unsafe fn get_result(this: *mut Self, is_empty: bool) -> *mut SweptPageState {
        (*this).result.is_empty = is_empty;
        &raw mut (*this).result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationBuilderVtable_2<FreeHandler> {
    pub destroy: unsafe fn(*mut DeferredFinalizationBuilderVtable<FreeHandler>),
    pub delete: unsafe fn(*mut DeferredFinalizationBuilderVtable<FreeHandler>),
    pub free_free_list: unsafe fn(*mut DeferredFinalizationBuilderVtable<FreeHandler>, *mut VectorFreeListBlock),
}

impl rt::Destroy for DeferredFinalizationBuilderVtable<DiscardingFreeHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredFinalizationBuilderVtable<DiscardingFreeHandler>) {
        DeferredFinalizationBuilderVtable::<DiscardingFreeHandler>::destroy(this)
    }
}

pub static DEFERRED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<DeferredFinalizationBuilderVtable_2<DiscardingFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredFinalizationBuilderVtable_2::<DiscardingFreeHandler> {
        destroy: DeferredFinalizationBuilderVtable::<DiscardingFreeHandler>::destroy,
        delete: |p0| unsafe {
            DeferredFinalizationBuilderVtable::<DiscardingFreeHandler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        free_free_list: |p0, p1| unsafe { DiscardingFreeHandler::free_free_list(p0 as *mut DiscardingFreeHandler, p1) },
    },
},));

impl rt::Destroy for DeferredFinalizationBuilderVtable<RegularFreeHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredFinalizationBuilderVtable<RegularFreeHandler>) {
        DeferredFinalizationBuilderVtable::<RegularFreeHandler>::destroy(this)
    }
}

pub static DEFERRED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<DeferredFinalizationBuilderVtable_2<RegularFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredFinalizationBuilderVtable_2::<RegularFreeHandler> {
        destroy: DeferredFinalizationBuilderVtable::<RegularFreeHandler>::destroy,
        delete: |p0| unsafe {
            DeferredFinalizationBuilderVtable::<RegularFreeHandler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        free_free_list: |p0, p1| unsafe { RegularFreeHandler::free_free_list(p0 as *mut RegularFreeHandler, p1) },
    },
},));

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator);
}

impl Construct_2 for DeferredFinalizationBuilderVtable<DiscardingFreeHandler> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        DeferredFinalizationBuilderVtable::<DiscardingFreeHandler>::construct(this, page, page_allocator)
    }
}

impl Construct_2 for DeferredFinalizationBuilderVtable<RegularFreeHandler> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, page: *mut BasePage, page_allocator: *mut PageAllocator) {
        DeferredFinalizationBuilderVtable::<RegularFreeHandler>::construct(this, page, page_allocator)
    }
}

pub unsafe fn sweep_normal_page<T: Copy>(
    ret: *mut SweptPageState,
    page: *mut NormalPage,
    page_allocator: *mut PageAllocator,
    sticky_bits: StickyBits,
) where
    DeferredFinalizationBuilderVtable<T>: rt::Destroy + Construct_2,
    T: Free,
{
    rt::object!(
        DeferredFinalizationBuilderVtable<T>,
        builder =
            <DeferredFinalizationBuilderVtable<T> as Construct_2>::construct(page as *mut BasePage, page_allocator)
    );
    let bitmap = NormalPage::object_start_bitmap(page);
    let mut live_bytes: usize = 0;
    let mut start_of_gap = NormalPage::payload_start(page);
    let clear_bit_if_coalesced_entry = SweepNormalPageClosure::<DeferredFinalizationBuilderVtable<T>> {
        bitmap,
        start_of_gap: &raw mut start_of_gap,
        _of: std::marker::PhantomData,
    };
    let mut begin = NormalPage::payload_start(page);
    let end = NormalPage::payload_end(page);
    while begin != end {
        ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, begin);
        let header = begin as *mut HeapObjectHeader;
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        // Check if this is a free list entry.
        if HeapObjectHeader::is_free::<{ AccessMode::Atomic as u8 }>(header) {
            set_memory_inaccessible(header as *mut rt::c_void, FREE_LIST_ENTRY_SIZE.min(size));
            // This prevents memory from being discarded in configurations where
            // `check_memory_is_inaccessible_is_noop()` is false.
            SweepNormalPageClosure::<DeferredFinalizationBuilderVtable<T>>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !HeapObjectHeader::is_marked::<{ AccessMode::Atomic as u8 }>(header) {
            DeferredFinalizationBuilderVtable::<T>::add_finalizer(builder, header, size);
            SweepNormalPageClosure::<DeferredFinalizationBuilderVtable<T>>::call(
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
            DeferredFinalizationBuilderVtable::<T>::add_free_list_entry(
                builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, start_of_gap);
        }
        sticky_unmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    check_eq_4!(
        is_empty,
        BasePage::marked_bytes(page as *const BasePage) == 0,
        c"is_empty == page->marked_bytes() == 0"
    );
    check_implies!(
        is_empty,
        start_of_gap == NormalPage::payload_start(page),
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != NormalPage::payload_end(page) {
        DeferredFinalizationBuilderVtable::<T>::add_free_list_entry(
            builder,
            start_of_gap,
            rt::ptr_diff(NormalPage::payload_end(page), start_of_gap) as usize,
        );
        ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, start_of_gap);
    }
    NormalPage::set_allocated_bytes_at_last_gc(page, live_bytes);
    BasePage::reset_marked_bytes(
        page as *mut BasePage,
        if matches!(sticky_bits, StickyBits::Disabled) { 0 } else { live_bytes },
    );
    SweptPageState::construct_move(ret, DeferredFinalizationBuilderVtable::<T>::get_result(builder, is_empty));
}

pub unsafe fn sweep_normal_page_inlined_finalization_builder<T: Copy>(
    ret: *mut InlinedFinalizationBuilderBaseResultType,
    page: *mut NormalPage,
    page_allocator: *mut PageAllocator,
    sticky_bits: StickyBits,
) where
    InlinedFinalizationBuilderVtable<T>: Construct,
    T: Free,
{
    rt::local!(
        InlinedFinalizationBuilderVtable<T>,
        builder = <InlinedFinalizationBuilderVtable<T> as Construct>::construct(page as *mut BasePage, page_allocator)
    );
    let bitmap = NormalPage::object_start_bitmap(page);
    let mut live_bytes: usize = 0;
    let mut start_of_gap = NormalPage::payload_start(page);
    let clear_bit_if_coalesced_entry = SweepNormalPageClosure::<InlinedFinalizationBuilderVtable<T>> {
        bitmap,
        start_of_gap: &raw mut start_of_gap,
        _of: std::marker::PhantomData,
    };
    let mut begin = NormalPage::payload_start(page);
    let end = NormalPage::payload_end(page);
    while begin != end {
        ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, begin);
        let header = begin as *mut HeapObjectHeader;
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        // Check if this is a free list entry.
        if HeapObjectHeader::is_free::<{ AccessMode::Atomic as u8 }>(header) {
            set_memory_inaccessible(header as *mut rt::c_void, FREE_LIST_ENTRY_SIZE.min(size));
            // This prevents memory from being discarded in configurations where
            // `check_memory_is_inaccessible_is_noop()` is false.
            SweepNormalPageClosure::<InlinedFinalizationBuilderVtable<T>>::call(
                &raw const clear_bit_if_coalesced_entry,
                begin,
            );
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !HeapObjectHeader::is_marked::<{ AccessMode::Atomic as u8 }>(header) {
            InlinedFinalizationBuilderVtable::<T>::add_finalizer(builder, header, size);
            SweepNormalPageClosure::<InlinedFinalizationBuilderVtable<T>>::call(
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
            InlinedFinalizationBuilderVtable::<T>::add_free_list_entry(builder, start_of_gap, new_free_list_entry_size);
            ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, start_of_gap);
        }
        sticky_unmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    check_eq_4!(
        is_empty,
        BasePage::marked_bytes(page as *const BasePage) == 0,
        c"is_empty == page->marked_bytes() == 0"
    );
    check_implies!(
        is_empty,
        start_of_gap == NormalPage::payload_start(page),
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != NormalPage::payload_end(page) {
        InlinedFinalizationBuilderVtable::<T>::add_free_list_entry(
            builder,
            start_of_gap,
            rt::ptr_diff(NormalPage::payload_end(page), start_of_gap) as usize,
        );
        ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, start_of_gap);
    }
    NormalPage::set_allocated_bytes_at_last_gc(page, live_bytes);
    BasePage::reset_marked_bytes(
        page as *mut BasePage,
        if matches!(sticky_bits, StickyBits::Disabled) { 0 } else { live_bytes },
    );
    InlinedFinalizationBuilderBaseResultType::construct_move(
        ret,
        InlinedFinalizationBuilderVtable::<T>::get_result(builder, is_empty),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepNormalPageClosure<FinalizationBuilder> {
    pub bitmap: *mut ObjectStartBitmap,
    pub start_of_gap: *mut *mut u8,
    pub _of: std::marker::PhantomData<FinalizationBuilder>,
}

impl<FinalizationBuilder: Copy> SweepNormalPageClosure<FinalizationBuilder> {
    #[inline]
    pub unsafe fn call(this: *const Self, address: *mut u8) {
        if address != *(*this).start_of_gap {
            // Clear only if not the first freed entry.
            ObjectStartBitmap::clear_bit::<{ AccessMode::Atomic as u8 }>((*this).bitmap, address);
        } else {
            // Otherwise, set the bit.
            ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>((*this).bitmap, address);
        }
    }
}

pub static SWEEP_WITHOUT_SPACE_ASSIGNMENT: rt::Const<*mut BaseSpace> =
    rt::Const::new(std::ptr::null_mut::<BaseSpace>());

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmptyPageHandling {
    Destroy,
    Return,
}

/// SweepFinalizer is responsible for heap/space/page finalization. Finalization
/// is defined as a step following concurrent sweeping which:
/// - calls finalizers;
/// - returns (unmaps) empty pages;
/// - merges freelists to the space's freelist.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepFinalizer {
    pub platform: *mut Platform,
    pub stats_collector: *mut StatsCollector,
    pub space: *mut BaseSpace,
    pub unused_destroyed_normal_pages: *mut usize,
    /// Largest consecutive block of memory. This is the largest free list entry
    /// for normal pages and the largest page size for large objects.
    pub largest_consecutive_block: usize,
    pub free_memory_handling: FreeMemoryHandling,
    pub empty_page_handling: EmptyPageHandling,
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
            platform,
            stats_collector,
            space,
            unused_destroyed_normal_pages,
            largest_consecutive_block: 0,
            free_memory_handling,
            empty_page_handling: empty_page_handling_type,
        }
    }

    /// Finalizes all space states, irrespective of deadlines and sizes.
    #[inline]
    pub unsafe fn finalize(this: *mut Self, states: *mut VectorSweepingState) {
        for state in rt::each(VectorSweepingState::begin(states).__i, VectorSweepingState::end(states).__i) {
            Self::finalize_sweeping_state(this, state);
        }
    }

    #[inline]
    pub unsafe fn finalize_sweeping_state(this: *mut Self, state: *mut SweepingState) {
        loop {
            rt::object!(optional_2<SweptPageState, OptionalMoveBaseSweptPageState>, page_state = ThreadSafeStack::<SweptPageState>::pop(&raw mut (*state).swept_unfinalized_pages));
            if !optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::to_bool_2(page_state) {
                break;
            }
            Self::finalize_page(
                this,
                optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::deref_mut_2(page_state),
            );
        }
    }

    /// Finalizes a given SweepingState with a deadline and size. Only returns
    /// true if a single memory block of at least `size` bytes was returned to the
    /// free list and false otherwise.
    #[inline]
    pub unsafe fn finalize_with_deadline_and_size(
        this: *mut Self,
        scope_id: StatsCollectorScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
        size: usize,
    ) -> bool {
        if ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*state).swept_unfinalized_pages) {
            return false;
        }
        let _finalize_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new((*this).stats_collector, scope_id));
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            rt::object!(optional_2<SweptPageState, OptionalMoveBaseSweptPageState>, page_state = ThreadSafeStack::<SweptPageState>::pop(&raw mut (*state).swept_unfinalized_pages));
            if !optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::to_bool_2(page_state) {
                break;
            }
            Self::finalize_page(
                this,
                optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::deref_mut_2(page_state),
            );
            if size <= (*this).largest_consecutive_block {
                return true;
            }
            if DeadlineChecker::check(&raw mut deadline_check) {
                break;
            }
        }
        false
    }

    /// Finalizes a given SweepingState with a deadline. Returns false if the
    /// deadline exceeded and true if all pages are finalized.
    #[inline]
    pub unsafe fn finalize_with_deadline(
        this: *mut Self,
        scope_id: StatsCollectorScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
    ) -> bool {
        if ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*state).swept_unfinalized_pages) {
            return true;
        }
        let _finalize_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new((*this).stats_collector, scope_id));
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            rt::object!(optional_2<SweptPageState, OptionalMoveBaseSweptPageState>, page_state = ThreadSafeStack::<SweptPageState>::pop(&raw mut (*state).swept_unfinalized_pages));
            if !optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::to_bool_2(page_state) {
                break;
            }
            Self::finalize_page(
                this,
                optional_2::<SweptPageState, OptionalMoveBaseSweptPageState>::deref_mut_2(page_state),
            );
            if DeadlineChecker::check(&raw mut deadline_check) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn finalize_page(this: *mut Self, page_state: *mut SweptPageState) {
        let page = (*page_state).page;
        // Call finalizers.
        let finalize_header = FinalizePageClosure { _empty: 0 };
        let cage_base = CageBaseGlobal::get();
        let mut next_unfinalized: *mut HeapObjectHeader = std::ptr::null_mut::<HeapObjectHeader>();
        let mut unfinalized_header = (*page_state).unfinalized_objects_head;
        while !unfinalized_header.is_null() {
            next_unfinalized = (*unfinalized_header).get_next_unfinalized(cage_base);
            FinalizePageClosure::call(&raw const finalize_header, unfinalized_header);
            unfinalized_header = next_unfinalized;
        }
        // Unmap page if empty.
        if (*page_state).is_empty {
            if matches!((*this).empty_page_handling, EmptyPageHandling::Destroy) {
                if !BasePage::is_large(page) {
                    *(*this).unused_destroyed_normal_pages = (*(*this).unused_destroyed_normal_pages).wrapping_add(1);
                } else {
                    // Normal pages are added to the page pool when destroyed and thus
                    // cannot be used for a large page allocation.
                    (*this).largest_consecutive_block =
                        LargePage::payload_size(LargePage::from(page)).max((*this).largest_consecutive_block);
                }
                BasePage::destroy_with_page(page);
                return;
            }
            // Otherwise, we currently sweep on allocation. Reinitialize the empty
            // page and return it right away.
            let normal_page = NormalPage::from(page);
            // If a space has been assigned to the finalizer, then repurpose empty
            // pages for that space. Otherwise just retain the current space for an
            // empty page.
            if !(*this).space.is_null() {
                BasePage::change_owner(normal_page as *mut BasePage, (*this).space);
            }
            FreeList::clear(&raw mut (*page_state).cached_free_list);
            FreeList::add(
                &raw mut (*page_state).cached_free_list,
                FreeListBlock {
                    address: NormalPage::payload_start(normal_page) as *mut rt::c_void,
                    size: NormalPage::payload_size(),
                },
            );
            VectorFreeListBlock::clear(&raw mut (*page_state).unfinalized_free_list);
            (*page_state).largest_new_free_list_entry = NormalPage::payload_size();
        }
        // We either swept a non-empty page for which the space should already match
        // or we swept an empty page for which the owner was changed.
        // Merge freelists without finalizers.
        let space_freelist = NormalPageSpace::free_list(NormalPageSpace::from(BasePage::space(page)));
        FreeList::append(space_freelist, &raw mut (*page_state).cached_free_list);
        // Merge freelist with finalizers.
        if !VectorFreeListBlock::empty(&raw const (*page_state).unfinalized_free_list) {
            rt::scoped!(
                UniquePtrFreeHandlerBase,
                handler = if should_discard_memory((*this).free_memory_handling) {
                    UniquePtrFreeHandlerBase::with_p(rt::new_at(
                        rt::operator_new(size_of::<DiscardingFreeHandler>()) as *mut DiscardingFreeHandler,
                        DiscardingFreeHandler::new(
                            ((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)(
                                (*this).platform,
                            ),
                            space_freelist,
                            page,
                        ),
                    ) as *mut FreeHandlerBase)
                } else {
                    UniquePtrFreeHandlerBase::with_p(rt::new_at(
                        rt::operator_new(size_of::<RegularFreeHandler>()) as *mut RegularFreeHandler,
                        RegularFreeHandler::new(
                            ((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)(
                                (*this).platform,
                            ),
                            space_freelist,
                            page,
                        ),
                    ) as *mut FreeHandlerBase)
                }
            );
            let object = handler.arrow();
            ((**(object as *const *const FreeHandlerBaseVtable)).free_free_list)(
                object,
                &raw mut (*page_state).unfinalized_free_list,
            );
        }
        (*this).largest_consecutive_block =
            (*page_state).largest_new_free_list_entry.max((*this).largest_consecutive_block);
        // After the page was fully finalized and freelists have been merged, verify
        // that the bitmap is consistent.
        // Add the page to the space.
        BaseSpace::add_page(BasePage::space(page), page);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizePageClosure {
    pub _empty: u8,
}

impl FinalizePageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        HeapObjectHeader::finalize(header);
        set_memory_inaccessible(header as *mut rt::c_void, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorThreadSweeper {
    pub platform: *mut Platform,
    pub stats_collector: *mut StatsCollector,
    /// Largest consecutive block of memory. This is the largest free list entry
    /// for normal pages and the largest page size for large objects.
    pub largest_consecutive_block: usize,
    pub space: *mut BaseSpace,
    pub unused_destroyed_normal_pages: *mut usize,
    pub free_memory_handling: FreeMemoryHandling,
    pub empty_page_handling: EmptyPageHandling,
    pub sticky_bits: StickyBits,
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
            platform,
            stats_collector,
            largest_consecutive_block: 0,
            space,
            unused_destroyed_normal_pages,
            free_memory_handling,
            empty_page_handling,
            sticky_bits: HeapBase::sticky_bits(heap),
        }
    }

    #[inline]
    pub unsafe fn sweep_live_large_page(page: *mut LargePage, sticky_bits: StickyBits) {
        let header = LargePage::object_header(page);
        check!(HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header), c"header->IsMarked()");
        sticky_unmark(header, sticky_bits);
        if matches!(sticky_bits, StickyBits::Disabled) {
            BasePage::reset_marked_bytes(page as *mut BasePage, 0);
        }
        BaseSpace::add_page(BasePage::space(page as *const BasePage), page as *mut BasePage);
    }

    #[inline]
    pub unsafe fn sweep(this: *mut Self, states: *mut VectorSweepingState) {
        for state in rt::each(VectorSweepingState::begin(states).__i, VectorSweepingState::end(states).__i) {
            Self::sweep_sweeping_state(this, state);
        }
    }

    #[inline]
    pub unsafe fn sweep_sweeping_state(this: *mut Self, state: *mut SweepingState) {
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::pop(&raw mut (*state).unswept_pages);
            if !page.to_bool() {
                break;
            }
            Self::sweep_page(this, *optional::<*mut BasePage>::deref_mut(&raw mut page));
        }
    }

    #[inline]
    pub unsafe fn sweep_page(this: *mut Self, page: *mut BasePage) {
        HeapVisitor::<Self>::traverse_base_page(this as *mut HeapVisitor<Self>, page);
    }

    /// Returns true if out of work. This implies that sweeping is done only if
    /// `sweeping_mode` is kAll.
    #[inline]
    pub unsafe fn finalize_and_sweep_with_deadline(
        this: *mut Self,
        scope_id: StatsCollectorScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
        sweeping_mode: MutatorThreadSweepingMode,
    ) -> bool {
        // First, prioritize finalization of pages that were swept concurrently.
        let mut finalizer = SweepFinalizer::new(
            (*this).platform,
            (*this).stats_collector,
            (*this).space,
            (*this).unused_destroyed_normal_pages,
            (*this).free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        if !SweepFinalizer::finalize_with_deadline(&raw mut finalizer, scope_id, state, deadline) {
            return false;
        }
        if !matches!(sweeping_mode, MutatorThreadSweepingMode::OnlyFinalizers) {
            // Help out the concurrent sweeper.
            if !Self::sweep_space_with_deadline(this, state, deadline) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn sweep_with_deadline_and_size(
        this: *mut Self,
        scope_id: StatsCollectorScopeId,
        state: *mut SweepingState,
        deadline: TimeTicks,
        size: usize,
    ) -> bool {
        if ThreadSafeStack::<*mut BasePage>::is_empty(&raw const (*state).unswept_pages) {
            return false;
        }
        let _sweep_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new((*this).stats_collector, scope_id));
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::pop(&raw mut (*state).unswept_pages);
            if !page.to_bool() {
                break;
            }
            Self::sweep_page(this, *optional::<*mut BasePage>::deref_mut(&raw mut page));
            if size <= (*this).largest_consecutive_block {
                return true;
            }
            if DeadlineChecker::check(&raw mut deadline_check) {
                break;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn sweep_space_with_deadline(this: *mut Self, state: *mut SweepingState, deadline: TimeTicks) -> bool {
        let mut deadline_check = DeadlineChecker::new(deadline);
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::pop(&raw mut (*state).unswept_pages);
            if !page.to_bool() {
                break;
            }
            HeapVisitor::<Self>::traverse_base_page(
                this as *mut HeapVisitor<Self>,
                *optional::<*mut BasePage>::deref_mut(&raw mut page),
            );
            if DeadlineChecker::check(&raw mut deadline_check) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        if should_discard_memory((*this).free_memory_handling) {
            BasePage::reset_discarded_memory(page as *mut BasePage);
        }
        rt::local!(result, InlinedFinalizationBuilderBaseResultType);
        if should_discard_memory((*this).free_memory_handling) {
            sweep_normal_page_inlined_finalization_builder::<DiscardingFreeHandler>(
                result,
                page,
                ((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)((*this).platform),
                (*this).sticky_bits,
            );
        } else {
            sweep_normal_page_inlined_finalization_builder::<RegularFreeHandler>(
                result,
                page,
                ((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)((*this).platform),
                (*this).sticky_bits,
            );
        }
        if (*result).is_empty && matches!((*this).empty_page_handling, EmptyPageHandling::Destroy) {
            NormalPage::destroy_with_page(page);
            *(*this).unused_destroyed_normal_pages = (*(*this).unused_destroyed_normal_pages).wrapping_add(1);
        } else {
            if !(*this).space.is_null() {
                BasePage::change_owner(page as *mut BasePage, (*this).space);
            }
            let target_space = NormalPageSpace::from(BasePage::space(page as *const BasePage));
            BaseSpace::add_page(target_space as *mut BaseSpace, page as *mut BasePage);
            if (*result).is_empty {
                FreeList::add(
                    NormalPageSpace::free_list(target_space),
                    FreeListBlock {
                        address: NormalPage::payload_start(page) as *mut rt::c_void,
                        size: NormalPage::payload_size(),
                    },
                );
            } else {
                FreeList::append(NormalPageSpace::free_list(target_space), &raw mut (*result).free_list);
            }
            // Verify that the bitmap is consistent with headers.
            (*this).largest_consecutive_block =
                (if (*result).is_empty { NormalPage::payload_size() } else { (*result).largest_new_free_list_entry })
                    .max((*this).largest_consecutive_block);
        }
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        let header = LargePage::object_header(page);
        check!(!HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header), c"!header->IsMarked()");
        HeapObjectHeader::finalize(header);
        (*this).largest_consecutive_block = LargePage::payload_size(page).max((*this).largest_consecutive_block);
        LargePage::destroy_with_page(page);
        true
    }
}

impl VisitNormalPage for MutatorThreadSweeper {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        MutatorThreadSweeper::visit_normal_page(this, page)
    }
}

impl VisitLargePage for MutatorThreadSweeper {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        MutatorThreadSweeper::visit_large_page(this, page)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTask {
    pub base: JobTask,
    pub heap: *mut HeapBase,
    pub page_allocator: *mut PageAllocator,
    pub space_states: *mut VectorSweepingState,
    pub empty_normal_pages: *mut SweepingState,
    pub empty_large_pages: *mut SweepingState,
    pub current_sweeping_state: *mut SweepingState,
    pub is_completed: atomic<bool, AtomicBaseBool>,
    pub free_memory_handling: FreeMemoryHandling,
    pub sticky_bits: StickyBits,
}

impl ConcurrentSweepTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        platform: *mut Platform,
        heap: *mut HeapBase,
        space_states: *mut VectorSweepingState,
        empty_normal_pages: *mut SweepingState,
        empty_large_pages: *mut SweepingState,
        free_memory_handling: FreeMemoryHandling,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap,
            page_allocator: ((**(platform as *const *const PlatformVtable)).get_page_allocator)(platform),
            space_states,
            empty_normal_pages,
            empty_large_pages,
            current_sweeping_state: std::ptr::null_mut::<SweepingState>(),
            is_completed: atomic::<bool, AtomicBaseBool>::from_d(false),
            free_memory_handling,
            sticky_bits: HeapBase::sticky_bits(heap),
        };
        this.base.vptr = &raw const CONCURRENT_SWEEP_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(StatsCollectorInternalScopeEnabled::new(
            HeapBase::stats_collector((*this).heap),
            ConcurrentScopeId::ConcurrentSweep,
        ));
        // Sweep empty normal pages first. These pages can be reused across all
        // regular spaces.
        if !Self::sweep_state_or_yield(this, delegate, (*this).empty_normal_pages) {
            return;
        }
        for state in rt::each(
            VectorSweepingState::begin((*this).space_states).__i,
            VectorSweepingState::end((*this).space_states).__i,
        ) {
            if !Self::sweep_state_or_yield(this, delegate, state) {
                return;
            }
        }
        // Sweep empty large pages last. They generally cannot be reused.
        // TODO(mlippautz): We could split them into pages that can be split up for
        // normal pages.
        if !Self::sweep_state_or_yield(this, delegate, (*this).empty_large_pages) {
            return;
        }
        AtomicBaseBool::store(&raw mut (*this).is_completed.base, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        (if AtomicBaseBool::load(&raw const (*this).is_completed.base, MEMORY_ORDER_RELAXED) { 0i32 } else { 1i32 })
            as usize
    }

    /// Returns true if sweeping completed, or false if it yielded.
    #[inline]
    pub unsafe fn sweep_state_or_yield(this: *mut Self, delegate: *mut JobDelegate, state: *mut SweepingState) -> bool {
        (*this).current_sweeping_state = state;
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::pop(&raw mut (*state).unswept_pages);
            if !page.to_bool() {
                break;
            }
            HeapVisitor::<Self>::traverse_base_page(
                this as *mut HeapVisitor<Self>,
                *optional::<*mut BasePage>::deref_mut(&raw mut page),
            );
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return false;
            }
        }
        (*this).current_sweeping_state = std::ptr::null_mut::<SweepingState>();
        true
    }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        if should_discard_memory((*this).free_memory_handling) {
            BasePage::reset_discarded_memory(page as *mut BasePage);
        }
        rt::local!(sweep_result, SweptPageState);
        if should_discard_memory((*this).free_memory_handling) {
            sweep_normal_page::<DiscardingFreeHandler>(sweep_result, page, (*this).page_allocator, (*this).sticky_bits);
        } else {
            sweep_normal_page::<RegularFreeHandler>(sweep_result, page, (*this).page_allocator, (*this).sticky_bits);
        }
        let _sweep_result = rt::guard(sweep_result);
        {
            rt::temp!(t, SweptPageState);
            ThreadSafeStack::<SweptPageState>::push(
                &raw mut (*(*this).current_sweeping_state).swept_unfinalized_pages,
                {
                    SweptPageState::construct_move(t.p(), sweep_result);
                    t.live()
                },
            );
        }
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        let header = LargePage::object_header(page);
        check!(!HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header), c"!header->IsMarked()");
        let unfinalized_objects: *mut HeapObjectHeader = if HeapObjectHeader::is_finalizable(header) {
            LargePage::object_header(page)
        } else {
            std::ptr::null_mut::<HeapObjectHeader>()
        };
        // Avoid directly destroying large pages here as counter updates and
        // backend access in BasePage::Destroy() are not concurrency safe.
        {
            rt::temp!(t, SweptPageState);
            ThreadSafeStack::<SweptPageState>::push(
                &raw mut (*(*this).current_sweeping_state).swept_unfinalized_pages,
                {
                    let v = t.p();
                    (*v).page = page as *mut BasePage;
                    (*v).unfinalized_objects_head = unfinalized_objects;
                    FreeList::construct(&raw mut (*v).cached_free_list);
                    (*v).unfinalized_free_list = VectorFreeListBlock::new();
                    (*v).is_empty = true;
                    (*v).largest_new_free_list_entry = 0;
                    t.live()
                },
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTaskVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweepTask),
    pub delete: unsafe fn(*mut ConcurrentSweepTask),
    pub run: unsafe fn(*mut ConcurrentSweepTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ConcurrentSweepTask, usize) -> usize,
}

pub static CONCURRENT_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSweepTaskVtable {
            destroy: ConcurrentSweepTask::destroy,
            delete: |p0| unsafe {
                ConcurrentSweepTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentSweepTask::run,
            get_max_concurrency: ConcurrentSweepTask::get_max_concurrency,
        },
    },));

impl VisitNormalPage for ConcurrentSweepTask {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        ConcurrentSweepTask::visit_normal_page(this, page)
    }
}

impl VisitLargePage for ConcurrentSweepTask {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        ConcurrentSweepTask::visit_large_page(this, page)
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
    pub heap: *mut HeapBase,
    pub space_states: *mut VectorSweepingState,
    pub empty_normal_pages: *mut SweepingState,
    pub empty_large_pages: *mut SweepingState,
    pub compactable_space_handling: CompactableSpaceHandling,
}

impl PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn new(
        heap: *mut HeapBase,
        space_states: *mut VectorSweepingState,
        empty_normal_pages: *mut SweepingState,
        empty_large_pages: *mut SweepingState,
        compactable_space_handling: CompactableSpaceHandling,
    ) -> Self {
        Self { heap, space_states, empty_normal_pages, empty_large_pages, compactable_space_handling }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, raw_heap: *mut RawHeap) {
        {
            rt::temp!(t, VectorSweepingState);
            VectorSweepingState::assign_move_move((*this).space_states, {
                VectorSweepingState::construct(t.p(), RawHeap::size(raw_heap));
                t.live()
            });
        }
        HeapVisitor::<Self>::traverse(this as *mut HeapVisitor<Self>, raw_heap);
    }

    #[inline]
    pub unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        if matches!((*this).compactable_space_handling, CompactableSpaceHandling::Ignore)
            && BaseSpace::is_compactable(space as *const BaseSpace)
        {
            return true;
        }
        check!(
            (*NormalPageSpace::linear_allocation_buffer(space)).size() == 0,
            c"!space.linear_allocation_buffer().size()"
        );
        FreeList::clear(NormalPageSpace::free_list(space));
        rt::object!(VectorBasePage, space_pages = BaseSpace::remove_all_pages(space as *mut BaseSpace));
        sort_with_comp::<
            __wrap_iter<*mut *mut BasePage>,
            PrepareForSweepVisitorVisitNormalPageSpaceClosure,
            *mut *mut BasePage,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>,
        >(
            VectorBasePage::begin(space_pages),
            VectorBasePage::end(space_pages),
            PrepareForSweepVisitorVisitNormalPageSpaceClosure { _empty: 0 },
        );
        let first_non_empty_page = find_if_base_page(
            VectorBasePage::begin(space_pages),
            VectorBasePage::end(space_pages),
            PrepareForSweepVisitorVisitNormalPageSpaceClosure_2 { _empty: 0 },
        );
        ThreadSafeStack::<*mut BasePage>::insert(
            &raw mut (*(*this).empty_normal_pages).unswept_pages,
            VectorBasePage::begin(space_pages),
            first_non_empty_page,
        );
        ThreadSafeStack::<*mut BasePage>::insert(
            &raw mut (*VectorSweepingState::index((*this).space_states, BaseSpace::index(space as *const BaseSpace)))
                .unswept_pages,
            first_non_empty_page,
            VectorBasePage::end(space_pages),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForSweepVisitorVisitNormalPageSpaceClosure {
    pub _empty: u8,
}

impl PrepareForSweepVisitorVisitNormalPageSpaceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const BasePage, b: *const BasePage) -> bool {
        BasePage::marked_bytes(a) < BasePage::marked_bytes(b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareForSweepVisitorVisitNormalPageSpaceClosure_2 {
    pub _empty: u8,
}

impl PrepareForSweepVisitorVisitNormalPageSpaceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, page: *const BasePage) -> bool { BasePage::marked_bytes(page) != 0 }
}

impl PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn visit_large_page_space(this: *mut Self, space: *mut LargePageSpace) -> bool {
        rt::object!(VectorBasePage, space_pages = BaseSpace::remove_all_pages(space as *mut BaseSpace));
        for page in rt::values(VectorBasePage::begin(space_pages).__i, VectorBasePage::end(space_pages).__i) {
            if BasePage::marked_bytes(page) != 0 {
                MutatorThreadSweeper::sweep_live_large_page(LargePage::from(page), HeapBase::sticky_bits((*this).heap));
            } else {
                ThreadSafeStack::<*mut BasePage>::push(&raw mut (*(*this).empty_large_pages).unswept_pages, page);
            }
        }
        true
    }
}

impl VisitNormalPageSpace for PrepareForSweepVisitor {
    #[inline(always)]
    unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        PrepareForSweepVisitor::visit_normal_page_space(this, space)
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, x: *const T, y: *const T) -> bool;
}

impl Call<BasePage> for PrepareForSweepVisitorVisitNormalPageSpaceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const BasePage, b: *const BasePage) -> bool {
        PrepareForSweepVisitorVisitNormalPageSpaceClosure::call(this, a, b)
    }
}

impl builder::Call<BasePage> for PrepareForSweepVisitorVisitNormalPageSpaceClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, page: *const BasePage) -> bool {
        PrepareForSweepVisitorVisitNormalPageSpaceClosure_2::call(this, page)
    }
}

impl VisitLargePageSpace for PrepareForSweepVisitor {
    #[inline(always)]
    unsafe fn visit_large_page_space(this: *mut Self, space: *mut LargePageSpace) -> bool {
        PrepareForSweepVisitor::visit_large_page_space(this, space)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperImpl {
    pub heap: *mut RawHeap,
    pub page_pool: *mut NormalPageMemoryPool,
    pub stats_collector: *mut StatsCollector,
    pub space_states: VectorSweepingState,
    /// States for empty normal pages. These pages do have a space as owner which
    /// is updated as soon as the page is reused for a specific space.
    pub empty_normal_pages: SweepingState,
    /// States for empty large pages.
    /// TODO(372512096): This can be further split into LO pages that are less than
    /// a regular page size and those that are multiple, where larger sizes can
    /// contribute to `unused_destroyed_normal_pages`.
    pub empty_large_pages: SweepingState,
    /// Number of pages that have been destroyed and have not been reused by the
    /// allocator yet. We assume that returning early on
    /// sweep_for_allocation_if_running() causes such pages to be picked up.
    pub unused_destroyed_normal_pages: usize,
    pub platform: *mut Platform,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
    pub low_priority_foreground_task_runner: shared_ptr<TaskRunner>,
    pub config: SweepingConfig,
    pub incremental_sweeper_handle: SingleThreadedHandle,
    pub incremental_sweeper_low_priority_handle: SingleThreadedHandle,
    pub concurrent_sweeper_handle: UniquePtrJobHandle,
    pub mutator_thread_sweeping_observers: VectorSweepingOnMutatorThreadObserver,
    /// Indicates whether a low priority task has been invoked since the last
    /// scheduling of an incremental task.
    pub low_priority_task_ran: bool,
    /// Indicates whether the sweeping phase is in progress.
    pub is_in_progress: bool,
    pub notify_done_pending: bool,
    /// Indicates whether whether the sweeper (or its finalization) is currently
    /// running on the main thread.
    pub is_sweeping_on_mutator_thread: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorThreadSweepingScope {
    pub sweeper: *mut SweeperImpl,
}

impl MutatorThreadSweepingScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, sweeper: *mut SweeperImpl) {
        (*this).sweeper = sweeper;
        (*(*this).sweeper).is_sweeping_on_mutator_thread = true;
        for observer in rt::values(
            VectorSweepingOnMutatorThreadObserver::begin(&raw mut (*(*this).sweeper).mutator_thread_sweeping_observers)
                .__i,
            VectorSweepingOnMutatorThreadObserver::end(&raw mut (*(*this).sweeper).mutator_thread_sweeping_observers)
                .__i,
        ) {
            SweepingOnMutatorThreadForGlobalHandlesObserver::start(
                observer as *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).sweeper).is_sweeping_on_mutator_thread = false;
        for observer in rt::values(
            VectorSweepingOnMutatorThreadObserver::begin(&raw mut (*(*this).sweeper).mutator_thread_sweeping_observers)
                .__i,
            VectorSweepingOnMutatorThreadObserver::end(&raw mut (*(*this).sweeper).mutator_thread_sweeping_observers)
                .__i,
        ) {
            SweepingOnMutatorThreadForGlobalHandlesObserver::end(
                observer as *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
            );
        }
    }
}

impl rt::Destroy for MutatorThreadSweepingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutatorThreadSweepingScope) { MutatorThreadSweepingScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalSweepTask {
    pub base: Task,
    pub sweeper: *mut SweeperImpl,
    /// TODO(chromium:1056170): Change to CancelableTask.
    pub handle: SingleThreadedHandle,
    pub priority: TaskPriority,
}

impl IncrementalSweepTask {
    pub const MAX_SWEEP_DURATION: TimeDelta = TimeDelta { delta: 5000 };

    #[inline]
    pub unsafe fn new(sweeper: *mut SweeperImpl, priority: TaskPriority) -> Self {
        let mut this = Self {
            base: Task::new(),
            sweeper,
            handle: SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 }),
            priority,
        };
        this.base.vptr = &raw const INCREMENTAL_SWEEP_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn post(
        sweeper: *mut SweeperImpl,
        runner: *const shared_ptr<TaskRunner>,
        priority: TaskPriority,
        mut delay: optional<TimeDelta>,
    ) -> SingleThreadedHandle {
        rt::scoped!(UniquePtrIncrementalSweepTask, task = make_unique::<Self>(Self::new(sweeper, priority)));
        let mut handle = SingleThreadedHandle::new_copy((*task.arrow()).handle);
        let _handle = rt::guard(&raw mut handle);
        if delay.base.base.base.base.base.has_value() {
            TaskRunner::post_non_nestable_delayed_task(
                (*runner).arrow(),
                UniquePtrTask::from_unique_ptr::<UniquePtrIncrementalSweepTask, Self>(&raw mut task),
                TimeDelta::in_seconds_f(optional::<TimeDelta>::arrow_mut_2(&raw mut delay)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_835_VALUE.p() }),
            );
        } else {
            TaskRunner::post_non_nestable_task(
                (*runner).arrow(),
                UniquePtrTask::from_unique_ptr::<UniquePtrIncrementalSweepTask, Self>(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        if (*this).handle.is_canceled() {
            return;
        }
        match (*this).priority {
            TaskPriority::UserBlocking => {
                SweeperImpl::sweep_for_task((*this).sweeper, Self::MAX_SWEEP_DURATION);
            }
            TaskPriority::UserVisible => {
                SweeperImpl::sweep_for_low_priority_task((*this).sweeper, Self::MAX_SWEEP_DURATION);
            }
            _ => {
                unreachable!();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalSweepTaskVtable {
    pub destroy: unsafe fn(*mut IncrementalSweepTask),
    pub delete: unsafe fn(*mut IncrementalSweepTask),
    pub run: unsafe fn(*mut IncrementalSweepTask),
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SweepResult {
    /// Sweeping is fully done.
    FullyDone,
    /// Sweeping is still in progress.
    InProgress,
    /// Sweeping on the main thread is done but concurrent sweepers are still
    /// making progress. This may be temporary.
    MainThreadDoneConcurrentInProgress,
}

impl SweeperImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap = HeapBase::raw_heap(heap);
        (*this).page_pool = PageBackend::page_pool(HeapBase::page_backend(heap));
        (*this).stats_collector = HeapBase::stats_collector(heap);
        (*this).space_states = VectorSweepingState::new();
        SweepingState::construct(&raw mut (*this).empty_normal_pages);
        SweepingState::construct(&raw mut (*this).empty_large_pages);
        (*this).unused_destroyed_normal_pages = 0;
        (*this).platform = HeapBase::platform(heap);
        (*this).foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        (*this).low_priority_foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        (*this).config = SweepingConfig::new();
        (*this).incremental_sweeper_handle = SingleThreadedHandle::new();
        (*this).incremental_sweeper_low_priority_handle = SingleThreadedHandle::new();
        (*this).concurrent_sweeper_handle = UniquePtrJobHandle::new();
        (*this).mutator_thread_sweeping_observers = VectorSweepingOnMutatorThreadObserver::new();
        (*this).low_priority_task_ran = false;
        (*this).is_in_progress = false;
        (*this).notify_done_pending = false;
        (*this).is_sweeping_on_mutator_thread = false;
        check_not_null!((*this).platform, c"(platform_) != nullptr");
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::cancel_all_sweeping_tasks(this);
        VectorSweepingOnMutatorThreadObserver::destroy(&raw mut (*this).mutator_thread_sweeping_observers);
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).concurrent_sweeper_handle);
        SingleThreadedHandle::destroy(&raw mut (*this).incremental_sweeper_low_priority_handle);
        SingleThreadedHandle::destroy(&raw mut (*this).incremental_sweeper_handle);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).low_priority_foreground_task_runner);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
        SweepingState::destroy(&raw mut (*this).empty_large_pages);
        SweepingState::destroy(&raw mut (*this).empty_normal_pages);
        VectorSweepingState::destroy_2(&raw mut (*this).space_states);
    }

    #[inline]
    pub unsafe fn start(this: *mut Self, config: SweepingConfig) {
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new((*this).stats_collector, StatsCollectorScopeId::AtomicSweep));
        (*this).is_in_progress = true;
        (*this).config = config;
        if !(*this).foreground_task_runner.to_bool() {
            // The sweeper is already initialized when the platform may not be able to
            // return a foreground task runner. Lazily initialize the runners on first
            // sweep.
            <shared_ptr<TaskRunner>>::assign_move(
                &raw mut (*this).foreground_task_runner,
                &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner_2)(
                    (*this).platform,
                    FOREGROUND_REGULAR_PRIORITY as u8,
                ))
                .0,
            );
            <shared_ptr<TaskRunner>>::assign_move(
                &raw mut (*this).low_priority_foreground_task_runner,
                &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner_2)(
                    (*this).platform,
                    FOREGROUND_LOW_PRIORITY as u8,
                ))
                .0,
            );
            // Having a low priority runner implies having a regular runner as well.
            rt::check!(
                (*this).low_priority_foreground_task_runner.get().is_null()
                    || !(*this).foreground_task_runner.get().is_null(),
                v8_fatal,
                c"low_priority_foreground_task_runner_.get() implies foreground_task_runner_.get()"
            );
            let supports_non_nestable_tasks = SweeperImplStartClosure { _empty: 0 };
            if !SweeperImplStartClosure::call(
                &raw const supports_non_nestable_tasks,
                &raw const (*this).foreground_task_runner,
            ) || !SweeperImplStartClosure::call(
                &raw const supports_non_nestable_tasks,
                &raw const (*this).low_priority_foreground_task_runner,
            ) {
                <shared_ptr<TaskRunner>>::reset(&raw mut (*this).foreground_task_runner);
                <shared_ptr<TaskRunner>>::reset(&raw mut (*this).low_priority_foreground_task_runner);
            }
        }
        if should_discard_memory((*this).config.free_memory_handling) {
            // The discarded counter will be recomputed.
            StatsCollector::reset_discarded_memory(HeapBase::stats_collector(RawHeap::heap((*this).heap)));
        }
        PrepareForSweepVisitor::run(
            &mut PrepareForSweepVisitor::new(
                RawHeap::heap((*this).heap),
                &raw mut (*this).space_states,
                &raw mut (*this).empty_normal_pages,
                &raw mut (*this).empty_large_pages,
                config.compactable_space_handling,
            ),
            (*this).heap,
        );
        if config.sweeping_type as u8 >= HeapSweepingType::Incremental as u8 {
            Self::schedule_low_priority_incremental_sweeping(this, optional::<TimeDelta>::new());
            Self::schedule_incremental_sweeping(
                this,
                optional::<TimeDelta>::from_v_2(Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS),
            );
        }
        if config.sweeping_type as u8 >= HeapSweepingType::IncrementalAndConcurrent as u8 {
            Self::schedule_concurrent_sweeping(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperImplStartClosure {
    pub _empty: u8,
}

impl SweeperImplStartClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, runner: *const shared_ptr<TaskRunner>) -> bool {
        (*runner).to_bool()
            && {
                let object = (*runner).arrow() as *const TaskRunner;
                ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
            }
            && {
                let object = (*runner).arrow() as *const TaskRunner;
                ((**(object as *const *const TaskRunnerVtable)).non_nestable_delayed_tasks_enabled)(object)
            }
    }
}

impl SweeperImpl {
    #[inline]
    pub unsafe fn sweep_for_task(this: *mut Self, max_duration: TimeDelta) {
        // Before sweeping in a task, handle low priority sweeping cases. These are
        // no-ops if low priority sweeping is not running.
        if (*this).low_priority_task_ran {
            // Low priority task made progress. Reschedule with delay.
            Self::schedule_incremental_sweeping(
                this,
                optional::<TimeDelta>::from_v_2(Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS),
            );
            return;
        }
        // Low priority sweeping is not running or not being invoked on time.
        match Self::sweep_in_foreground_task_impl(this, max_duration, StatsCollectorScopeId::SweepInTask) {
            SweepResult::FullyDone => {}
            SweepResult::InProgress => {
                Self::schedule_incremental_sweeping(
                    this,
                    optional::<TimeDelta>::from_v_2(Self::DELAY_FOR_REGULAR_PRIORITY_SWEEPING),
                );
            }
            SweepResult::MainThreadDoneConcurrentInProgress => {
                // Throttle incremental sweeping while the concurrent Job is still
                // making progress.
                Self::schedule_incremental_sweeping(
                    this,
                    optional::<TimeDelta>::from_v_2(Self::DELAY_WHILE_CONCURRENT_SWEEPING_MAKES_PROGRESS),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn sweep_for_low_priority_task(this: *mut Self, max_duration: TimeDelta) {
        (*this).low_priority_task_ran = true;
        match Self::sweep_in_foreground_task_impl(this, max_duration, StatsCollectorScopeId::SweepInLowPriorityTask) {
            SweepResult::FullyDone => {}
            SweepResult::InProgress => {
                // More work to do. Continue sweeping with low priority.
                Self::schedule_low_priority_incremental_sweeping(this, optional::<TimeDelta>::new());
            }
            SweepResult::MainThreadDoneConcurrentInProgress => {
                Self::schedule_low_priority_incremental_sweeping(
                    this,
                    optional::<TimeDelta>::from_v_2(Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn sweep_for_large_allocation(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        // Bail out if there's no empty large pages that could be freed and be
        // reused for a large allocation.
        if ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*this).empty_large_pages.swept_unfinalized_pages)
            && ThreadSafeStack::<*mut BasePage>::is_empty(&raw const (*this).empty_large_pages.unswept_pages)
        {
            return false;
        }
        let _incremental_sweep_scope =
            rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new((*this).stats_collector, StatsCollectorScopeId::IncrementalSweep));
        let _sweep_on_allocation_scope =
            rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new((*this).stats_collector, StatsCollectorScopeId::SweepOnAllocation));
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(this));
        let deadline = TimeTicks::now().base.add(max_duration);
        let mut finalizer = SweepFinalizer::new(
            (*this).platform,
            (*this).stats_collector,
            space,
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        // Check empty pages first. Try to just finalize a page without sweeping.
        // If there's a single page in there we will use it.
        if SweepFinalizer::finalize_with_deadline_and_size(
            &raw mut finalizer,
            StatsCollectorScopeId::SweepFinalizeEmptyPages,
            &raw mut (*this).empty_large_pages,
            deadline,
            size,
        ) {
            return true;
        }
        let mut sweeper = MutatorThreadSweeper::new(
            RawHeap::heap((*this).heap),
            (*this).platform,
            (*this).stats_collector,
            space,
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        // Sweeping an empty page in case there's nothing with finalizers. If
        // there's a single page in there we will use it.
        if MutatorThreadSweeper::sweep_with_deadline_and_size(
            &raw mut sweeper,
            StatsCollectorScopeId::SweepEmptyPages,
            &raw mut (*this).empty_large_pages,
            deadline,
            size,
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn sweep_for_normal_allocation(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        if (*this).unused_destroyed_normal_pages > 0 && NormalPageMemoryPool::pooled((*this).page_pool) > 0 {
            (*this).unused_destroyed_normal_pages = (*this).unused_destroyed_normal_pages.wrapping_sub(1);
            // Destroyed pages during sweeping in tasks are generally sitting in the
            // page pool and can be reused without increasing memory footprint.
            return false;
        }
        let space_state = VectorSweepingState::index(&raw mut (*this).space_states, BaseSpace::index(space));
        // Bail out if there's no empty pages and no pages to be processed for the
        // specific space at this moment.
        if ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*this).empty_normal_pages.swept_unfinalized_pages)
            && ThreadSafeStack::<*mut BasePage>::is_empty(&raw const (*this).empty_normal_pages.unswept_pages)
            && ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*space_state).swept_unfinalized_pages)
            && ThreadSafeStack::<*mut BasePage>::is_empty(&raw const (*space_state).unswept_pages)
        {
            return false;
        }
        let _incremental_sweep_scope =
            rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new((*this).stats_collector, StatsCollectorScopeId::IncrementalSweep));
        let _sweep_on_allocation_scope =
            rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new((*this).stats_collector, StatsCollectorScopeId::SweepOnAllocation));
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(this));
        let deadline = TimeTicks::now().base.add(max_duration);
        let mut finalizer = SweepFinalizer::new(
            (*this).platform,
            (*this).stats_collector,
            space,
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Return,
        );
        // Check empty pages first. Try to just finalize a page without sweeping.
        // If there's a single page in there we will use it.
        if SweepFinalizer::finalize_with_deadline_and_size(
            &raw mut finalizer,
            StatsCollectorScopeId::SweepFinalizeEmptyPages,
            &raw mut (*this).empty_normal_pages,
            deadline,
            size,
        ) {
            return true;
        }
        let mut sweeper = MutatorThreadSweeper::new(
            RawHeap::heap((*this).heap),
            (*this).platform,
            (*this).stats_collector,
            space,
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Return,
        );
        // Sweeping an empty page in case there's nothing with finalizers. If
        // there's a single page in there we will use it.
        if MutatorThreadSweeper::sweep_with_deadline_and_size(
            &raw mut sweeper,
            StatsCollectorScopeId::SweepEmptyPages,
            &raw mut (*this).empty_normal_pages,
            deadline,
            size,
        ) {
            return true;
        }
        // Process unfinalized non-empty pages as finalizing a page is generally
        // faster than sweeping.
        if SweepFinalizer::finalize_with_deadline_and_size(
            &raw mut finalizer,
            StatsCollectorScopeId::SweepFinalizeSweptPages,
            space_state,
            deadline,
            size,
        ) {
            return true;
        }
        // Then, if no matching slot is found in the unfinalized pages, search the
        // unswept page. This also helps out the concurrent sweeper.
        if MutatorThreadSweeper::sweep_with_deadline_and_size(
            &raw mut sweeper,
            StatsCollectorScopeId::SweepPages,
            space_state,
            deadline,
            size,
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn sweep_for_allocation_if_running(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        if !(*this).is_in_progress {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if (*this).is_sweeping_on_mutator_thread {
            return false;
        }
        if BaseSpace::is_large(space) {
            Self::sweep_for_large_allocation(this, space, size, max_duration)
        } else {
            Self::sweep_for_normal_allocation(this, space, size, max_duration)
        }
    }

    #[inline]
    pub unsafe fn finish_if_running(this: *mut Self) -> bool {
        if !(*this).is_in_progress {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if (*this).is_sweeping_on_mutator_thread {
            return false;
        }
        {
            rt::scoped!(OptionalInternalScope, stats_scope = OptionalInternalScope::new());
            if !matches!((*this).config.sweeping_type, HeapSweepingType::Atomic) {
                OptionalInternalScope::emplace_0_move::<*mut StatsCollector, StatsCollectorScopeId>(
                    &raw mut stats_scope,
                    &raw const (*this).stats_collector,
                    &mut StatsCollectorScopeId::IncrementalSweep,
                );
            }
            let _inner_scope =
                rt::scoped(<StatsCollectorInternalScope<
                    { TraceCategory::Enabled as u32 },
                    { ScopeContext::MutatorThread as u32 },
                >>::new((*this).stats_collector, StatsCollectorScopeId::SweepFinish));
            if (*this).concurrent_sweeper_handle.to_bool()
                && {
                    let object = (*this).concurrent_sweeper_handle.arrow();
                    ((**(object as *const *const JobHandleVtable)).is_valid)(object)
                }
                && {
                    let object = (*this).concurrent_sweeper_handle.arrow() as *const JobHandle;
                    ((**(object as *const *const JobHandleVtable)).update_priority_enabled)(object)
                }
            {
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).update_priority)(
                    object,
                    BACKGROUND_BOOSTED_PRIORITY as u8,
                );
            }
            Self::finish(this);
        }
        Self::notify_done(this);
        true
    }

    #[inline]
    pub unsafe fn is_concurrent_sweeping_done(this: *const Self) -> bool {
        !(*this).concurrent_sweeper_handle.to_bool()
            || !{
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
            || !{
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_active)(object)
            }
    }

    #[inline]
    pub unsafe fn finish_if_out_of_work(this: *mut Self) {
        if !(*this).is_in_progress || (*this).is_sweeping_on_mutator_thread {
            return;
        }
        // We only finish through this method if concurrent sweeping is enabled but
        // not running anymore. All other paths finish sweeping through incremental
        // steps.
        if !(*this).concurrent_sweeper_handle.to_bool()
            || !{
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
            || {
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_active)(object)
            }
        {
            return;
        }
        // At this point we know that the concurrent sweeping task has run
        // out-of-work: all pages are swept. The main thread still needs to finalize
        // swept pages.
        if any_of_3::<__wrap_iter<*mut SweepingState>, FinishIfOutOfWorkClosure, *mut SweepingState>(
            VectorSweepingState::begin(&raw mut (*this).space_states),
            VectorSweepingState::end(&raw mut (*this).space_states),
            FinishIfOutOfWorkClosure { _empty: 0 },
        ) {
            return;
        }
        if !ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*this).empty_normal_pages.swept_unfinalized_pages)
            || !ThreadSafeStack::<SweptPageState>::is_empty(
                &raw const (*this).empty_large_pages.swept_unfinalized_pages,
            )
        {
            return;
        }
        // All pages have also been finalized. Finalizing pages likely occurred on
        // allocation, in which sweeping is not finalized even though all work is
        // done.
        {
            let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                (*this).stats_collector, StatsCollectorScopeId::SweepFinishIfOutOfWork
            ));
            Self::finalize_sweep(this);
        }
        Self::notify_done(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishIfOutOfWorkClosure {
    pub _empty: u8,
}

impl FinishIfOutOfWorkClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, state: *const SweepingState) -> bool {
        !ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*state).swept_unfinalized_pages)
    }
}

impl SweeperImpl {
    #[inline]
    pub unsafe fn finish(this: *mut Self) {
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(this));
        // First, call finalizers on the mutator thread. This is just an
        // optimization as we need to call finalizers after sweeping as well. It
        // allows to spend the time in the concurrent sweeper for actual sweeping.
        let mut finalizer = SweepFinalizer::new(
            (*this).platform,
            (*this).stats_collector,
            *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        SweepFinalizer::finalize(&raw mut finalizer, &raw mut (*this).space_states);
        SweepFinalizer::finalize_sweeping_state(&raw mut finalizer, &raw mut (*this).empty_normal_pages);
        SweepFinalizer::finalize_sweeping_state(&raw mut finalizer, &raw mut (*this).empty_large_pages);
        // Then, help out the concurrent thread.
        let mut sweeper = MutatorThreadSweeper::new(
            RawHeap::heap((*this).heap),
            (*this).platform,
            (*this).stats_collector,
            *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        MutatorThreadSweeper::sweep(&raw mut sweeper, &raw mut (*this).space_states);
        MutatorThreadSweeper::sweep_sweeping_state(&raw mut sweeper, &raw mut (*this).empty_normal_pages);
        MutatorThreadSweeper::sweep_sweeping_state(&raw mut sweeper, &raw mut (*this).empty_large_pages);
        // There's nothing left to sweep here for the main thread. The concurrent
        // sweeper may still sweep pages and create pages to be finalized after
        // joining the job.
        Self::finalize_sweep(this);
    }

    #[inline]
    pub unsafe fn finalize_sweep(this: *mut Self) {
        // Synchronize with the concurrent sweeper and call remaining finalizers.
        Self::synchronize_and_finalize_concurrent_and_incremental_sweeping(this);
        // Clear space taken up by sweeper metadata.
        VectorSweepingState::clear_2(&raw mut (*this).space_states);
        (*this).is_in_progress = false;
        (*this).notify_done_pending = true;
        (*this).unused_destroyed_normal_pages = 0;
    }

    #[inline]
    pub unsafe fn notify_done(this: *mut Self) {
        (*this).notify_done_pending = false;
        StatsCollector::notify_sweeping_completed((*this).stats_collector, (*this).config.sweeping_type);
        if matches!((*this).config.free_memory_handling, FreeMemoryHandling::ReleaseMemory) {
            PageBackend::release_pooled_pages(HeapBase::page_backend(RawHeap::heap((*this).heap)));
        }
    }

    #[inline]
    pub unsafe fn wait_for_concurrent_sweeping_for_testing(this: *mut Self) {
        if (*this).concurrent_sweeper_handle.to_bool() {
            let object = (*this).concurrent_sweeper_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }

    #[inline]
    pub unsafe fn is_sweeping_on_mutator_thread(this: *const Self) -> bool { (*this).is_sweeping_on_mutator_thread }

    #[inline]
    pub unsafe fn is_sweeping_in_progress(this: *const Self) -> bool { (*this).is_in_progress }

    #[inline]
    pub unsafe fn perform_sweep_on_mutator_thread(
        this: *mut Self,
        max_duration: TimeDelta,
        internal_scope_id: StatsCollectorScopeId,
        sweeping_mode: MutatorThreadSweepingMode,
    ) -> bool {
        if !(*this).is_in_progress {
            return true;
        }
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(this));
        {
            let _stats_scope =
                rt::scoped(<StatsCollectorInternalScope<
                    { TraceCategory::Enabled as u32 },
                    { ScopeContext::MutatorThread as u32 },
                >>::new((*this).stats_collector, StatsCollectorScopeId::IncrementalSweep));
            let mut sweeper = MutatorThreadSweeper::new(
                RawHeap::heap((*this).heap),
                (*this).platform,
                (*this).stats_collector,
                *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
                &raw mut (*this).unused_destroyed_normal_pages,
                (*this).config.free_memory_handling,
                EmptyPageHandling::Destroy,
            );
            {
                let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                    { TraceCategory::Enabled as u32 },
                    { ScopeContext::MutatorThread as u32 },
                >>::new_str::<*const i8>(
                    (*this).stats_collector,
                    internal_scope_id,
                    c"max_duration_ms".as_ptr(),
                    TimeDelta::in_milliseconds_f(&raw const max_duration),
                    c"sweeping_mode".as_ptr(),
                    to_string(sweeping_mode),
                ));
                let deadline = TimeTicks::now().base.add(max_duration);
                if !MutatorThreadSweeper::finalize_and_sweep_with_deadline(
                    &raw mut sweeper,
                    StatsCollectorScopeId::SweepFinalizeEmptyPages,
                    &raw mut (*this).empty_normal_pages,
                    deadline,
                    sweeping_mode,
                ) {
                    return false;
                }
                for state in rt::each(
                    VectorSweepingState::begin(&raw mut (*this).space_states).__i,
                    VectorSweepingState::end(&raw mut (*this).space_states).__i,
                ) {
                    if !MutatorThreadSweeper::finalize_and_sweep_with_deadline(
                        &raw mut sweeper,
                        StatsCollectorScopeId::SweepFinalizeSweptPages,
                        state,
                        deadline,
                        sweeping_mode,
                    ) {
                        return false;
                    }
                }
                if !MutatorThreadSweeper::finalize_and_sweep_with_deadline(
                    &raw mut sweeper,
                    StatsCollectorScopeId::SweepFinalizeEmptyPages,
                    &raw mut (*this).empty_large_pages,
                    deadline,
                    sweeping_mode,
                ) {
                    return false;
                }
                if !matches!(sweeping_mode, MutatorThreadSweepingMode::All) {
                    return false;
                }
            }
            Self::finalize_sweep(this);
        }
        Self::notify_done(this);
        true
    }

    #[inline]
    pub unsafe fn add_mutator_thread_sweeping_observer(
        this: *mut Self,
        observer: *mut SweepingOnMutatorThreadObserver,
    ) {
        VectorSweepingOnMutatorThreadObserver::push_back(&raw mut (*this).mutator_thread_sweeping_observers, observer);
    }

    #[inline]
    pub unsafe fn remove_mutator_thread_sweeping_observer(
        this: *mut Self,
        observer: *mut SweepingOnMutatorThreadObserver,
    ) {
        let it = find_ptr___wrap_iter_2::<
            *mut *mut SweepingOnMutatorThreadObserver,
            *mut SweepingOnMutatorThreadObserver,
            *mut SweepingOnMutatorThreadObserver,
        >(
            VectorSweepingOnMutatorThreadObserver::begin(&raw mut (*this).mutator_thread_sweeping_observers),
            VectorSweepingOnMutatorThreadObserver::end(&raw mut (*this).mutator_thread_sweeping_observers),
            &raw const observer,
        );
        VectorSweepingOnMutatorThreadObserver::erase_ptr___wrap_iter(
            &raw mut (*this).mutator_thread_sweeping_observers,
            __wrap_iter::<*const *mut SweepingOnMutatorThreadObserver>::from_ptr(it),
        );
    }
}

impl IncrementalSweepTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SingleThreadedHandle::destroy(&raw mut (*this).handle);
        Task::destroy(this as *mut Task);
    }
}

pub static INCREMENTAL_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalSweepTaskVtable {
            destroy: IncrementalSweepTask::destroy,
            delete: |p0| unsafe {
                IncrementalSweepTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: IncrementalSweepTask::run,
        },
    },));

impl SweeperImpl {
    pub const DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS: TimeDelta = TimeDelta { delta: 100000 };

    pub const DELAY_WHILE_CONCURRENT_SWEEPING_MAKES_PROGRESS: TimeDelta = TimeDelta { delta: 5000 };

    /// We use a small delay here to allow lower priority tasks to interrupt
    /// sweeping and take over.
    pub const DELAY_FOR_REGULAR_PRIORITY_SWEEPING: TimeDelta = TimeDelta { delta: 1000 };

    #[inline]
    pub unsafe fn sweep_in_foreground_task_impl(
        this: *mut Self,
        mut max_duration: TimeDelta,
        scope: StatsCollectorScopeId,
    ) -> SweepResult {
        // First round of sweeping.
        let mut concurrent_sweep_complete = Self::is_concurrent_sweeping_done(this);
        let start = TimeTicks::now();
        let mut main_thread_sweep_complete = Self::perform_sweep_on_mutator_thread(
            this,
            max_duration,
            scope,
            if concurrent_sweep_complete {
                MutatorThreadSweepingMode::All
            } else {
                MutatorThreadSweepingMode::OnlyFinalizers
            },
        );
        if main_thread_sweep_complete && !concurrent_sweep_complete && Self::is_concurrent_sweeping_done(this) {
            // Concurrent sweeping finished while processing the first round. Use the
            // left over time for a second round to avoid scheduling another task.
            TimeDelta::sub_assign(&raw mut max_duration, TimeTicks::now().base.sub(start));
            if gt_strong_ordering_2(
                max_duration.cmp(TimeDelta::from_milliseconds(0)),
                CmpUnspecifiedParam { _empty: 0 },
            ) {
                concurrent_sweep_complete = true;
                main_thread_sweep_complete =
                    Self::perform_sweep_on_mutator_thread(this, max_duration, scope, MutatorThreadSweepingMode::All);
            }
        }
        if main_thread_sweep_complete {
            if !concurrent_sweep_complete {
                return SweepResult::MainThreadDoneConcurrentInProgress;
            } else {
                check!(!(*this).is_in_progress, c"!is_in_progress_");
                return SweepResult::FullyDone;
            }
        }
        SweepResult::InProgress
    }

    #[inline]
    pub unsafe fn schedule_incremental_sweeping(this: *mut Self, delay: optional<TimeDelta>) {
        if !(*this).foreground_task_runner.to_bool() {
            return;
        }
        (*this).low_priority_task_ran = false;
        SingleThreadedHandle::cancel_if_non_empty(&raw mut (*this).incremental_sweeper_handle);
        SingleThreadedHandle::assign_move(
            &raw mut (*this).incremental_sweeper_handle,
            &mut rt::scoped(IncrementalSweepTask::post(
                this,
                &raw const (*this).foreground_task_runner,
                FOREGROUND_REGULAR_PRIORITY,
                delay,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn schedule_low_priority_incremental_sweeping(this: *mut Self, delay: optional<TimeDelta>) {
        if !(*this).low_priority_foreground_task_runner.to_bool() {
            return;
        }
        SingleThreadedHandle::cancel_if_non_empty(&raw mut (*this).incremental_sweeper_low_priority_handle);
        SingleThreadedHandle::assign_move(
            &raw mut (*this).incremental_sweeper_low_priority_handle,
            &mut rt::scoped(IncrementalSweepTask::post(
                this,
                &raw const (*this).low_priority_foreground_task_runner,
                FOREGROUND_LOW_PRIORITY,
                delay,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn schedule_concurrent_sweeping(this: *mut Self) {
        UniquePtrJobHandle::assign_move::<(), ()>(
            &raw mut (*this).concurrent_sweeper_handle,
            &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).post_job)(
                (*this).platform,
                BACKGROUND_REGULAR_PRIORITY as u8,
                rt::same_bytes(UniquePtrJobTask::from_unique_ptr::<UniquePtrConcurrentSweepTask, ConcurrentSweepTask>(
                    &mut rt::scoped(make_unique::<ConcurrentSweepTask>(ConcurrentSweepTask::new(
                        (*this).platform,
                        RawHeap::heap((*this).heap),
                        &raw mut (*this).space_states,
                        &raw mut (*this).empty_normal_pages,
                        &raw mut (*this).empty_large_pages,
                        (*this).config.free_memory_handling,
                    )))
                    .0,
                )),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn cancel_all_sweeping_tasks(this: *mut Self) {
        if (*this).incremental_sweeper_handle.to_bool() {
            SingleThreadedHandle::cancel(&raw mut (*this).incremental_sweeper_handle);
        }
        if (*this).incremental_sweeper_low_priority_handle.to_bool() {
            SingleThreadedHandle::cancel(&raw mut (*this).incremental_sweeper_low_priority_handle);
        }
        if (*this).concurrent_sweeper_handle.to_bool() && {
            let object = (*this).concurrent_sweeper_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        } {
            let object = (*this).concurrent_sweeper_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }

    #[inline]
    pub unsafe fn synchronize_and_finalize_concurrent_and_incremental_sweeping(this: *mut Self) {
        // The precondition for this call is that actual sweeping is done. So all
        // that's left is potentially invoking finalizers.

        Self::cancel_all_sweeping_tasks(this);
        let mut finalizer = SweepFinalizer::new(
            (*this).platform,
            (*this).stats_collector,
            *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
            &raw mut (*this).unused_destroyed_normal_pages,
            (*this).config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        SweepFinalizer::finalize(&raw mut finalizer, &raw mut (*this).space_states);
        SweepFinalizer::finalize_sweeping_state(&raw mut finalizer, &raw mut (*this).empty_normal_pages);
        SweepFinalizer::finalize_sweeping_state(&raw mut finalizer, &raw mut (*this).empty_large_pages);
    }
}

impl collection_barrier::Construct<HeapBase> for SweeperImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut HeapBase) { SweeperImpl::construct(this, heap) }
}

impl Destroy<(), (), (), 0, 0, 0> for SweeperImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SweeperImpl::destroy(this) }
}

impl builder::Call<SweepingState> for FinishIfOutOfWorkClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, state: *const SweepingState) -> bool {
        FinishIfOutOfWorkClosure::call(this, state)
    }
}

impl Sweeper {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap = heap;
        (*this).impl_ = make_unique_4::<HeapBase, SweeperImpl>(heap);
    }

    pub unsafe fn destroy(this: *mut Self) { UniquePtrSweeperImpl::destroy_2::<()>(&raw mut (*this).impl_); }

    /// Starts sweeping. Assumes that the heap holds no linear allocation buffers.
    /// Will not finish sweeping in case SweepingConfig::sweeping_type is
    /// SweepingType::Atomic but rely on the caller to finish sweeping
    /// immediately.
    pub unsafe fn start(this: *mut Self, config: SweepingConfig) { SweeperImpl::start((*this).impl_.arrow(), config); }

    /// Returns true when sweeping was finished and false if it was not running or
    /// couldn't be finished due to being a recursive sweep call.
    pub unsafe fn finish_if_running(this: *mut Self) -> bool { SweeperImpl::finish_if_running((*this).impl_.arrow()) }

    pub unsafe fn finish_if_out_of_work(this: *mut Self) { SweeperImpl::finish_if_out_of_work((*this).impl_.arrow()); }

    pub unsafe fn wait_for_concurrent_sweeping_for_testing(this: *mut Self) {
        SweeperImpl::wait_for_concurrent_sweeping_for_testing((*this).impl_.arrow());
    }

    /// sweep_for_allocation_if_running sweeps the given `space` until a slot that can
    /// fit an allocation of `min_wanted_size` bytes is found. Returns true if a
    /// slot was found. Aborts after `max_duration`.
    pub unsafe fn sweep_for_allocation_if_running(
        this: *mut Self,
        space: *mut BaseSpace,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        SweeperImpl::sweep_for_allocation_if_running((*this).impl_.arrow(), space, size, max_duration)
    }

    pub unsafe fn is_sweeping_on_mutator_thread(this: *const Self) -> bool {
        SweeperImpl::is_sweeping_on_mutator_thread((*this).impl_.arrow())
    }

    pub unsafe fn is_sweeping_in_progress(this: *const Self) -> bool {
        SweeperImpl::is_sweeping_in_progress((*this).impl_.arrow())
    }

    /// Assist with sweeping. Returns true if sweeping is done.
    pub unsafe fn perform_sweep_on_mutator_thread(
        this: *mut Self,
        max_duration: TimeDelta,
        scope_id: StatsCollectorScopeId,
    ) -> bool {
        SweeperImpl::perform_sweep_on_mutator_thread(
            (*this).impl_.arrow(),
            max_duration,
            scope_id,
            MutatorThreadSweepingMode::All,
        )
    }
}

impl SweepingOnMutatorThreadObserver {
    pub unsafe fn construct(this: *mut Self, sweeper: *mut Sweeper) {
        (*this).vptr = &raw const SWEEPING_ON_MUTATOR_THREAD_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).sweeper = sweeper;
        SweeperImpl::add_mutator_thread_sweeping_observer((*(*this).sweeper).impl_.arrow(), this);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const SWEEPING_ON_MUTATOR_THREAD_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        SweeperImpl::remove_mutator_thread_sweeping_observer((*(*this).sweeper).impl_.arrow(), this);
    }
}
