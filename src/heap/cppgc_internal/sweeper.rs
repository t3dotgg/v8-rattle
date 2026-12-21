// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/sweeper.cc, src/heap/cppgc-internal/sweeper.h

use std::ptr;
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::internal::member_storage::CageBaseGlobal;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, PageAllocator, Task, TaskPriority, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, any_of_ptr, find_if_wrap_iter_ptr, find_wrap_iter, sort_with_comp_2};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, lt_strong_ordering_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseInternalScope, OptionalSweptPageState, optional, optional_2, optional_3,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_169_VALUE, SOURCE_LOCATION_IMPL_618_VALUE, source_location};
use crate::lib::vector::{SpaceStates, vector};
use crate::src::base::logging::{check, check_eq, check_implies, check_not_null, unreachable, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::memory::make_unique_sweeper_impl;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::{AccessMode, FREE_LIST_ENTRY_SIZE};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, StickyBits};
use crate::src::heap::cppgc_internal::heap_config::{CompactableSpaceHandling, FreeMemoryHandling, SweepingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::memory::{check_memory_is_inaccessible_is_noop, set_memory_inaccessible};
use crate::src::heap::cppgc_internal::page_memory::NormalPageMemoryPool;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, InternalScope, ScopeContext, StatsCollector, StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};
use crate::src::heap::cppgc_js::cpp_heap::SweepingOnMutatorThreadForGlobalHandlesObserver;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sweeper {
    pub heap: Ptr<HeapBase>,
    pub impl_: unique_ptr<SweeperImpl, default_delete<SweeperImpl>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingOnMutatorThreadObserver {
    pub vptr: Ptr<rt::Table>,
    pub sweeper: Ptr<Sweeper>,
}

impl SweepingOnMutatorThreadObserver {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SweepingOnMutatorThreadObserverVtable>>()).delete)(self.p().raw())
    }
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
        type_info: ptr::null(),
        slots: SweepingOnMutatorThreadObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub unsafe fn check(&self) -> bool {
        self.m().count = self.count.wrapping_add(1);
        self.count % Self::INTERVAL == 0
            && lt_strong_ordering_2(self.end.cmp(TimeTicks::now().base), CmpUnspecifiedParam { _empty: 0 })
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
pub unsafe fn to_string(sweeping_mode: MutatorThreadSweepingMode) -> Ptr<i8> {
    match sweeping_mode {
        MutatorThreadSweepingMode::All => c"all".p(),
        MutatorThreadSweepingMode::OnlyFinalizers => c"only-finalizers".p(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeHandlerBase {
    pub vptr: Ptr<rt::Table>,
}

impl FreeHandlerBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(FREE_HANDLER_BASE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FreeHandlerBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn free_free_list(&self, unfinalized_free_list: Ptr<vector<FreeListBlock, allocator<FreeListBlock>>>) {
        ((*self.p().cast::<Ptr<FreeHandlerBaseVtable>>()).free_free_list)(self.p().raw(), unfinalized_free_list.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeHandlerBaseVtable {
    pub destroy: unsafe fn(*mut FreeHandlerBase),
    pub delete: unsafe fn(*mut FreeHandlerBase),
    pub free_free_list: unsafe fn(*mut FreeHandlerBase, *mut vector<FreeListBlock, allocator<FreeListBlock>>),
}

pub static FREE_HANDLER_BASE_VTABLE: rt::Const<(rt::VTable<FreeHandlerBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FreeHandlerBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        free_free_list: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardingFreeHandler {
    pub base: FreeHandlerBase,
    pub page_allocator: Ptr<PageAllocator>,
    pub free_list: Ptr<FreeList>,
    pub page: Ptr<BasePage>,
}

rt::derives!(DiscardingFreeHandler, base: FreeHandlerBase);

impl DiscardingFreeHandler {
    #[inline]
    pub unsafe fn destroy(&self) { FreeHandlerBase::destroy(self); }

    #[inline]
    pub unsafe fn new(page_allocator: Ptr<PageAllocator>, free_list: Ptr<FreeList>, page: Ptr<BasePage>) -> Self {
        let mut this = Self { base: FreeHandlerBase::new(), page_allocator, free_list, page };
        this.vptr = Ptr::new(rt::table!(DISCARDING_FREE_HANDLER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(&self, block: FreeListBlock) {
        let unused_range = self.free_list.add_returning_unused_bounds(block);
        let aligned_begin_unused =
            round_up_usize(unused_range.first.raw() as usize, self.page_allocator.commit_page_size() as isize);
        let aligned_end_unused =
            round_down_usize(unused_range.second.raw() as usize, self.page_allocator.commit_page_size() as isize);
        if aligned_begin_unused < aligned_end_unused {
            let discarded_size = aligned_end_unused.wrapping_sub(aligned_begin_unused);
            self.page_allocator.dyn_discard_system_pages(
                Ptr::new(aligned_begin_unused as *mut rt::c_void),
                aligned_end_unused.wrapping_sub(aligned_begin_unused),
            );
            self.page.increment_discarded_memory(discarded_size);
            self.page.space().raw_heap().heap().stats_collector().increment_discarded_memory(discarded_size);
        }
    }

    #[inline]
    pub unsafe fn free_free_list(&self, unfinalized_free_list: Ptr<vector<FreeListBlock, allocator<FreeListBlock>>>) {
        for entry in rt::values(unfinalized_free_list.begin_mut().__i, unfinalized_free_list.end_mut().__i) {
            self.free(entry);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardingFreeHandlerVtable {
    pub destroy: unsafe fn(*mut DiscardingFreeHandler),
    pub delete: unsafe fn(*mut DiscardingFreeHandler),
    pub free_free_list: unsafe fn(*mut DiscardingFreeHandler, *mut vector<FreeListBlock, allocator<FreeListBlock>>),
}

pub static DISCARDING_FREE_HANDLER_VTABLE: rt::Const<(rt::VTable<DiscardingFreeHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiscardingFreeHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            free_free_list: |p0, p1| unsafe { (*p0).free_free_list(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularFreeHandler {
    pub base: FreeHandlerBase,
    pub free_list: Ptr<FreeList>,
}

rt::derives!(RegularFreeHandler, base: FreeHandlerBase);

impl RegularFreeHandler {
    #[inline]
    pub unsafe fn destroy(&self) { FreeHandlerBase::destroy(self); }

    #[inline]
    pub unsafe fn new(page_allocator: Ptr<PageAllocator>, free_list: Ptr<FreeList>, page: Ptr<BasePage>) -> Self {
        let mut this = Self { base: FreeHandlerBase::new(), free_list };
        this.vptr = Ptr::new(rt::table!(REGULAR_FREE_HANDLER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn free(&self, block: FreeListBlock) { (*self.free_list).add(block); }

    #[inline]
    pub unsafe fn free_free_list(&self, unfinalized_free_list: Ptr<vector<FreeListBlock, allocator<FreeListBlock>>>) {
        for entry in rt::values(unfinalized_free_list.begin_mut().__i, unfinalized_free_list.end_mut().__i) {
            self.free(entry);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularFreeHandlerVtable {
    pub destroy: unsafe fn(*mut RegularFreeHandler),
    pub delete: unsafe fn(*mut RegularFreeHandler),
    pub free_free_list: unsafe fn(*mut RegularFreeHandler, *mut vector<FreeListBlock, allocator<FreeListBlock>>),
}

pub static REGULAR_FREE_HANDLER_VTABLE: rt::Const<(rt::VTable<RegularFreeHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegularFreeHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            free_free_list: |p0, p1| unsafe { (*p0).free_free_list(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeStack<T> {
    pub mutex: Mutex,
    pub vector: vector<T, allocator<T>>,
    pub is_empty: AtomicBool,
}

impl ThreadSafeStack<SweptPageState> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.vector.destroy_2();
        self.mutex.destroy();
    }

    #[inline]
    pub unsafe fn push(&self, t: Ptr<SweptPageState>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.vector.push_back_move_2(t);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_empty, false, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn pop(&self, ret: Ptr<OptionalSweptPageState>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.vector.empty() {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_empty, true, MEMORY_ORDER_RELAXED);
            ret.construct_from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(top = SweptPageState::construct_move(self.vector.back_mut()));
        self.vector.pop_back_2();
        // std::move is redundant but is needed to avoid the bug in gcc-7.
        ret.construct_from_value(top);
    }
}

impl ThreadSafeStack<Ptr<BasePage>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.vector.destroy();
        self.mutex.destroy();
    }

    #[inline]
    pub unsafe fn push(&self, t: Ptr<BasePage>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.vector.push_back_move(t);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_empty, false, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn pop(&self) -> optional_2<Ptr<BasePage>> {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.vector.empty() {
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_empty, true, MEMORY_ORDER_RELAXED);
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let top = *self.vector.back_mut();
        self.vector.pop_back();
        // std::move is redundant but is needed to avoid the bug in gcc-7.
        optional_2::from_value(top)
    }

    #[inline]
    pub unsafe fn insert(&self, begin: __wrap_iter<Ptr<Ptr<BasePage>>>, end: __wrap_iter<Ptr<Ptr<BasePage>>>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.vector.insert_copy_with_last(__wrap_iter::from_ptr(self.vector.end_mut()), begin, end);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_empty, false, MEMORY_ORDER_RELAXED);
    }
}

impl<T: Copy> ThreadSafeStack<T> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().vector = vector::<T, allocator<T>>::new();
        self.m().is_empty = AtomicBool::from_value(true);
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.is_empty.load(MEMORY_ORDER_RELAXED) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingState {
    pub unswept_pages: ThreadSafeStack<Ptr<BasePage>>,
    pub swept_unfinalized_pages: ThreadSafeStack<SweptPageState>,
}

impl SweepingState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.unswept_pages.construct();
        self.swept_unfinalized_pages.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.swept_unfinalized_pages.destroy();
        self.unswept_pages.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweptPageState {
    pub page: Ptr<BasePage>,
    /// The list of unfinalized objects may be extremely big. To save on space,
    /// if cage is enabled, the list of unfinalized objects is stored inlined in
    /// HeapObjectHeader.
    pub unfinalized_objects_head: Ptr<HeapObjectHeader>,
    pub cached_free_list: FreeList,
    pub unfinalized_free_list: vector<FreeListBlock, allocator<FreeListBlock>>,
    pub is_empty: bool,
    pub largest_new_free_list_entry: usize,
}

impl rt::Destroy for SweptPageState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SweptPageState) { SweptPageState::destroy(&*this) }
}

impl SweptPageState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().page = Ptr::null();
        self.m().unfinalized_objects_head = Ptr::null();
        self.cached_free_list.construct();
        self.m().unfinalized_free_list = vector::<FreeListBlock, allocator<FreeListBlock>>::new();
        self.m().is_empty = false;
        self.m().largest_new_free_list_entry = 0;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().page = other.page;
        self.m().unfinalized_objects_head = other.unfinalized_objects_head;
        self.cached_free_list.construct_move(other.cached_free_list.p());
        self.m().unfinalized_free_list = vector::new_move(other.unfinalized_free_list.p());
        self.m().is_empty = other.is_empty;
        self.m().largest_new_free_list_entry = other.largest_new_free_list_entry;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.unfinalized_free_list.destroy(); }
}

pub unsafe fn sticky_unmark(header: Ptr<HeapObjectHeader>, sticky_bits: StickyBits) {
    // Young generation in Oilpan uses sticky mark bits.
    if matches!(sticky_bits, StickyBits::Disabled) {
        header.unmark::<{ AccessMode::Atomic as u8 }>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderBase {
    pub result: InlinedFinalizationBuilderBaseResultType,
}

impl InlinedFinalizationBuilderBase {
    #[inline]
    pub unsafe fn construct(&self) { self.result.construct(); }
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
    pub unsafe fn construct(&self) {
        self.m().is_empty = false;
        self.m().largest_new_free_list_entry = 0;
        self.free_list.construct();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().is_empty = other.is_empty;
        self.m().largest_new_free_list_entry = other.largest_new_free_list_entry;
        self.free_list.construct_move(other.free_list.p());
    }
}

/// Builder that finalizes objects and defers freelist merging until sweeping is
/// done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilder<FreeHandler> {
    pub base_free_handler: FreeHandler,
    pub base_inlined_finalization_builder_base: InlinedFinalizationBuilderBase,
}

rt::derives!([FreeHandler: Copy] InlinedFinalizationBuilder<FreeHandler>, base_free_handler: FreeHandler);

impl InlinedFinalizationBuilder<DiscardingFreeHandler> {
    #[inline]
    pub unsafe fn destroy(&self) { DiscardingFreeHandler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) {
        self.base_inlined_finalization_builder_base.construct();
        self.m().vptr = Ptr::new(rt::table!(INLINED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE));
        *self.p().cast::<DiscardingFreeHandler>().m() = DiscardingFreeHandler::new(
            page_allocator,
            self.base_inlined_finalization_builder_base.result.free_list.p(),
            page,
        );
        self.m().vptr = Ptr::new(rt::table!(INLINED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE));
    }

    #[inline]
    pub unsafe fn add_free_list_entry(&self, start: Ptr<u8>, size: usize) {
        self.free(FreeListBlock { address: start.cast(), size });
        self.m().base_inlined_finalization_builder_base.result.largest_new_free_list_entry =
            self.base_inlined_finalization_builder_base.result.largest_new_free_list_entry.max(size);
    }
}

impl InlinedFinalizationBuilder<RegularFreeHandler> {
    #[inline]
    pub unsafe fn destroy(&self) { RegularFreeHandler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) {
        self.base_inlined_finalization_builder_base.construct();
        self.m().vptr = Ptr::new(rt::table!(INLINED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE));
        *self.p().cast::<RegularFreeHandler>().m() = RegularFreeHandler::new(
            page_allocator,
            self.base_inlined_finalization_builder_base.result.free_list.p(),
            page,
        );
        self.m().vptr = Ptr::new(rt::table!(INLINED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE));
    }

    #[inline]
    pub unsafe fn add_free_list_entry(&self, start: Ptr<u8>, size: usize) {
        self.free(FreeListBlock { address: start.cast(), size });
        self.m().base_inlined_finalization_builder_base.result.largest_new_free_list_entry =
            self.base_inlined_finalization_builder_base.result.largest_new_free_list_entry.max(size);
    }
}

impl<FreeHandler: Copy> InlinedFinalizationBuilder<FreeHandler> {
    #[inline]
    pub unsafe fn add_finalizer(&self, header: Ptr<HeapObjectHeader>, size: usize) {
        header.finalize();
        set_memory_inaccessible(header.cast(), size);
    }

    #[inline]
    pub unsafe fn get_result(&self, is_empty: bool) -> Ptr<InlinedFinalizationBuilderBaseResultType> {
        self.m().base_inlined_finalization_builder_base.result.is_empty = is_empty;
        self.base_inlined_finalization_builder_base.result.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFinalizationBuilderVtable<FreeHandler> {
    pub destroy: unsafe fn(*mut InlinedFinalizationBuilder<FreeHandler>),
    pub delete: unsafe fn(*mut InlinedFinalizationBuilder<FreeHandler>),
    pub free_free_list:
        unsafe fn(*mut InlinedFinalizationBuilder<FreeHandler>, *mut vector<FreeListBlock, allocator<FreeListBlock>>),
}

pub static INLINED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<InlinedFinalizationBuilderVtable<DiscardingFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InlinedFinalizationBuilderVtable::<DiscardingFreeHandler> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        free_free_list: |p0, p1| unsafe { Ptr::new(p0 as *mut DiscardingFreeHandler).free_free_list(Ptr::new(p1)) },
    },
},));

pub static INLINED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<InlinedFinalizationBuilderVtable<RegularFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InlinedFinalizationBuilderVtable::<RegularFreeHandler> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        free_free_list: |p0, p1| unsafe { Ptr::new(p0 as *mut RegularFreeHandler).free_free_list(Ptr::new(p1)) },
    },
},));

rt::forward!(InlinedFinalizationBuilder<DiscardingFreeHandler> as Construct_2: construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) = Self::construct);
rt::forward!(InlinedFinalizationBuilder<RegularFreeHandler> as Construct_2: construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) = Self::construct);
rt::forward!(InlinedFinalizationBuilder<DiscardingFreeHandler> as AddFreeListEntry_2: add_free_list_entry(&self, start: Ptr<u8>, size: usize) = Self::add_free_list_entry);
rt::forward!(InlinedFinalizationBuilder<RegularFreeHandler> as AddFreeListEntry_2: add_free_list_entry(&self, start: Ptr<u8>, size: usize) = Self::add_free_list_entry);

/// Builder that produces results for deferred processing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationBuilder<FreeHandler> {
    pub base: FreeHandler,
    pub result: SweptPageState,
    pub current_unfinalized: Ptr<HeapObjectHeader>,
    pub found_finalizer: bool,
}

rt::derives!([FreeHandler: Copy] DeferredFinalizationBuilder<FreeHandler>, base: FreeHandler);

impl DeferredFinalizationBuilder<DiscardingFreeHandler> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.result.destroy();
        DiscardingFreeHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) {
        self.m().vptr = Ptr::new(rt::table!(DEFERRED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE));
        *self.p().cast::<DiscardingFreeHandler>().m() =
            DiscardingFreeHandler::new(page_allocator, self.result.cached_free_list.p(), page);
        self.m().vptr = Ptr::new(rt::table!(DEFERRED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE));
        self.result.construct();
        self.m().current_unfinalized = Ptr::null();
        self.m().found_finalizer = false;
        self.m().result.page = page;
    }

    #[inline]
    pub unsafe fn add_free_list_entry(&self, start: Ptr<u8>, size: usize) {
        if self.found_finalizer {
            self.result.unfinalized_free_list.push_back_move(FreeListBlock { address: start.cast(), size });
        } else {
            self.free(FreeListBlock { address: start.cast(), size });
        }
        self.m().result.largest_new_free_list_entry = self.result.largest_new_free_list_entry.max(size);
        self.m().found_finalizer = false;
    }
}

impl DeferredFinalizationBuilder<RegularFreeHandler> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.result.destroy();
        RegularFreeHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) {
        self.m().vptr = Ptr::new(rt::table!(DEFERRED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE));
        *self.p().cast::<RegularFreeHandler>().m() =
            RegularFreeHandler::new(page_allocator, self.result.cached_free_list.p(), page);
        self.m().vptr = Ptr::new(rt::table!(DEFERRED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE));
        self.result.construct();
        self.m().current_unfinalized = Ptr::null();
        self.m().found_finalizer = false;
        self.m().result.page = page;
    }

    #[inline]
    pub unsafe fn add_free_list_entry(&self, start: Ptr<u8>, size: usize) {
        if self.found_finalizer {
            self.result.unfinalized_free_list.push_back_move(FreeListBlock { address: start.cast(), size });
        } else {
            self.free(FreeListBlock { address: start.cast(), size });
        }
        self.m().result.largest_new_free_list_entry = self.result.largest_new_free_list_entry.max(size);
        self.m().found_finalizer = false;
    }
}

impl<FreeHandler: Copy> DeferredFinalizationBuilder<FreeHandler> {
    #[inline]
    pub unsafe fn add_finalizer(&self, header: Ptr<HeapObjectHeader>, size: usize) {
        if header.is_finalizable() {
            if self.current_unfinalized.is_null() {
                // DCHECK_NULL(result.unfinalized_objects_head);
                self.m().current_unfinalized = header;
                self.m().result.unfinalized_objects_head = header;
            } else {
                self.current_unfinalized.set_next_unfinalized(header);
                self.m().current_unfinalized = header;
            }
            self.m().found_finalizer = true;
        } else {
            set_memory_inaccessible(header.cast(), size);
        }
    }

    #[inline]
    pub unsafe fn get_result(&self, is_empty: bool) -> Ptr<SweptPageState> {
        self.m().result.is_empty = is_empty;
        self.result.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredFinalizationBuilderVtable<FreeHandler> {
    pub destroy: unsafe fn(*mut DeferredFinalizationBuilder<FreeHandler>),
    pub delete: unsafe fn(*mut DeferredFinalizationBuilder<FreeHandler>),
    pub free_free_list:
        unsafe fn(*mut DeferredFinalizationBuilder<FreeHandler>, *mut vector<FreeListBlock, allocator<FreeListBlock>>),
}

impl rt::Destroy for DeferredFinalizationBuilder<DiscardingFreeHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredFinalizationBuilder<DiscardingFreeHandler>) {
        DeferredFinalizationBuilder::<DiscardingFreeHandler>::destroy(&*this)
    }
}

pub static DEFERRED_FINALIZATION_BUILDER_DISCARDING_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<DeferredFinalizationBuilderVtable<DiscardingFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeferredFinalizationBuilderVtable::<DiscardingFreeHandler> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        free_free_list: |p0, p1| unsafe { Ptr::new(p0 as *mut DiscardingFreeHandler).free_free_list(Ptr::new(p1)) },
    },
},));

impl rt::Destroy for DeferredFinalizationBuilder<RegularFreeHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredFinalizationBuilder<RegularFreeHandler>) {
        DeferredFinalizationBuilder::<RegularFreeHandler>::destroy(&*this)
    }
}

pub static DEFERRED_FINALIZATION_BUILDER_REGULAR_FREE_HANDLER_VTABLE: rt::Const<(
    rt::VTable<DeferredFinalizationBuilderVtable<RegularFreeHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeferredFinalizationBuilderVtable::<RegularFreeHandler> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        free_free_list: |p0, p1| unsafe { Ptr::new(p0 as *mut RegularFreeHandler).free_free_list(Ptr::new(p1)) },
    },
},));

rt::forward!(DeferredFinalizationBuilder<DiscardingFreeHandler> as Construct: construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) = Self::construct);
rt::forward!(DeferredFinalizationBuilder<RegularFreeHandler> as Construct: construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>) = Self::construct);
rt::forward!(DeferredFinalizationBuilder<DiscardingFreeHandler> as AddFreeListEntry: add_free_list_entry(&self, start: Ptr<u8>, size: usize) = Self::add_free_list_entry);
rt::forward!(DeferredFinalizationBuilder<RegularFreeHandler> as AddFreeListEntry: add_free_list_entry(&self, start: Ptr<u8>, size: usize) = Self::add_free_list_entry);

pub trait Construct_2: Sized {
    unsafe fn construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>);
}

pub trait AddFreeListEntry_2: Sized {
    unsafe fn add_free_list_entry(&self, start: Ptr<u8>, size: usize);
}

pub trait Construct: Sized {
    unsafe fn construct(&self, page: Ptr<BasePage>, page_allocator: Ptr<PageAllocator>);
}

pub trait AddFreeListEntry: Sized {
    unsafe fn add_free_list_entry(&self, start: Ptr<u8>, size: usize);
}

pub unsafe fn sweep_normal_page<T: Copy>(
    ret: Ptr<SweptPageState>,
    page: Ptr<NormalPage>,
    page_allocator: Ptr<PageAllocator>,
    sticky_bits: StickyBits,
) where
    DeferredFinalizationBuilder<T>: rt::Destroy + Construct + AddFreeListEntry,
{
    rt::object!(
        DeferredFinalizationBuilder<T>,
        builder = <DeferredFinalizationBuilder<T> as Construct>::construct(page.cast(), page_allocator)
    );
    let bitmap = page.object_start_bitmap();
    let mut live_bytes: usize = 0;
    let mut start_of_gap = page.payload_start_mut();
    let clear_bit_if_coalesced_entry = {
        let start_of_gap = start_of_gap.p();
        move |address: Ptr<u8>| {
            if address != *start_of_gap {
                // Clear only if not the first freed entry.
                bitmap.clear_bit::<{ AccessMode::Atomic as u8 }>(address);
            } else {
                // Otherwise, set the bit.
                bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(address);
            }
        }
    };
    let mut begin = page.payload_start_mut();
    let end = page.payload_end_mut();
    while begin != end {
        bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(begin);
        let header = begin.cast::<HeapObjectHeader>();
        let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        // Check if this is a free list entry.
        if header.is_free::<{ AccessMode::Atomic as u8 }>() {
            set_memory_inaccessible(header.cast(), FREE_LIST_ENTRY_SIZE.min(size));
            // This prevents memory from being discarded in configurations where
            // `check_memory_is_inaccessible_is_noop()` is false.
            clear_bit_if_coalesced_entry(begin);
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !header.is_marked::<{ AccessMode::Atomic as u8 }>() {
            builder.add_finalizer(header, size);
            clear_bit_if_coalesced_entry(begin);
            begin = begin.add(size);
            continue;
        }
        // The object is alive.
        let header_address = header.cast::<u8>();
        if start_of_gap != header_address {
            let new_free_list_entry_size = rt::ptr_diff(header_address, start_of_gap) as usize;
            <DeferredFinalizationBuilder<T> as AddFreeListEntry>::add_free_list_entry(
                &builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(start_of_gap);
        }
        sticky_unmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    check_eq!(is_empty, (page.marked_bytes() == 0), c"is_empty == page->marked_bytes() == 0");
    check_implies!(
        is_empty,
        start_of_gap == page.payload_start_mut(),
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != page.payload_end_mut() {
        <DeferredFinalizationBuilder<T> as AddFreeListEntry>::add_free_list_entry(
            &builder,
            start_of_gap,
            rt::ptr_diff(page.payload_end_mut(), start_of_gap) as usize,
        );
        bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(start_of_gap);
    }
    page.set_allocated_bytes_at_last_gc(live_bytes);
    page.reset_marked_bytes(if matches!(sticky_bits, StickyBits::Disabled) { 0 } else { live_bytes });
    ret.construct_move(builder.get_result(is_empty));
}

pub unsafe fn sweep_normal_page_inlined_finalization_builder<T: Copy>(
    ret: Ptr<InlinedFinalizationBuilderBaseResultType>,
    page: Ptr<NormalPage>,
    page_allocator: Ptr<PageAllocator>,
    sticky_bits: StickyBits,
) where
    InlinedFinalizationBuilder<T>: Construct_2 + AddFreeListEntry_2,
{
    rt::local!(
        InlinedFinalizationBuilder<T>,
        builder = <InlinedFinalizationBuilder<T> as Construct_2>::construct(page.cast(), page_allocator)
    );
    let bitmap = page.object_start_bitmap();
    let mut live_bytes: usize = 0;
    let mut start_of_gap = page.payload_start_mut();
    let clear_bit_if_coalesced_entry = {
        let start_of_gap = start_of_gap.p();
        move |address: Ptr<u8>| {
            if address != *start_of_gap {
                // Clear only if not the first freed entry.
                bitmap.clear_bit::<{ AccessMode::Atomic as u8 }>(address);
            } else {
                // Otherwise, set the bit.
                bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(address);
            }
        }
    };
    let mut begin = page.payload_start_mut();
    let end = page.payload_end_mut();
    while begin != end {
        bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(begin);
        let header = begin.cast::<HeapObjectHeader>();
        let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        // Check if this is a free list entry.
        if header.is_free::<{ AccessMode::Atomic as u8 }>() {
            set_memory_inaccessible(header.cast(), FREE_LIST_ENTRY_SIZE.min(size));
            // This prevents memory from being discarded in configurations where
            // `check_memory_is_inaccessible_is_noop()` is false.
            clear_bit_if_coalesced_entry(begin);
            begin = begin.add(size);
            continue;
        }
        // Check if object is not marked (not reachable).
        if !header.is_marked::<{ AccessMode::Atomic as u8 }>() {
            builder.add_finalizer(header, size);
            clear_bit_if_coalesced_entry(begin);
            begin = begin.add(size);
            continue;
        }
        // The object is alive.
        let header_address = header.cast::<u8>();
        if start_of_gap != header_address {
            let new_free_list_entry_size = rt::ptr_diff(header_address, start_of_gap) as usize;
            <InlinedFinalizationBuilder<T> as AddFreeListEntry_2>::add_free_list_entry(
                &builder,
                start_of_gap,
                new_free_list_entry_size,
            );
            bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(start_of_gap);
        }
        sticky_unmark(header, sticky_bits);
        begin = begin.add(size);
        start_of_gap = begin;
        live_bytes = live_bytes.wrapping_add(size);
    }
    let is_empty = live_bytes == 0;
    check_eq!(is_empty, (page.marked_bytes() == 0), c"is_empty == page->marked_bytes() == 0");
    check_implies!(
        is_empty,
        start_of_gap == page.payload_start_mut(),
        c"is_empty implies start_of_gap == page->PayloadStart()"
    );
    // Empty pages are not added to the free list directly here. The free list is
    // either added later on or the page is destroyed.
    if !is_empty && start_of_gap != page.payload_end_mut() {
        <InlinedFinalizationBuilder<T> as AddFreeListEntry_2>::add_free_list_entry(
            &builder,
            start_of_gap,
            rt::ptr_diff(page.payload_end_mut(), start_of_gap) as usize,
        );
        bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(start_of_gap);
    }
    page.set_allocated_bytes_at_last_gc(live_bytes);
    page.reset_marked_bytes(if matches!(sticky_bits, StickyBits::Disabled) { 0 } else { live_bytes });
    ret.construct_move(builder.get_result(is_empty));
}

pub static SWEEP_WITHOUT_SPACE_ASSIGNMENT: rt::Const<Ptr<BaseSpace>> = rt::Const::new(Ptr::null());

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
    pub platform: Ptr<Platform>,
    pub stats_collector: Ptr<StatsCollector>,
    pub space: Ptr<BaseSpace>,
    pub unused_destroyed_normal_pages: Ptr<usize>,
    /// Largest consecutive block of memory. This is the largest free list entry
    /// for normal pages and the largest page size for large objects.
    pub largest_consecutive_block: usize,
    pub free_memory_handling: FreeMemoryHandling,
    pub empty_page_handling: EmptyPageHandling,
}

impl SweepFinalizer {
    #[inline]
    pub unsafe fn new(
        platform: Ptr<Platform>,
        stats_collector: Ptr<StatsCollector>,
        space: Ptr<BaseSpace>,
        unused_destroyed_normal_pages: Ptr<usize>,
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
    pub unsafe fn finalize(&self, states: Ptr<SpaceStates>) {
        for state in rt::each(states.begin_mut().__i, states.end_mut().__i) {
            self.finalize_sweeping_state(state);
        }
    }

    #[inline]
    pub unsafe fn finalize_sweeping_state(&self, state: Ptr<SweepingState>) {
        loop {
            rt::object!(OptionalSweptPageState, page_state = state.swept_unfinalized_pages.pop());
            if !page_state.to_bool_2() {
                break;
            }
            self.finalize_page((*page_state).deref_mut_2());
        }
    }

    /// Finalizes a given SweepingState with a deadline and size. Only returns
    /// true if a single memory block of at least `size` bytes was returned to the
    /// free list and false otherwise.
    #[inline]
    pub unsafe fn finalize_with_deadline_and_size(
        &self,
        scope_id: StatsCollectorScopeId,
        state: Ptr<SweepingState>,
        deadline: TimeTicks,
        size: usize,
    ) -> bool {
        if state.swept_unfinalized_pages.is_empty() {
            return false;
        }
        let _finalize_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.stats_collector, scope_id));
        let deadline_check = DeadlineChecker::new(deadline);
        loop {
            rt::object!(OptionalSweptPageState, page_state = state.swept_unfinalized_pages.pop());
            if !page_state.to_bool_2() {
                break;
            }
            self.finalize_page((*page_state).deref_mut_2());
            if size <= self.largest_consecutive_block {
                return true;
            }
            if deadline_check.check() {
                break;
            }
        }
        false
    }

    /// Finalizes a given SweepingState with a deadline. Returns false if the
    /// deadline exceeded and true if all pages are finalized.
    #[inline]
    pub unsafe fn finalize_with_deadline(
        &self,
        scope_id: StatsCollectorScopeId,
        state: Ptr<SweepingState>,
        deadline: TimeTicks,
    ) -> bool {
        if state.swept_unfinalized_pages.is_empty() {
            return true;
        }
        let _finalize_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.stats_collector, scope_id));
        let deadline_check = DeadlineChecker::new(deadline);
        loop {
            rt::object!(OptionalSweptPageState, page_state = state.swept_unfinalized_pages.pop());
            if !page_state.to_bool_2() {
                break;
            }
            self.finalize_page((*page_state).deref_mut_2());
            if deadline_check.check() {
                return false;
            }
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finalize_page(&self, page_state: Ptr<SweptPageState>) {
        rt::dcheck!(!page_state.is_null());
        rt::dcheck!(!page_state.page.is_null());
        let page = page_state.page;
        // Call finalizers.
        let finalize_header = |header: Ptr<HeapObjectHeader>| {
            let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
            header.finalize();
            set_memory_inaccessible(header.cast(), size);
        };
        let cage_base = CageBaseGlobal::get();
        let mut next_unfinalized: Ptr<HeapObjectHeader> = Ptr::null();
        let mut unfinalized_header = page_state.unfinalized_objects_head;
        while !unfinalized_header.is_null() {
            next_unfinalized = unfinalized_header.get_next_unfinalized(cage_base);
            finalize_header(unfinalized_header);
            unfinalized_header = next_unfinalized;
        }
        // Unmap page if empty.
        if page_state.is_empty {
            rt::dcheck!(!page.is_large() || matches!(self.empty_page_handling, EmptyPageHandling::Destroy));
            if matches!(self.empty_page_handling, EmptyPageHandling::Destroy) {
                if !page.is_large() {
                    *self.unused_destroyed_normal_pages.m() = (*self.unused_destroyed_normal_pages).wrapping_add(1);
                } else {
                    // Normal pages are added to the page pool when destroyed and thus
                    // cannot be used for a large page allocation.
                    self.m().largest_consecutive_block =
                        LargePage::from_mut(page).payload_size().max(self.largest_consecutive_block);
                }
                BasePage::destroy_with_page(page);
                return;
            }
            // Otherwise, we currently sweep on allocation. Reinitialize the empty
            // page and return it right away.
            let normal_page = NormalPage::from_mut(page);
            // If a space has been assigned to the finalizer, then repurpose empty
            // pages for that space. Otherwise just retain the current space for an
            // empty page.
            if !self.space.is_null() {
                normal_page.change_owner(self.space);
            }
            page_state.cached_free_list.clear();
            page_state.cached_free_list.add(FreeListBlock {
                address: normal_page.payload_start_mut().cast(),
                size: NormalPage::payload_size(),
            });
            page_state.unfinalized_free_list.clear();
            page_state.m().largest_new_free_list_entry = NormalPage::payload_size();
        }
        // We either swept a non-empty page for which the space should already match
        // or we swept an empty page for which the owner was changed.
        rt::dcheck!(self.space.is_null() || self.space == page.space());
        rt::dcheck!(!page.is_large());
        // Merge freelists without finalizers.
        let space_freelist = NormalPageSpace::from_mut(page.space()).free_list_mut();
        space_freelist.append(page_state.cached_free_list.p());
        // Merge freelist with finalizers.
        if !page_state.unfinalized_free_list.empty() {
            rt::scoped!(unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>>, handler = if should_discard_memory(self.free_memory_handling) { unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::with_ptr(rt::new_at(rt::operator_new(size_of::<DiscardingFreeHandler>()).cast::<DiscardingFreeHandler>(), DiscardingFreeHandler::new(self.platform.get_page_allocator(), space_freelist, page)).cast()) } else { unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::with_ptr(rt::new_at(rt::operator_new(size_of::<RegularFreeHandler>()).cast::<RegularFreeHandler>(), RegularFreeHandler::new(self.platform.get_page_allocator(), space_freelist, page)).cast()) });
            handler.free_free_list(page_state.unfinalized_free_list.p());
        }
        self.m().largest_consecutive_block = page_state.largest_new_free_list_entry.max(self.largest_consecutive_block);
        // After the page was fully finalized and freelists have been merged, verify
        // that the bitmap is consistent.
        // Add the page to the space.
        page.space().add_page(page);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorThreadSweeper {
    pub platform: Ptr<Platform>,
    pub stats_collector: Ptr<StatsCollector>,
    /// Largest consecutive block of memory. This is the largest free list entry
    /// for normal pages and the largest page size for large objects.
    pub largest_consecutive_block: usize,
    pub space: Ptr<BaseSpace>,
    pub unused_destroyed_normal_pages: Ptr<usize>,
    pub free_memory_handling: FreeMemoryHandling,
    pub empty_page_handling: EmptyPageHandling,
    pub sticky_bits: StickyBits,
}

impl MutatorThreadSweeper {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<HeapBase>,
        platform: Ptr<Platform>,
        stats_collector: Ptr<StatsCollector>,
        space: Ptr<BaseSpace>,
        unused_destroyed_normal_pages: Ptr<usize>,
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
            sticky_bits: heap.sticky_bits(),
        }
    }

    #[inline]
    pub unsafe fn sweep_live_large_page(page: Ptr<LargePage>, sticky_bits: StickyBits) {
        let header = page.object_header_mut();
        check!(header.is_marked::<{ AccessMode::NonAtomic as u8 }>(), c"header->IsMarked()");
        sticky_unmark(header, sticky_bits);
        if matches!(sticky_bits, StickyBits::Disabled) {
            page.reset_marked_bytes(0);
        }
        page.space().add_page(page.cast());
    }

    #[inline]
    pub unsafe fn sweep(&self, states: Ptr<SpaceStates>) {
        for state in rt::each(states.begin_mut().__i, states.end_mut().__i) {
            self.sweep_sweeping_state(state);
        }
    }

    #[inline]
    pub unsafe fn sweep_sweeping_state(&self, state: Ptr<SweepingState>) {
        loop {
            let page = state.unswept_pages.pop();
            if !page.to_bool() {
                break;
            }
            self.sweep_page(*page.deref_mut());
        }
    }

    #[inline]
    pub unsafe fn sweep_page(&self, page: Ptr<BasePage>) { self.traverse_base_page(page); }

    /// Returns true if out of work. This implies that sweeping is done only if
    /// `sweeping_mode` is kAll.
    #[inline]
    pub unsafe fn finalize_and_sweep_with_deadline(
        &self,
        scope_id: StatsCollectorScopeId,
        state: Ptr<SweepingState>,
        deadline: TimeTicks,
        sweeping_mode: MutatorThreadSweepingMode,
    ) -> bool {
        // First, prioritize finalization of pages that were swept concurrently.
        let finalizer = SweepFinalizer::new(
            self.platform,
            self.stats_collector,
            self.space,
            self.unused_destroyed_normal_pages,
            self.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        if !finalizer.finalize_with_deadline(scope_id, state, deadline) {
            return false;
        }
        if !matches!(sweeping_mode, MutatorThreadSweepingMode::OnlyFinalizers) {
            // Help out the concurrent sweeper.
            if !self.sweep_space_with_deadline(state, deadline) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn sweep_with_deadline_and_size(
        &self,
        scope_id: StatsCollectorScopeId,
        state: Ptr<SweepingState>,
        deadline: TimeTicks,
        size: usize,
    ) -> bool {
        if state.unswept_pages.is_empty() {
            return false;
        }
        let _sweep_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.stats_collector, scope_id));
        let deadline_check = DeadlineChecker::new(deadline);
        loop {
            let page = state.unswept_pages.pop();
            if !page.to_bool() {
                break;
            }
            self.sweep_page(*page.deref_mut());
            if size <= self.largest_consecutive_block {
                return true;
            }
            if deadline_check.check() {
                break;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn sweep_space_with_deadline(&self, state: Ptr<SweepingState>, deadline: TimeTicks) -> bool {
        let deadline_check = DeadlineChecker::new(deadline);
        loop {
            let page = state.unswept_pages.pop();
            if !page.to_bool() {
                break;
            }
            self.traverse_base_page(*page.deref_mut());
            if deadline_check.check() {
                return false;
            }
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        if should_discard_memory(self.free_memory_handling) {
            page.reset_discarded_memory();
        }
        rt::local!(result, InlinedFinalizationBuilderBaseResultType);
        if should_discard_memory(self.free_memory_handling) {
            sweep_normal_page_inlined_finalization_builder::<DiscardingFreeHandler>(
                result,
                page,
                self.platform.get_page_allocator(),
                self.sticky_bits,
            );
        } else {
            sweep_normal_page_inlined_finalization_builder::<RegularFreeHandler>(
                result,
                page,
                self.platform.get_page_allocator(),
                self.sticky_bits,
            );
        }
        if result.is_empty && matches!(self.empty_page_handling, EmptyPageHandling::Destroy) {
            NormalPage::destroy_with_page(page);
            *self.unused_destroyed_normal_pages.m() = (*self.unused_destroyed_normal_pages).wrapping_add(1);
        } else {
            if !self.space.is_null() {
                rt::dcheck!(!!result.is_empty || self.space == BasePage::space(&*page));
                page.change_owner(self.space);
            }
            let target_space = NormalPageSpace::from_mut(page.space());
            target_space.add_page(page.cast());
            if result.is_empty {
                (*target_space.free_list_mut())
                    .add(FreeListBlock { address: page.payload_start_mut().cast(), size: NormalPage::payload_size() });
            } else {
                target_space.free_list_mut().append(result.free_list.p());
            }
            // Verify that the bitmap is consistent with headers.
            self.m().largest_consecutive_block =
                (if result.is_empty { NormalPage::payload_size() } else { result.largest_new_free_list_entry })
                    .max(self.largest_consecutive_block);
        }
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        let header = page.object_header_mut();
        check!(!header.is_marked::<{ AccessMode::NonAtomic as u8 }>(), c"!header->IsMarked()");
        rt::dcheck!(BasePage::marked_bytes(&*page) == 0);
        header.finalize();
        self.m().largest_consecutive_block = page.payload_size().max(self.largest_consecutive_block);
        LargePage::destroy_with_page(page);
        true
    }
}

rt::derives!(MutatorThreadSweeper as HeapVisitor<MutatorThreadSweeper>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTask {
    pub base: JobTask,
    pub heap: Ptr<HeapBase>,
    pub page_allocator: Ptr<PageAllocator>,
    pub space_states: Ptr<SpaceStates>,
    pub empty_normal_pages: Ptr<SweepingState>,
    pub empty_large_pages: Ptr<SweepingState>,
    pub current_sweeping_state: Ptr<SweepingState>,
    pub is_completed: AtomicBool,
    pub free_memory_handling: FreeMemoryHandling,
    pub sticky_bits: StickyBits,
}

rt::derives!(ConcurrentSweepTask, base: JobTask);

impl ConcurrentSweepTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentSweepTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(
        platform: Ptr<Platform>,
        heap: Ptr<HeapBase>,
        space_states: Ptr<SpaceStates>,
        empty_normal_pages: Ptr<SweepingState>,
        empty_large_pages: Ptr<SweepingState>,
        free_memory_handling: FreeMemoryHandling,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap,
            page_allocator: platform.get_page_allocator(),
            space_states,
            empty_normal_pages,
            empty_large_pages,
            current_sweeping_state: Ptr::null(),
            is_completed: AtomicBool::from_value(false),
            free_memory_handling,
            sticky_bits: heap.sticky_bits(),
        };
        this.vptr = Ptr::new(rt::table!(CONCURRENT_SWEEP_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _stats_scope = rt::scoped(InternalScope::<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >::new(self.heap.stats_collector(), ConcurrentScopeId::ConcurrentSweep));
        // Sweep empty normal pages first. These pages can be reused across all
        // regular spaces.
        if !self.sweep_state_or_yield(delegate, self.empty_normal_pages) {
            return;
        }
        for state in rt::each(self.space_states.begin_mut().__i, self.space_states.end_mut().__i) {
            if !self.sweep_state_or_yield(delegate, state) {
                return;
            }
        }
        // Sweep empty large pages last. They generally cannot be reused.
        // TODO(mlippautz): We could split them into pages that can be split up for
        // normal pages.
        if !self.sweep_state_or_yield(delegate, self.empty_large_pages) {
            return;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_completed, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize {
        (if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_completed, MEMORY_ORDER_RELAXED) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if sweeping completed, or false if it yielded.
    #[inline]
    pub unsafe fn sweep_state_or_yield(&self, delegate: Ptr<JobDelegate>, state: Ptr<SweepingState>) -> bool {
        self.m().current_sweeping_state = state;
        loop {
            let page = state.unswept_pages.pop();
            if !page.to_bool() {
                break;
            }
            self.p().cast::<HeapVisitor<Self>>().traverse_base_page_concurrent_sweep_task(*page.deref_mut());
            if delegate.should_yield() {
                return false;
            }
        }
        self.m().current_sweeping_state = Ptr::null();
        true
    }

    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        if should_discard_memory(self.free_memory_handling) {
            page.reset_discarded_memory();
        }
        rt::local!(sweep_result, SweptPageState);
        if should_discard_memory(self.free_memory_handling) {
            sweep_normal_page::<DiscardingFreeHandler>(sweep_result, page, self.page_allocator, self.sticky_bits);
        } else {
            sweep_normal_page::<RegularFreeHandler>(sweep_result, page, self.page_allocator, self.sticky_bits);
        }
        let _sweep_result = rt::guard(sweep_result);
        {
            rt::temp!(t, SweptPageState);
            self.current_sweeping_state.swept_unfinalized_pages.push({
                t.p().construct_move(sweep_result);
                t.live()
            });
        }
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        let header = page.object_header_mut();
        check!(!header.is_marked::<{ AccessMode::NonAtomic as u8 }>(), c"!header->IsMarked()");
        rt::dcheck!(BasePage::marked_bytes(&*page) == 0);
        let unfinalized_objects: Ptr<HeapObjectHeader> =
            if header.is_finalizable() { page.object_header_mut() } else { Ptr::null() };
        // Avoid directly destroying large pages here as counter updates and
        // backend access in BasePage::Destroy() are not concurrency safe.
        {
            rt::temp!(t, SweptPageState);
            self.current_sweeping_state.swept_unfinalized_pages.push({
                let v = t.p();
                v.m().page = page.cast();
                v.m().unfinalized_objects_head = unfinalized_objects;
                v.cached_free_list.construct();
                v.m().unfinalized_free_list = vector::<FreeListBlock, allocator<FreeListBlock>>::new();
                v.m().is_empty = true;
                v.m().largest_new_free_list_entry = 0;
                t.live()
            });
        }
        true
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTaskVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweepTask),
    pub delete: unsafe fn(*mut ConcurrentSweepTask),
    pub run: unsafe fn(*mut ConcurrentSweepTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ConcurrentSweepTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static CONCURRENT_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentSweepTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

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
    pub heap: Ptr<HeapBase>,
    pub space_states: Ptr<SpaceStates>,
    pub empty_normal_pages: Ptr<SweepingState>,
    pub empty_large_pages: Ptr<SweepingState>,
    pub compactable_space_handling: CompactableSpaceHandling,
}

impl PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<HeapBase>,
        space_states: Ptr<SpaceStates>,
        empty_normal_pages: Ptr<SweepingState>,
        empty_large_pages: Ptr<SweepingState>,
        compactable_space_handling: CompactableSpaceHandling,
    ) -> Self {
        Self { heap, space_states, empty_normal_pages, empty_large_pages, compactable_space_handling }
    }

    #[inline]
    pub unsafe fn run(&self, raw_heap: Ptr<RawHeap>) {
        self.space_states.assign_move_move(Ptr::to(&mut rt::scoped(SpaceStates::with_n_2(raw_heap.size())).0));
        self.traverse(raw_heap);
    }

    #[inline]
    pub unsafe fn visit_normal_page_space(&self, space: Ptr<NormalPageSpace>) -> bool {
        if matches!(self.compactable_space_handling, CompactableSpaceHandling::Ignore) && space.is_compactable() {
            return true;
        }
        check!(space.linear_allocation_buffer_mut().size() == 0, c"!space.linear_allocation_buffer().size()");
        space.free_list_mut().clear();
        rt::object!(vector<Ptr<BasePage>, allocator<Ptr<BasePage>>>, space_pages = space.remove_all_pages());
        sort_with_comp_2::<_, Ptr<BasePage>, Ptr<Ptr<BasePage>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<BasePage>>>>>(
            space_pages.begin_mut(),
            space_pages.end_mut(),
            |a: Ptr<BasePage>, b: Ptr<BasePage>| a.marked_bytes() < b.marked_bytes(),
        );
        let first_non_empty_page =
            find_if_wrap_iter_ptr(space_pages.begin_mut(), space_pages.end_mut(), |page: Ptr<BasePage>| {
                page.marked_bytes() != 0
            });
        self.empty_normal_pages.unswept_pages.insert(space_pages.begin_mut(), first_non_empty_page);
        self.space_states.index_mut(space.index()).unswept_pages.insert(first_non_empty_page, space_pages.end_mut());
        true
    }

    #[inline]
    pub unsafe fn visit_large_page_space(&self, space: Ptr<LargePageSpace>) -> bool {
        rt::object!(vector<Ptr<BasePage>, allocator<Ptr<BasePage>>>, space_pages = space.remove_all_pages());
        for page in rt::values(space_pages.begin_mut().__i, space_pages.end_mut().__i) {
            if page.marked_bytes() != 0 {
                MutatorThreadSweeper::sweep_live_large_page(LargePage::from_mut(page), self.heap.sticky_bits());
            } else {
                self.empty_large_pages.unswept_pages.push(page);
            }
        }
        true
    }
}

rt::derives!(PrepareForSweepVisitor as HeapVisitor<PrepareForSweepVisitor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperImpl {
    pub heap: Ptr<RawHeap>,
    pub page_pool: Ptr<NormalPageMemoryPool>,
    pub stats_collector: Ptr<StatsCollector>,
    pub space_states: SpaceStates,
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
    pub platform: Ptr<Platform>,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
    pub low_priority_foreground_task_runner: shared_ptr<TaskRunner>,
    pub config: SweepingConfig,
    pub incremental_sweeper_handle: SingleThreadedHandle,
    pub incremental_sweeper_low_priority_handle: SingleThreadedHandle,
    pub concurrent_sweeper_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub mutator_thread_sweeping_observers:
        vector<Ptr<SweepingOnMutatorThreadObserver>, allocator<Ptr<SweepingOnMutatorThreadObserver>>>,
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
    pub sweeper: Ptr<SweeperImpl>,
}

impl MutatorThreadSweepingScope {
    #[inline]
    pub unsafe fn construct(&self, sweeper: Ptr<SweeperImpl>) {
        self.m().sweeper = sweeper;
        rt::dcheck!(!self.sweeper.is_sweeping_on_mutator_thread);
        self.sweeper.m().is_sweeping_on_mutator_thread = true;
        for observer in rt::values(
            self.sweeper.mutator_thread_sweeping_observers.begin_mut().__i,
            self.sweeper.mutator_thread_sweeping_observers.end_mut().__i,
        ) {
            observer.cast::<SweepingOnMutatorThreadForGlobalHandlesObserver>().start();
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.sweeper.m().is_sweeping_on_mutator_thread = false;
        for observer in rt::values(
            self.sweeper.mutator_thread_sweeping_observers.begin_mut().__i,
            self.sweeper.mutator_thread_sweeping_observers.end_mut().__i,
        ) {
            observer.cast::<SweepingOnMutatorThreadForGlobalHandlesObserver>().end();
        }
    }
}

impl rt::Destroy for MutatorThreadSweepingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutatorThreadSweepingScope) { MutatorThreadSweepingScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalSweepTask {
    pub base: Task,
    pub sweeper: Ptr<SweeperImpl>,
    /// TODO(chromium:1056170): Change to CancelableTask.
    pub handle: SingleThreadedHandle,
    pub priority: TaskPriority,
}

rt::derives!(IncrementalSweepTask, base: Task);

impl IncrementalSweepTask {
    pub const MAX_SWEEP_DURATION: TimeDelta = TimeDelta { delta: 5000 };

    #[inline]
    pub unsafe fn new(sweeper: Ptr<SweeperImpl>, priority: TaskPriority) -> Self {
        let mut this = Self {
            base: Task::new(),
            sweeper,
            handle: SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 }),
            priority,
        };
        this.vptr = Ptr::new(rt::table!(INCREMENTAL_SWEEP_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn post(
        sweeper: Ptr<SweeperImpl>,
        runner: Ptr<shared_ptr<TaskRunner>>,
        priority: TaskPriority,
        delay: optional_3<TimeDelta>,
    ) -> SingleThreadedHandle {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique::<_, unique_ptr<Self, default_delete<Self>>>(Self::new(sweeper, priority)));
        let mut handle = SingleThreadedHandle::new_copy(task.handle);
        let _handle = rt::guard(handle.p());
        if delay.base.has_value() {
            runner.post_non_nestable_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
                delay.arrow_mut().in_seconds_f(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_169_VALUE.p() }),
            );
        } else {
            runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_618_VALUE.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn run(&self) {
        if self.handle.is_canceled() {
            return;
        }
        match self.priority {
            TaskPriority::UserBlocking => {
                self.sweeper.sweep_for_task(Self::MAX_SWEEP_DURATION);
            }
            TaskPriority::UserVisible => {
                self.sweeper.sweep_for_low_priority_task(Self::MAX_SWEEP_DURATION);
            }
            _ => {
                unreachable!();
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().heap = heap.raw_heap_mut();
        self.m().page_pool = heap.page_backend_mut().page_pool();
        self.m().stats_collector = heap.stats_collector();
        self.m().space_states = SpaceStates::new();
        self.empty_normal_pages.construct();
        self.empty_large_pages.construct();
        self.m().unused_destroyed_normal_pages = 0;
        self.m().platform = heap.platform();
        self.m().foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        self.m().low_priority_foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        self.m().config = SweepingConfig::new();
        self.m().incremental_sweeper_handle = SingleThreadedHandle::new();
        self.m().incremental_sweeper_low_priority_handle = SingleThreadedHandle::new();
        self.m().concurrent_sweeper_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().mutator_thread_sweeping_observers =
            vector::<Ptr<SweepingOnMutatorThreadObserver>, allocator<Ptr<SweepingOnMutatorThreadObserver>>>::new();
        self.m().low_priority_task_ran = false;
        self.m().is_in_progress = false;
        self.m().notify_done_pending = false;
        self.m().is_sweeping_on_mutator_thread = false;
        check_not_null!(self.platform, c"(platform_) != nullptr");
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.cancel_all_sweeping_tasks();
        self.mutator_thread_sweeping_observers.destroy();
        self.concurrent_sweeper_handle.destroy::<(), (), (), ()>();
        self.incremental_sweeper_low_priority_handle.destroy();
        self.incremental_sweeper_handle.destroy();
        self.low_priority_foreground_task_runner.destroy();
        self.foreground_task_runner.destroy();
        self.empty_large_pages.destroy();
        self.empty_normal_pages.destroy();
        self.space_states.destroy_2();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn start(&self, config: SweepingConfig) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.stats_collector, StatsCollectorScopeId::AtomicSweep));
        self.m().is_in_progress = true;
        self.m().config = config;
        if !self.foreground_task_runner.to_bool() {
            // The sweeper is already initialized when the platform may not be able to
            // return a foreground task runner. Lazily initialize the runners on first
            // sweep.
            self.foreground_task_runner.assign_move(Ptr::to(
                &mut rt::scoped(self.platform.dyn_get_foreground_task_runner(FOREGROUND_REGULAR_PRIORITY)).0,
            ));
            self.low_priority_foreground_task_runner.assign_move(Ptr::to(
                &mut rt::scoped(self.platform.dyn_get_foreground_task_runner(FOREGROUND_LOW_PRIORITY)).0,
            ));
            // Having a low priority runner implies having a regular runner as well.
            rt::check!(
                self.low_priority_foreground_task_runner.get().is_null()
                    || !self.foreground_task_runner.get().is_null(),
                v8_fatal,
                c"low_priority_foreground_task_runner_.get() implies foreground_task_runner_.get()"
            );
            let supports_non_nestable_tasks = |runner: Ptr<shared_ptr<TaskRunner>>| {
                runner.to_bool()
                    && runner.dyn_non_nestable_tasks_enabled()
                    && runner.dyn_non_nestable_delayed_tasks_enabled()
            };
            if !supports_non_nestable_tasks(self.foreground_task_runner.p())
                || !supports_non_nestable_tasks(self.low_priority_foreground_task_runner.p())
            {
                self.foreground_task_runner.reset();
                self.low_priority_foreground_task_runner.reset();
            }
        }
        if should_discard_memory(self.config.free_memory_handling) {
            // The discarded counter will be recomputed.
            self.heap.heap().stats_collector().reset_discarded_memory();
        }
        Ptr::to(&mut PrepareForSweepVisitor::new(
            self.heap.heap(),
            self.space_states.p(),
            self.empty_normal_pages.p(),
            self.empty_large_pages.p(),
            config.compactable_space_handling,
        ))
        .run(self.heap);
        if config.sweeping_type as u8 >= HeapSweepingType::Incremental as u8 {
            self.schedule_low_priority_incremental_sweeping(optional_3::new());
            self.schedule_incremental_sweeping(optional_3::from_value_2(
                Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS,
            ));
        }
        if config.sweeping_type as u8 >= HeapSweepingType::IncrementalAndConcurrent as u8 {
            self.schedule_concurrent_sweeping();
        }
    }

    #[inline]
    pub unsafe fn sweep_for_task(&self, max_duration: TimeDelta) {
        // Before sweeping in a task, handle low priority sweeping cases. These are
        // no-ops if low priority sweeping is not running.
        if self.low_priority_task_ran {
            // Low priority task made progress. Reschedule with delay.
            self.schedule_incremental_sweeping(optional_3::from_value_2(
                Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS,
            ));
            return;
        }
        // Low priority sweeping is not running or not being invoked on time.
        match self.sweep_in_foreground_task_impl(max_duration, StatsCollectorScopeId::SweepInTask) {
            SweepResult::FullyDone => {}
            SweepResult::InProgress => {
                self.schedule_incremental_sweeping(optional_3::from_value_2(Self::DELAY_FOR_REGULAR_PRIORITY_SWEEPING));
            }
            SweepResult::MainThreadDoneConcurrentInProgress => {
                // Throttle incremental sweeping while the concurrent Job is still
                // making progress.
                self.schedule_incremental_sweeping(optional_3::from_value_2(
                    Self::DELAY_WHILE_CONCURRENT_SWEEPING_MAKES_PROGRESS,
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn sweep_for_low_priority_task(&self, max_duration: TimeDelta) {
        self.m().low_priority_task_ran = true;
        match self.sweep_in_foreground_task_impl(max_duration, StatsCollectorScopeId::SweepInLowPriorityTask) {
            SweepResult::FullyDone => {}
            SweepResult::InProgress => {
                // More work to do. Continue sweeping with low priority.
                self.schedule_low_priority_incremental_sweeping(optional_3::new());
            }
            SweepResult::MainThreadDoneConcurrentInProgress => {
                self.schedule_low_priority_incremental_sweeping(optional_3::from_value_2(
                    Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS,
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn sweep_for_large_allocation(
        &self,
        space: Ptr<BaseSpace>,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        rt::dcheck!(space.is_large());
        // Bail out if there's no empty large pages that could be freed and be
        // reused for a large allocation.
        if self.empty_large_pages.swept_unfinalized_pages.is_empty() && self.empty_large_pages.unswept_pages.is_empty()
        {
            return false;
        }
        let _incremental_sweep_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.stats_collector, StatsCollectorScopeId::IncrementalSweep
        ));
        let _sweep_on_allocation_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.stats_collector, StatsCollectorScopeId::SweepOnAllocation
        ));
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(self.p()));
        let deadline = TimeTicks::now().add(max_duration);
        let finalizer = SweepFinalizer::new(
            self.platform,
            self.stats_collector,
            space,
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        // Check empty pages first. Try to just finalize a page without sweeping.
        // If there's a single page in there we will use it.
        if finalizer.finalize_with_deadline_and_size(
            StatsCollectorScopeId::SweepFinalizeEmptyPages,
            self.empty_large_pages.p(),
            deadline,
            size,
        ) {
            return true;
        }
        let sweeper = MutatorThreadSweeper::new(
            self.heap.heap(),
            self.platform,
            self.stats_collector,
            space,
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        // Sweeping an empty page in case there's nothing with finalizers. If
        // there's a single page in there we will use it.
        if sweeper.sweep_with_deadline_and_size(
            StatsCollectorScopeId::SweepEmptyPages,
            self.empty_large_pages.p(),
            deadline,
            size,
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn sweep_for_normal_allocation(
        &self,
        space: Ptr<BaseSpace>,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        rt::dcheck!(!space.is_large());
        if self.unused_destroyed_normal_pages > 0 && self.page_pool.pooled() > 0 {
            self.m().unused_destroyed_normal_pages = self.unused_destroyed_normal_pages.wrapping_sub(1);
            // Destroyed pages during sweeping in tasks are generally sitting in the
            // page pool and can be reused without increasing memory footprint.
            return false;
        }
        let space_state = self.space_states.index_mut(space.index());
        // Bail out if there's no empty pages and no pages to be processed for the
        // specific space at this moment.
        if self.empty_normal_pages.swept_unfinalized_pages.is_empty()
            && self.empty_normal_pages.unswept_pages.is_empty()
            && space_state.swept_unfinalized_pages.is_empty()
            && space_state.unswept_pages.is_empty()
        {
            return false;
        }
        let _incremental_sweep_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.stats_collector, StatsCollectorScopeId::IncrementalSweep
        ));
        let _sweep_on_allocation_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.stats_collector, StatsCollectorScopeId::SweepOnAllocation
        ));
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(self.p()));
        let deadline = TimeTicks::now().add(max_duration);
        let finalizer = SweepFinalizer::new(
            self.platform,
            self.stats_collector,
            space,
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Return,
        );
        // Check empty pages first. Try to just finalize a page without sweeping.
        // If there's a single page in there we will use it.
        if finalizer.finalize_with_deadline_and_size(
            StatsCollectorScopeId::SweepFinalizeEmptyPages,
            self.empty_normal_pages.p(),
            deadline,
            size,
        ) {
            return true;
        }
        let sweeper = MutatorThreadSweeper::new(
            self.heap.heap(),
            self.platform,
            self.stats_collector,
            space,
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Return,
        );
        // Sweeping an empty page in case there's nothing with finalizers. If
        // there's a single page in there we will use it.
        if sweeper.sweep_with_deadline_and_size(
            StatsCollectorScopeId::SweepEmptyPages,
            self.empty_normal_pages.p(),
            deadline,
            size,
        ) {
            return true;
        }
        // Process unfinalized non-empty pages as finalizing a page is generally
        // faster than sweeping.
        if finalizer.finalize_with_deadline_and_size(
            StatsCollectorScopeId::SweepFinalizeSweptPages,
            space_state,
            deadline,
            size,
        ) {
            return true;
        }
        // Then, if no matching slot is found in the unfinalized pages, search the
        // unswept page. This also helps out the concurrent sweeper.
        if sweeper.sweep_with_deadline_and_size(StatsCollectorScopeId::SweepPages, space_state, deadline, size) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn sweep_for_allocation_if_running(
        &self,
        space: Ptr<BaseSpace>,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        if !self.is_in_progress {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if self.is_sweeping_on_mutator_thread {
            return false;
        }
        if space.is_large() {
            self.sweep_for_large_allocation(space, size, max_duration)
        } else {
            self.sweep_for_normal_allocation(space, size, max_duration)
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finish_if_running(&self) -> bool {
        if !self.is_in_progress {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if self.is_sweeping_on_mutator_thread {
            return false;
        }
        {
            rt::scoped!(
                optional<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >,
                stats_scope = optional::<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >::new()
            );
            if !matches!(self.config.sweeping_type, HeapSweepingType::Atomic) {
                stats_scope.emplace_with_2_args_2::<StatsCollector, StatsCollectorScopeId>(
                    self.stats_collector.p(),
                    Ptr::to(&mut StatsCollectorScopeId::IncrementalSweep),
                );
            }
            let _inner_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(self.stats_collector, StatsCollectorScopeId::SweepFinish));
            if self.concurrent_sweeper_handle.to_bool()
                && self.concurrent_sweeper_handle.is_valid()
                && self.concurrent_sweeper_handle.dyn_update_priority_enabled()
            {
                self.concurrent_sweeper_handle.dyn_update_priority(BACKGROUND_BOOSTED_PRIORITY);
            }
            self.finish();
        }
        self.notify_done();
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn is_concurrent_sweeping_done(&self) -> bool {
        !self.concurrent_sweeper_handle.to_bool()
            || !self.concurrent_sweeper_handle.is_valid()
            || !self.concurrent_sweeper_handle.is_active()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn finish_if_out_of_work(&self) {
        if !self.is_in_progress || self.is_sweeping_on_mutator_thread {
            return;
        }
        // We only finish through this method if concurrent sweeping is enabled but
        // not running anymore. All other paths finish sweeping through incremental
        // steps.
        if !self.concurrent_sweeper_handle.to_bool()
            || !self.concurrent_sweeper_handle.is_valid()
            || self.concurrent_sweeper_handle.is_active()
        {
            return;
        }
        // At this point we know that the concurrent sweeping task has run
        // out-of-work: all pages are swept. The main thread still needs to finalize
        // swept pages.
        // DCHECK(std::all_of(space_states.begin(), space_states.end(), [](const SweepingState& state) { return
        //     state.unswept_pages.is_empty(); }));
        // DCHECK(empty_normal_pages.unswept_pages.is_empty());
        // DCHECK(empty_large_pages.unswept_pages.is_empty());
        if any_of_ptr(self.space_states.begin_mut(), self.space_states.end_mut(), |state: Ptr<SweepingState>| {
            !state.swept_unfinalized_pages.is_empty()
        }) {
            return;
        }
        if !self.empty_normal_pages.swept_unfinalized_pages.is_empty()
            || !self.empty_large_pages.swept_unfinalized_pages.is_empty()
        {
            return;
        }
        // All pages have also been finalized. Finalizing pages likely occurred on
        // allocation, in which sweeping is not finalized even though all work is
        // done.
        {
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.stats_collector, StatsCollectorScopeId::SweepFinishIfOutOfWork
            ));
            self.finalize_sweep();
        }
        self.notify_done();
    }

    #[inline]
    pub unsafe fn finish(&self) {
        rt::dcheck!(self.is_in_progress);
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(self.p()));
        // First, call finalizers on the mutator thread. This is just an
        // optimization as we need to call finalizers after sweeping as well. It
        // allows to spend the time in the concurrent sweeper for actual sweeping.
        let finalizer = SweepFinalizer::new(
            self.platform,
            self.stats_collector,
            *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        finalizer.finalize(self.space_states.p());
        finalizer.finalize_sweeping_state(self.empty_normal_pages.p());
        finalizer.finalize_sweeping_state(self.empty_large_pages.p());
        // Then, help out the concurrent thread.
        let sweeper = MutatorThreadSweeper::new(
            self.heap.heap(),
            self.platform,
            self.stats_collector,
            *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        sweeper.sweep(self.space_states.p());
        sweeper.sweep_sweeping_state(self.empty_normal_pages.p());
        sweeper.sweep_sweeping_state(self.empty_large_pages.p());
        // There's nothing left to sweep here for the main thread. The concurrent
        // sweeper may still sweep pages and create pages to be finalized after
        // joining the job.
        self.finalize_sweep();
    }

    #[inline]
    pub unsafe fn finalize_sweep(&self) {
        // Synchronize with the concurrent sweeper and call remaining finalizers.
        self.synchronize_and_finalize_concurrent_and_incremental_sweeping();
        // Clear space taken up by sweeper metadata.
        self.space_states.clear_2();
        self.m().is_in_progress = false;
        self.m().notify_done_pending = true;
        self.m().unused_destroyed_normal_pages = 0;
    }

    #[inline]
    pub unsafe fn notify_done(&self) {
        rt::dcheck!(!self.is_in_progress);
        rt::dcheck!(self.notify_done_pending);
        self.m().notify_done_pending = false;
        self.stats_collector.notify_sweeping_completed(self.config.sweeping_type);
        if matches!(self.config.free_memory_handling, FreeMemoryHandling::ReleaseMemory) {
            self.heap.heap().page_backend_mut().release_pooled_pages();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wait_for_concurrent_sweeping_for_testing(&self) {
        if self.concurrent_sweeper_handle.to_bool() {
            self.concurrent_sweeper_handle.join();
        }
    }

    #[inline]
    pub unsafe fn is_sweeping_on_mutator_thread(&self) -> bool { self.is_sweeping_on_mutator_thread }

    #[inline]
    pub unsafe fn is_sweeping_in_progress(&self) -> bool { self.is_in_progress }

    #[inline]
    pub unsafe fn perform_sweep_on_mutator_thread(
        &self,
        max_duration: TimeDelta,
        internal_scope_id: StatsCollectorScopeId,
        sweeping_mode: MutatorThreadSweepingMode,
    ) -> bool {
        if !self.is_in_progress {
            return true;
        }
        rt::object!(sweeping_in_progress = MutatorThreadSweepingScope::construct(self.p()));
        {
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.stats_collector, StatsCollectorScopeId::IncrementalSweep
            ));
            let sweeper = MutatorThreadSweeper::new(
                self.heap.heap(),
                self.platform,
                self.stats_collector,
                *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
                self.unused_destroyed_normal_pages.p(),
                self.config.free_memory_handling,
                EmptyPageHandling::Destroy,
            );
            {
                let _inner_stats_scope = rt::scoped(InternalScope::new_str(
                    self.stats_collector,
                    internal_scope_id,
                    c"max_duration_ms".p(),
                    max_duration.in_milliseconds_f(),
                    c"sweeping_mode".p(),
                    to_string(sweeping_mode),
                ));
                let deadline = TimeTicks::now().add(max_duration);
                if !sweeper.finalize_and_sweep_with_deadline(
                    StatsCollectorScopeId::SweepFinalizeEmptyPages,
                    self.empty_normal_pages.p(),
                    deadline,
                    sweeping_mode,
                ) {
                    return false;
                }
                for state in rt::each(self.space_states.begin_mut().__i, self.space_states.end_mut().__i) {
                    if !sweeper.finalize_and_sweep_with_deadline(
                        StatsCollectorScopeId::SweepFinalizeSweptPages,
                        state,
                        deadline,
                        sweeping_mode,
                    ) {
                        return false;
                    }
                }
                if !sweeper.finalize_and_sweep_with_deadline(
                    StatsCollectorScopeId::SweepFinalizeEmptyPages,
                    self.empty_large_pages.p(),
                    deadline,
                    sweeping_mode,
                ) {
                    return false;
                }
                if !matches!(sweeping_mode, MutatorThreadSweepingMode::All) {
                    return false;
                }
            }
            self.finalize_sweep();
        }
        self.notify_done();
        true
    }

    #[inline]
    pub unsafe fn add_mutator_thread_sweeping_observer(&self, observer: Ptr<SweepingOnMutatorThreadObserver>) {
        // DCHECK_EQ(mutator_thread_sweeping_observers.end(), std::find(mutator_thread_sweeping_observers.begin(),
        //     mutator_thread_sweeping_observers.end(), observer));
        self.mutator_thread_sweeping_observers.push_back_copy(observer);
    }

    #[inline]
    pub unsafe fn remove_mutator_thread_sweeping_observer(&self, observer: Ptr<SweepingOnMutatorThreadObserver>) {
        let it = find_wrap_iter::<_, _, *mut SweepingOnMutatorThreadObserver>(
            self.mutator_thread_sweeping_observers.begin_mut(),
            self.mutator_thread_sweeping_observers.end_mut(),
            observer.p(),
        );
        // DCHECK_NE(mutator_thread_sweeping_observers.end(), it);
        self.mutator_thread_sweeping_observers.erase_ptr(__wrap_iter::from_ptr(it));
    }
}

impl IncrementalSweepTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IncrementalSweepTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.handle.destroy();
        Task::destroy(self);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static INCREMENTAL_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalSweepTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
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
        &self,
        max_duration: TimeDelta,
        scope: StatsCollectorScopeId,
    ) -> SweepResult {
        // First round of sweeping.
        let mut concurrent_sweep_complete = self.is_concurrent_sweeping_done();
        let start = TimeTicks::now();
        let mut main_thread_sweep_complete = self.perform_sweep_on_mutator_thread(
            max_duration,
            scope,
            if concurrent_sweep_complete {
                MutatorThreadSweepingMode::All
            } else {
                MutatorThreadSweepingMode::OnlyFinalizers
            },
        );
        if main_thread_sweep_complete && !concurrent_sweep_complete && self.is_concurrent_sweeping_done() {
            // Concurrent sweeping finished while processing the first round. Use the
            // left over time for a second round to avoid scheduling another task.
            max_duration.sub_assign(TimeTicks::now().sub(start));
            if gt_strong_ordering_2(
                max_duration.cmp(TimeDelta::from_milliseconds(0)),
                CmpUnspecifiedParam { _empty: 0 },
            ) {
                concurrent_sweep_complete = true;
                main_thread_sweep_complete =
                    self.perform_sweep_on_mutator_thread(max_duration, scope, MutatorThreadSweepingMode::All);
            }
        }
        if main_thread_sweep_complete {
            if !concurrent_sweep_complete {
                return SweepResult::MainThreadDoneConcurrentInProgress;
            } else {
                check!(!self.is_in_progress, c"!is_in_progress_");
                return SweepResult::FullyDone;
            }
        }
        SweepResult::InProgress
    }

    #[inline]
    pub unsafe fn schedule_incremental_sweeping(&self, delay: optional_3<TimeDelta>) {
        rt::dcheck!(self.config.sweeping_type as u8 >= HeapSweepingType::Incremental as u8);
        if !self.foreground_task_runner.to_bool() {
            return;
        }
        self.m().low_priority_task_ran = false;
        self.incremental_sweeper_handle.cancel_if_non_empty();
        self.incremental_sweeper_handle.assign_move(Ptr::to(
            &mut rt::scoped(IncrementalSweepTask::post(
                self.p(),
                self.foreground_task_runner.p(),
                FOREGROUND_REGULAR_PRIORITY,
                delay,
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn schedule_low_priority_incremental_sweeping(&self, delay: optional_3<TimeDelta>) {
        rt::dcheck!(self.config.sweeping_type as u8 >= HeapSweepingType::Incremental as u8);
        if !self.low_priority_foreground_task_runner.to_bool() {
            return;
        }
        self.incremental_sweeper_low_priority_handle.cancel_if_non_empty();
        self.incremental_sweeper_low_priority_handle.assign_move(Ptr::to(
            &mut rt::scoped(IncrementalSweepTask::post(
                self.p(),
                self.low_priority_foreground_task_runner.p(),
                FOREGROUND_LOW_PRIORITY,
                delay,
            ))
            .0,
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn schedule_concurrent_sweeping(&self) {
        rt::dcheck!(self.config.sweeping_type as u8 >= HeapSweepingType::IncrementalAndConcurrent as u8);
        self.concurrent_sweeper_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                self.platform.dyn_post_job(
                    BACKGROUND_REGULAR_PRIORITY,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>,
                        >(ConcurrentSweepTask::new(
                            self.platform,
                            self.heap.heap(),
                            self.space_states.p(),
                            self.empty_normal_pages.p(),
                            self.empty_large_pages.p(),
                            self.config.free_memory_handling,
                        )))
                        .0,
                    )),
                ),
            )
            .0,
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn cancel_all_sweeping_tasks(&self) {
        if self.incremental_sweeper_handle.to_bool() {
            self.incremental_sweeper_handle.cancel();
        }
        if self.incremental_sweeper_low_priority_handle.to_bool() {
            self.incremental_sweeper_low_priority_handle.cancel();
        }
        if self.concurrent_sweeper_handle.to_bool() && self.concurrent_sweeper_handle.is_valid() {
            self.concurrent_sweeper_handle.cancel();
        }
    }

    #[inline]
    pub unsafe fn synchronize_and_finalize_concurrent_and_incremental_sweeping(&self) {
        // The precondition for this call is that actual sweeping is done. So all
        // that's left is potentially invoking finalizers.

        self.cancel_all_sweeping_tasks();
        // DCHECK(std::all_of(space_states.begin(), space_states.end(), [](const SweepingState& state) { return
        //     state.unswept_pages.is_empty(); }));
        // DCHECK(empty_normal_pages.unswept_pages.is_empty());
        // DCHECK(empty_large_pages.unswept_pages.is_empty());
        let finalizer = SweepFinalizer::new(
            self.platform,
            self.stats_collector,
            *SWEEP_WITHOUT_SPACE_ASSIGNMENT.p(),
            self.unused_destroyed_normal_pages.p(),
            self.config.free_memory_handling,
            EmptyPageHandling::Destroy,
        );
        finalizer.finalize(self.space_states.p());
        finalizer.finalize_sweeping_state(self.empty_normal_pages.p());
        finalizer.finalize_sweeping_state(self.empty_large_pages.p());
    }
}

impl Sweeper {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().heap = heap;
        self.m().impl_ = make_unique_sweeper_impl(heap);
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    /// Starts sweeping. Assumes that the heap holds no linear allocation buffers.
    /// Will not finish sweeping in case SweepingConfig::sweeping_type is
    /// SweepingType::Atomic but rely on the caller to finish sweeping
    /// immediately.
    pub unsafe fn start(&self, config: SweepingConfig) { self.impl_.start(config); }

    /// Returns true when sweeping was finished and false if it was not running or
    /// couldn't be finished due to being a recursive sweep call.
    pub unsafe fn finish_if_running(&self) -> bool { self.impl_.finish_if_running() }

    pub unsafe fn finish_if_out_of_work(&self) { self.impl_.finish_if_out_of_work(); }

    pub unsafe fn wait_for_concurrent_sweeping_for_testing(&self) {
        self.impl_.wait_for_concurrent_sweeping_for_testing();
    }

    /// sweep_for_allocation_if_running sweeps the given `space` until a slot that can
    /// fit an allocation of `min_wanted_size` bytes is found. Returns true if a
    /// slot was found. Aborts after `max_duration`.
    pub unsafe fn sweep_for_allocation_if_running(
        &self,
        space: Ptr<BaseSpace>,
        size: usize,
        max_duration: TimeDelta,
    ) -> bool {
        self.impl_.sweep_for_allocation_if_running(space, size, max_duration)
    }

    pub unsafe fn is_sweeping_on_mutator_thread(&self) -> bool { self.impl_.is_sweeping_on_mutator_thread() }

    pub unsafe fn is_sweeping_in_progress(&self) -> bool { self.impl_.is_sweeping_in_progress() }

    /// Assist with sweeping. Returns true if sweeping is done.
    pub unsafe fn perform_sweep_on_mutator_thread(
        &self,
        max_duration: TimeDelta,
        scope_id: StatsCollectorScopeId,
    ) -> bool {
        self.impl_.perform_sweep_on_mutator_thread(max_duration, scope_id, MutatorThreadSweepingMode::All)
    }
}

impl SweepingOnMutatorThreadObserver {
    pub unsafe fn construct(&self, sweeper: Ptr<Sweeper>) {
        self.m().vptr = Ptr::new(rt::table!(SWEEPING_ON_MUTATOR_THREAD_OBSERVER_VTABLE));
        self.m().sweeper = sweeper;
        self.sweeper.impl_.add_mutator_thread_sweeping_observer(self.p());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SWEEPING_ON_MUTATOR_THREAD_OBSERVER_VTABLE));
        self.sweeper.impl_.remove_mutator_thread_sweeping_observer(self.p());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/sweeper.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
