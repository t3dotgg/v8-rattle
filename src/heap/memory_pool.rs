// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{Platform, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseTimeTicks, AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_SEQ_CST, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, make_move_iterator};
use crate::lib::memory::{
    UniquePtrCancelableTaskManager, UniquePtrReleasePooledChunksTask, UniquePtrTask, allocator, make_unique_2,
};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBasePooledPage, OptionalMoveBasePooledVirtualMemory, OptionalMoveBaseVirtualMemory,
    __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_340_VALUE, SOURCE_LOCATION_IMPL_512_VALUE, source_location};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::{pair, swap_ref_2};
use crate::lib::vector::{VectorConstructTransaction, VectorLargePage, VectorPooledPage, erase_if, vector};
use crate::src::base::container_utils;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::builtins::torque_runtime::Construct_2;
use crate::src::copies::lib::memory::make_unique_release_pooled_chunks_task;
use crate::src::copies::lib::vector::{erase_if_large_page, erase_if_pooled_page};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::utils::allocation::VirtualMemory;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapFlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GetDestroySlotFn, P, RawHashSetConstIteratorIsolatePtrFlatHashMapPolicyPooledPage, RawHashSetPooledPage, Value,
    eq_4, ne, ne_const_iterator_2, raw_hash_set, raw_hash_set_iterator,
};
use rt::offset_of;

/// PooledPage converts a metadata object into a pooled entry. The metadata entry
/// should be considered invalid after invoking `Create()`. PooledPage takes over
/// memory reservations from the MemoryChunk and the metadata objects.
///
/// The purpose of PooledPage is making explicit where destructors are called and
/// memory is freed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPage {
    pub uninitialized_metadata: *mut rt::c_void,
    /// The reservation that was previously used by MemoryChunk.
    pub reservation: VirtualMemory,
    pub epoch: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPageResult {
    pub uninitialized_metadata: *mut rt::c_void,
    pub uninitialized_chunk: AddressRegion,
}

impl PooledPage {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).uninitialized_metadata = (*p1).uninitialized_metadata;
        VirtualMemory::construct_move(&raw mut (*this).reservation, &raw mut (*p1).reservation);
        (*this).epoch = (*p1).epoch;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).uninitialized_metadata = (*p1).uninitialized_metadata;
        VirtualMemory::assign_move(&raw mut (*this).reservation, &raw mut (*p1).reservation);
        (*this).epoch = (*p1).epoch;
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VirtualMemory::size(&raw const (*this).reservation) }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch }
}

impl rt::Destroy for PooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PooledPage) { PooledPage::destroy(this) }
}

impl ConstructCopy<*mut PooledPage, 0, (), (), (), (), (), (), (), (), (), (), 0> for PooledPage {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PooledPage::construct_move(this, p1) }
}

impl AssignMove<*mut PooledPage, (), ()> for PooledPage {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { PooledPage::assign_move(this, p1) }
}

pub trait Epoch: Sized {
    unsafe fn epoch(this: *const Self) -> usize;
}

impl Epoch for PooledPage {
    #[inline(always)]
    unsafe fn epoch(this: *const Self) -> usize { PooledPage::epoch(this) }
}

/// Pool that keeps memory cached until explicitly flushed. The pool assumes that
/// memory can be freely reused and globally shared. E.g., pages entering the
/// pool can immediately be reused by some other Isolate.
///
/// Currently used for pages and zone reservations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool {
    pub isolate_group: *mut IsolateGroup,
    pub config: MemoryPoolConfig,
    pub task_disabled: atomic<bool, AtomicBaseBool>,
    pub page_pool: PoolImpl<PooledPage>,
    pub zone_pool: PoolImpl<PooledVirtualMemory>,
    pub large_pool: LargePagePoolImpl,
    pub current_epoch: AtomicUsize,
    pub posted_time: atomic<TimeTicks, AtomicBaseTimeTicks>,
    pub cancellable_task_manager: UniquePtrCancelableTaskManager,
}

/// Config struct used to initialize MemoryPool. We save the flags in it and
/// don't use v8_flags directly to avoid races (especially for tests using
/// FlagScope).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPoolConfig {
    pub single_threaded: bool,
    pub share_memory_on_teardown: bool,
    pub trace_gc_nvp: bool,
    pub max_large_page_pool_size: usize,
    pub timeout_in_sec: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PoolReleaseStats {
    pub removed_entries: usize,
    pub pool_emptied: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PoolImpl<PoolEntry> {
    pub config: MemoryPoolConfig,
    pub local_pools: flat_hash_map<
        *mut Isolate,
        vector<PoolEntry, allocator<PoolEntry>>,
        HashEqHash<*mut Isolate>,
        HashEqEq<*mut Isolate>,
        allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
    >,
    pub shared_pool: vector<PoolEntry, allocator<PoolEntry>>,
    pub mutex: Mutex,
}

impl<PoolEntry: Copy> PoolImpl<PoolEntry> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, config: MemoryPoolConfig) {
        (*this).config = config;
        (*this).local_pools = flat_hash_map::<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >::new();
        (*this).shared_pool = vector::<PoolEntry, allocator<PoolEntry>>::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        PoolEntry: Destroy<(), (), (), 0, 0, 0>,
        raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: P,
    {
        Mutex::destroy(&raw mut (*this).mutex);
        vector::<PoolEntry, allocator<PoolEntry>>::destroy_2(&raw mut (*this).shared_pool);
        flat_hash_map::<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >::destroy_3(&raw mut (*this).local_pools);
    }

    pub unsafe fn tear_down(this: *mut Self)
    where
        PoolEntry: Destroy<(), (), (), 0, 0, 0>,
    {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_mutrtcvoid(
            &raw mut (*this).local_pools.base.base,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        vector::<PoolEntry, allocator<PoolEntry>>::clear_2(&raw mut (*this).shared_pool);
    }

    pub unsafe fn put_local(this: *mut Self, isolate: *mut Isolate, entry: *mut PoolEntry)
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        PoolEntry:
            ConstructCopy<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> + Destroy<(), (), (), 0, 0, 0>,
        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>: Value,
    {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        vector::<PoolEntry, allocator<PoolEntry>>::emplace_back_5::<*mut PoolEntry>(RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::index_key(&raw mut (*this).local_pools.base, &raw const isolate), entry);
    }

    pub unsafe fn get(
        ret: *mut optional_2<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) where
        PoolEntry: rt::Destroy
            + ConstructCopy<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Destroy<(), (), (), 0, 0, 0>,
    {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::find::<
            *mut Isolate,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            (),
            (),
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
        if eq_4::<
            FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
        >(
            &raw const it,
            &raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::end::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector::<PoolEntry, allocator<PoolEntry>>::empty(&raw const (*this).shared_pool) {
                rt::object!(
                    PoolEntry,
                    shared_entry = <PoolEntry as ConstructCopy<
                        *mut PoolEntry,
                        0,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        0,
                    >>::construct_copy(
                        vector::<PoolEntry, allocator<PoolEntry>>::back(&raw mut (*this).shared_pool)
                    )
                );
                vector::<PoolEntry, allocator<PoolEntry>>::pop_back_2(&raw mut (*this).shared_pool);
                optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::construct_from_v(ret, shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::begin::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base);
        }
        if ne::<
            FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
        >(
            &raw const it,
            &raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::end::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base),
        ) {
            let entries = &raw mut (*raw_hash_set_iterator::<
                FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >::arrow(&raw const it))
            .second;
            rt::object!(
                PoolEntry,
                local_entry = <PoolEntry as ConstructCopy<
                    *mut PoolEntry,
                    0,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    0,
                >>::construct_copy(vector::<PoolEntry, allocator<PoolEntry>>::back(
                    entries
                ))
            );
            vector::<PoolEntry, allocator<PoolEntry>>::pop_back_2(entries);
            if vector::<PoolEntry, allocator<PoolEntry>>::empty(entries) {
                raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_raw_hash_set_iterator_2(&raw mut (*this).local_pools.base.base, it);
            }
            optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::construct_from_v(ret, local_entry);
            return;
        }
        *ret = optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn move_local_to_shared(this: *mut Self, isolate: *mut Isolate) -> bool
    where
        VectorConstructTransaction<PoolEntry, allocator<PoolEntry>, vector<PoolEntry, allocator<PoolEntry>>>:
            rt::Destroy,
        SplitBufferConstructTransaction<PoolEntry, allocator<PoolEntry>, __split_buffer<PoolEntry>>: rt::Destroy,
        __split_buffer<PoolEntry>: rt::Destroy,
        PoolEntry: ConstructCopy<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + AssignMove<*mut PoolEntry, (), ()>
            + Destroy<(), (), (), 0, 0, 0>,
    {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let it = raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::find::<
            *mut Isolate,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            (),
            (),
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
        if ne::<
            FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
        >(
            &raw const it,
            &raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::end::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base),
        ) {
            vector::<PoolEntry, allocator<PoolEntry>>::insert_with_last_ptr___wrap_iter_move_iterator(
                &raw mut (*this).shared_pool,
                __wrap_iter::<*const PoolEntry>::from_ptr(vector::<PoolEntry, allocator<PoolEntry>>::end(
                    &raw mut (*this).shared_pool,
                )),
                make_move_iterator::<PoolEntry>(vector::<PoolEntry, allocator<PoolEntry>>::begin(
                    &raw mut (*raw_hash_set_iterator::<
                        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                        map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    >::arrow(&raw const it))
                    .second,
                )),
                make_move_iterator::<PoolEntry>(vector::<PoolEntry, allocator<PoolEntry>>::end(
                    &raw mut (*raw_hash_set_iterator::<
                        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                        map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    >::arrow(&raw const it))
                    .second,
                )),
            );
            raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_raw_hash_set_iterator_2(&raw mut (*this).local_pools.base.base, it);
        }
        !vector::<PoolEntry, allocator<PoolEntry>>::empty(&raw const (*this).shared_pool)
    }

    pub unsafe fn release_shared(this: *mut Self)
    where
        PoolEntry: Destroy<(), (), (), 0, 0, 0>,
    {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        vector::<PoolEntry, allocator<PoolEntry>>::clear_2(&raw mut (*this).shared_pool);
    }

    pub unsafe fn release_local(this: *mut Self)
    where
        raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: GetDestroySlotFn,
    {
        let _page_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::clear::<false, 32>(
            &raw mut (*this).local_pools.base.base,
        );
    }

    pub unsafe fn release_local_with_isolate(this: *mut Self, isolate: *mut Isolate)
    where
        PoolEntry: Destroy<(), (), (), 0, 0, 0>,
    {
        let _page_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase::<
            *mut Isolate,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            (),
            (),
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
    }

    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        flat_hash_map<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >: rt::Destroy,
        vector<PoolEntry, allocator<PoolEntry>>: rt::Destroy,
        PoolEntry: Destroy<(), (), (), 0, 0, 0>
            + AssignMove<*mut PoolEntry, (), ()>
            + Epoch
            + ConstructCopy<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>: Value,
        raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: P,
    {
        rt::scoped!(vector<PoolEntry, allocator<PoolEntry>>, entries_to_free = vector::<PoolEntry, allocator<PoolEntry>>::new());
        let mut pool_emptied = false;
        let collect_entries =
            PoolImplReleaseUpToClosure::<PoolEntry> { entries_to_free: &raw mut entries_to_free, release_epoch };
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            // Release shared pages of isolates that were recently torn down.
            erase_if::<PoolEntry>(&raw mut (*this).shared_pool, collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(
                flat_hash_map<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    RawHashMapFlatHashMapPolicy<
                        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    >,
                >,
                non_empty_local_pools = flat_hash_map::<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    RawHashMapFlatHashMapPolicy<
                        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    >,
                >::new()
            );
            let mut begin =
                raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::begin::<
                    map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >(&raw mut (*this).local_pools.base.base);
            let end = raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::end::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base);
            while ne::<
                FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw const begin, &raw const end)
            {
                let parts = raw_hash_set_iterator::<
                    FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >::deref_2(&raw const begin);
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
                erase_if::<PoolEntry>(entries, collect_entries);
                if !vector::<PoolEntry, allocator<PoolEntry>>::empty(entries) {
                    raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::emplace::<
                        *const *mut Isolate,
                        vector<PoolEntry, allocator<PoolEntry>>,
                        *const *mut Isolate,
                        vector<PoolEntry, allocator<PoolEntry>>,
                    >(&raw mut non_empty_local_pools.base.base, isolate, entries);
                }
                raw_hash_set_iterator::<
                    FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >::inc(&raw mut begin);
            }
            swap_ref_2::<
                flat_hash_map<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    RawHashMapFlatHashMapPolicy<
                        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    >,
                >,
                false,
                HashEqHash<*mut Isolate>,
                HashEqEq<*mut Isolate>,
                (),
            >(&raw mut (*this).local_pools, &raw mut non_empty_local_pools);
            if raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::empty(
                &raw const (*this).local_pools.base.base,
            ) && vector::<PoolEntry, allocator<PoolEntry>>::empty(&raw const (*this).shared_pool)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats {
            removed_entries: vector::<PoolEntry, allocator<PoolEntry>>::size(&raw const entries_to_free),
            pool_emptied,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePagePoolImpl {
    pub config: MemoryPoolConfig,
    pub mutex: Mutex,
    pub pages: VectorPooledPage,
    pub total_size: usize,
}

impl LargePagePoolImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, config: MemoryPoolConfig) {
        (*this).config = config;
        Mutex::construct(&raw mut (*this).mutex);
        (*this).pages = VectorPooledPage::new();
        (*this).total_size = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorPooledPage::destroy_2(&raw mut (*this).pages);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledVirtualMemory {
    pub memory: VirtualMemory,
    pub epoch: usize,
}

impl PooledVirtualMemory {
    #[inline]
    pub unsafe fn construct(this: *mut Self, memory: *mut VirtualMemory, epoch: usize) {
        VirtualMemory::construct_move(&raw mut (*this).memory, memory);
        (*this).epoch = epoch;
    }

    #[inline]
    pub unsafe fn virtual_memory(this: *mut Self) -> *mut VirtualMemory { &raw mut (*this).memory }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch }
}

impl rt::Destroy for PooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut PooledVirtualMemory) { PooledVirtualMemory::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseStats {
    pub pages_removed: usize,
    pub large_pages_removed: usize,
    pub zone_reservations_removed: usize,
    pub pool_emptied: bool,
}

impl PooledVirtualMemory {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        VirtualMemory::construct_move(&raw mut (*this).memory, &raw mut (*p1).memory);
        (*this).epoch = (*p1).epoch;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VirtualMemory::assign_move(&raw mut (*this).memory, &raw mut (*p1).memory);
        (*this).epoch = (*p1).epoch;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VirtualMemory::destroy(&raw mut (*this).memory); }
}

impl ConstructCopy<*mut PooledVirtualMemory, 0, (), (), (), (), (), (), (), (), (), (), 0> for PooledVirtualMemory {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PooledVirtualMemory::construct_move(this, p1) }
}

impl AssignMove<*mut PooledVirtualMemory, (), ()> for PooledVirtualMemory {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { PooledVirtualMemory::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for PooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PooledVirtualMemory::destroy(this) }
}

impl Epoch for PooledVirtualMemory {
    #[inline(always)]
    unsafe fn epoch(this: *const Self) -> usize { PooledVirtualMemory::epoch(this) }
}

impl PooledPage {
    pub unsafe fn construct(
        this: *mut Self,
        uninitialized_metadata: *mut rt::c_void,
        reservation: *mut VirtualMemory,
        epoch: usize,
    ) {
        (*this).uninitialized_metadata = uninitialized_metadata;
        VirtualMemory::construct_move(&raw mut (*this).reservation, reservation);
        (*this).epoch = epoch;
    }

    /// Bottlenecks for converting metadata objects into the pooled page
    /// counterpart.
    pub unsafe fn create(ret: *mut Self, metadata: *mut NormalPage, epoch: usize) {
        // This method is called only on the main thread and only during the
        // atomic pause so a lock is not needed.
        // Ensure that release_all_allocated_memory() was called on the page.
        rt::object!(
            chunk_reservation = VirtualMemory::construct_move(BasePage::reserved_memory(metadata as *mut BasePage))
        );
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        NormalPage::destroy(metadata);
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), chunk_reservation);
            Self::construct(ret, metadata as *mut rt::c_void, t.live(), epoch);
        }
    }

    pub unsafe fn create_large_page(ret: *mut Self, metadata: *mut LargePage, epoch: usize) {
        // Ensure that release_all_allocated_memory() was called on the page.
        rt::object!(
            chunk_reservation = VirtualMemory::construct_move(BasePage::reserved_memory(metadata as *mut BasePage))
        );
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        LargePage::destroy(metadata);
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), chunk_reservation);
            Self::construct(ret, metadata as *mut rt::c_void, t.live(), epoch);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            if !VirtualMemory::is_reserved(&raw const (*this).reservation) {
                break 'body;
            }
            VirtualMemory::free(&raw mut (*this).reservation);
            rt::free((*this).uninitialized_metadata);
        }
        VirtualMemory::destroy(&raw mut (*this).reservation);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for PooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PooledPage::destroy(this) }
}

impl PooledPage {
    /// Transfers ownership to a `Result` that is then used by the callers to
    /// initialize the chunk and metadata.
    pub unsafe fn to_result(this: *mut Self) -> PooledPageResult {
        let uninitialized_chunk = *VirtualMemory::region(&raw const (*this).reservation);
        let uninitialized_metadata = (*this).uninitialized_metadata;
        // Reset the reservation without returning the memory which is now owned by
        // the caller of `Release()`.
        VirtualMemory::reset(&raw mut (*this).reservation);
        (*this).uninitialized_metadata = std::ptr::null_mut::<rt::c_void>();
        PooledPageResult { uninitialized_metadata, uninitialized_chunk }
    }
}

impl PoolImpl<PooledPage> {
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        let mut count: usize = 0;
        let mut begin = RawHashSetPooledPage::begin_const::<map_slot_type<*mut Isolate, VectorPooledPage>>(
            &raw const (*this).local_pools.base.base,
        );
        let end = RawHashSetPooledPage::end_const::<map_slot_type<*mut Isolate, VectorPooledPage>>(
            &raw const (*this).local_pools.base.base,
        );
        while ne_const_iterator_2::<
            FlatHashMapPolicy<*mut Isolate, VectorPooledPage>,
            map_slot_type<*mut Isolate, VectorPooledPage>,
        >(&raw const begin, &raw const end)
        {
            let entry = RawHashSetConstIteratorIsolatePtrFlatHashMapPolicyPooledPage::deref(&raw const begin);
            count = count.wrapping_add(VectorPooledPage::size(&raw const (*entry).second));
            RawHashSetConstIteratorIsolatePtrFlatHashMapPolicyPooledPage::inc(&raw mut begin);
        }
        count = count.wrapping_add(VectorPooledPage::size(&raw const (*this).shared_pool));
        count
    }

    pub unsafe fn local_size(this: *const Self, isolate: *mut Isolate) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        let it = RawHashSetPooledPage::find_const::<
            *mut Isolate,
            map_slot_type<*mut Isolate, VectorPooledPage>,
            (),
            (),
            HashEqHash<*mut Isolate>,
        >(&raw const (*this).local_pools.base.base, &raw const isolate);
        if ne_const_iterator_2::<
            FlatHashMapPolicy<*mut Isolate, VectorPooledPage>,
            map_slot_type<*mut Isolate, VectorPooledPage>,
        >(
            &raw const it,
            &RawHashSetPooledPage::end_const::<map_slot_type<*mut Isolate, VectorPooledPage>>(
                &raw const (*this).local_pools.base.base,
            ),
        ) {
            VectorPooledPage::size(
                &raw const (*RawHashSetConstIteratorIsolatePtrFlatHashMapPolicyPooledPage::arrow(&raw const it)).second,
            )
        } else {
            0
        }
    }

    pub unsafe fn shared_size(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        VectorPooledPage::size(&raw const (*this).shared_pool)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PoolImplReleaseUpToClosure<PoolEntry> {
    pub entries_to_free: *mut vector<PoolEntry, allocator<PoolEntry>>,
    pub release_epoch: usize,
}

impl<PoolEntry: Copy> PoolImplReleaseUpToClosure<PoolEntry> {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut PoolEntry) -> bool
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        PoolEntry: Epoch
            + ConstructCopy<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Destroy<(), (), (), 0, 0, 0>,
    {
        if <PoolEntry as Epoch>::epoch(entry) <= (*this).release_epoch {
            vector::<PoolEntry, allocator<PoolEntry>>::push_back_move_move_3((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl<PoolEntry: Copy> Call<*mut PoolEntry, bool, 0, (), 0> for PoolImplReleaseUpToClosure<PoolEntry>
where
    __split_buffer<PoolEntry>: rt::Destroy,
    PoolEntry: Epoch
        + ConstructCopy<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *mut PoolEntry) -> bool {
        PoolImplReleaseUpToClosure::<PoolEntry>::call(this, entry)
    }
}

impl LargePagePoolImpl {
    pub unsafe fn add(this: *mut Self, pages: *mut VectorLargePage, epoch: usize) -> bool {
        let mut added_to_pool = false;
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let max_total_size = (*this).config.max_large_page_pool_size.wrapping_mul(MB as usize);
        erase_if_large_page(
            pages,
            LargePagePoolImplAddClosure { this_: this, added_to_pool: &raw mut added_to_pool, epoch, max_total_size },
        );
        added_to_pool
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePagePoolImplAddClosure {
    pub this_: *mut LargePagePoolImpl,
    pub added_to_pool: *mut bool,
    pub epoch: usize,
    pub max_total_size: usize,
}

impl LargePagePoolImplAddClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, page: *mut LargePage) -> bool {
        if (*(*this).this_).total_size.wrapping_add(BasePage::size(page as *const BasePage)) > (*this).max_total_size {
            return false;
        }
        (*(*this).this_).total_size = (*(*this).this_).total_size.wrapping_add(BasePage::size(page as *const BasePage));
        {
            rt::temp!(t, PooledPage);
            VectorPooledPage::emplace_back_5::<*mut PooledPage>(&raw mut (*(*this).this_).pages, {
                PooledPage::create_large_page(t.p(), page, (*this).epoch);
                t.live()
            });
        }
        *(*this).added_to_pool = true;
        true
    }
}

impl Call<*mut LargePage, bool, 0, (), 0> for LargePagePoolImplAddClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, page: *mut LargePage) -> bool { LargePagePoolImplAddClosure::call(this, page) }
}

impl LargePagePoolImpl {
    pub unsafe fn remove(this: *mut Self, isolate: *mut Isolate, chunk_size: usize) -> optional<PooledPageResult> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let mut selected = VectorPooledPage::end(&raw mut (*this).pages);
        // Best-fit: Select smallest large page large with a size of at least
        // |chunk_size|. In case the page is larger than necessary, the next full GC
        // will trim down its size.
        let mut it = VectorPooledPage::begin(&raw mut (*this).pages);
        while !eq_wrap_iter::<PooledPage>(it, VectorPooledPage::end(&raw mut (*this).pages)) {
            'next: {
                let page_size = PooledPage::size(it.arrow());
                if page_size < chunk_size {
                    break 'next;
                }
                if eq_wrap_iter::<PooledPage>(selected, VectorPooledPage::end(&raw mut (*this).pages))
                    || page_size < PooledPage::size(selected.arrow())
                {
                    selected = it;
                }
            }
            __wrap_iter::<*mut PooledPage>::post_inc(&raw mut it, 0);
        }
        if eq_wrap_iter::<PooledPage>(selected, VectorPooledPage::end(&raw mut (*this).pages)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        rt::object!(result = PooledPage::construct_move(selected.deref()));
        (*this).total_size = (*this).total_size.wrapping_sub(PooledPage::size(result));
        VectorPooledPage::erase(&raw mut (*this).pages, __wrap_iter::<*const PooledPage>::from_ptr(selected));
        optional::from_v_5(&mut PooledPage::to_result(result))
    }

    pub unsafe fn release_all(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorPooledPage::clear_2(&raw mut (*this).pages);
        (*this).total_size = 0;
    }

    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(VectorPooledPage, entries_to_free = VectorPooledPage::new());
        let mut pool_emptied = false;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            erase_if_pooled_page(
                &raw mut (*this).pages,
                LargePagePoolImplReleaseUpToClosure {
                    this_: this,
                    entries_to_free: &raw mut entries_to_free,
                    release_epoch,
                },
            );
            if VectorPooledPage::empty(&raw const (*this).pages) {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: VectorPooledPage::size(&raw const entries_to_free), pool_emptied }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePagePoolImplReleaseUpToClosure {
    pub this_: *mut LargePagePoolImpl,
    pub entries_to_free: *mut VectorPooledPage,
    pub release_epoch: usize,
}

impl LargePagePoolImplReleaseUpToClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut PooledPage) -> bool {
        if PooledPage::epoch(entry) <= (*this).release_epoch {
            (*(*this).this_).total_size = (*(*this).this_).total_size.wrapping_sub(PooledPage::size(entry));
            VectorPooledPage::push_back_move_move_3((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl container_utils::Call<*mut PooledPage, bool, PooledPage, 0, 0, 0> for LargePagePoolImplReleaseUpToClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *mut PooledPage) -> bool {
        LargePagePoolImplReleaseUpToClosure::call(this, entry)
    }
}

impl LargePagePoolImpl {
    pub unsafe fn compute_total_size(this: *const Self) -> usize {
        let mut result: usize = 0;
        for entry in rt::each(
            VectorPooledPage::begin_const(&raw const (*this).pages).__i,
            VectorPooledPage::end_const(&raw const (*this).pages).__i,
        ) {
            result = result.wrapping_add(PooledPage::size(entry));
        }
        result
    }

    pub unsafe fn tear_down(this: *mut Self) {
        check!(VectorPooledPage::empty(&raw const (*this).pages), c"pages_.empty()");
    }
}

impl MemoryPool {
    /// Creates a pooled page with current epoch.
    pub unsafe fn create_pooled_page(ret: *mut PooledPage, this: *mut Self, metadata: *mut NormalPage) {
        PooledPage::create(
            ret,
            metadata,
            AtomicBaseUsize::load(&raw const (*this).current_epoch.base.base, MEMORY_ORDER_RELAXED),
        );
    }

    pub unsafe fn construct(this: *mut Self, isolate_group: *mut IsolateGroup, config: MemoryPoolConfig) {
        (*this).isolate_group = isolate_group;
        (*this).config = config;
        (*this).task_disabled = atomic::<bool, AtomicBaseBool>::from_d(false);
        PoolImpl::<PooledPage>::construct(&raw mut (*this).page_pool, config);
        PoolImpl::<PooledVirtualMemory>::construct(&raw mut (*this).zone_pool, config);
        LargePagePoolImpl::construct(&raw mut (*this).large_pool, config);
        (*this).current_epoch = AtomicUsize::from_d(0);
        (*this).posted_time = atomic::<TimeTicks, AtomicBaseTimeTicks>::new();
        (*this).cancellable_task_manager = make_unique_2::<CancelableTaskManager>();
    }
}

impl Construct_2<IsolateGroup, MemoryPoolConfig> for MemoryPool {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate_group: *mut IsolateGroup, config: MemoryPoolConfig) {
        MemoryPool::construct(this, isolate_group, config)
    }
}

impl MemoryPool {
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrCancelableTaskManager::destroy_2::<()>(&raw mut (*this).cancellable_task_manager);
        LargePagePoolImpl::destroy(&raw mut (*this).large_pool);
        PoolImpl::<PooledVirtualMemory>::destroy(&raw mut (*this).zone_pool);
        PoolImpl::<PooledPage>::destroy(&raw mut (*this).page_pool);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MemoryPool {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryPool::destroy(this) }
}

impl MemoryPool {
    /// Used to release the local page pool for this isolate on isolate teardown.
    /// If a task can be scheduled on another isolate, freeing of pooled pages will
    /// be delayed to give other isolates the chance to make use of its pooled
    /// pages. If this is not possible pages will be freed immediately.
    pub unsafe fn release_on_tear_down(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).config.share_memory_on_teardown {
            Self::release_immediately(this, isolate);
            return;
        }
        PoolImpl::<PooledPage>::move_local_to_shared(&raw mut (*this).page_pool, isolate);
        PoolImpl::<PooledVirtualMemory>::move_local_to_shared(&raw mut (*this).zone_pool, isolate);
        LargePagePoolImpl::release_all(&raw mut (*this).large_pool);
    }

    pub unsafe fn release_immediately(this: *mut Self, isolate: *mut Isolate) {
        PoolImpl::<PooledPage>::release_local_with_isolate(&raw mut (*this).page_pool, isolate);
        PoolImpl::<PooledVirtualMemory>::release_local_with_isolate(&raw mut (*this).zone_pool, isolate);
        LargePagePoolImpl::release_all(&raw mut (*this).large_pool);
    }

    /// Releases all the pooled pages immediately.
    pub unsafe fn release_all_immediately(this: *mut Self) {
        PoolImpl::<PooledPage>::release_local(&raw mut (*this).page_pool);
        PoolImpl::<PooledPage>::release_shared(&raw mut (*this).page_pool);
        PoolImpl::<PooledVirtualMemory>::release_local(&raw mut (*this).zone_pool);
        PoolImpl::<PooledVirtualMemory>::release_shared(&raw mut (*this).zone_pool);
        LargePagePoolImpl::release_all(&raw mut (*this).large_pool);
    }

    /// Tear down this page pool. Frees all pooled pages immediately.
    pub unsafe fn tear_down(this: *mut Self) {
        // Cancel all the scheduled releasing tasks first.
        CancelableTaskManager::cancel_and_wait((*this).cancellable_task_manager.arrow());
        PoolImpl::<PooledPage>::tear_down(&raw mut (*this).page_pool);
        PoolImpl::<PooledVirtualMemory>::tear_down(&raw mut (*this).zone_pool);
        LargePagePoolImpl::tear_down(&raw mut (*this).large_pool);
    }

    /// Released shared pool pages at least as old as `release_epoch`. Returns the
    /// number of freed pages.
    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> ReleaseStats {
        let PoolReleaseStats { removed_entries: pages_removed, pool_emptied: normal_pools_empty } =
            PoolImpl::<PooledPage>::release_up_to(&raw mut (*this).page_pool, release_epoch);
        let PoolReleaseStats { removed_entries: large_pages_removed, pool_emptied: large_pool_empty } =
            LargePagePoolImpl::release_up_to(&raw mut (*this).large_pool, release_epoch);
        let PoolReleaseStats { removed_entries: zone_reservations_removed, pool_emptied: zone_pool_empty } =
            PoolImpl::<PooledVirtualMemory>::release_up_to(&raw mut (*this).zone_pool, release_epoch);
        ReleaseStats {
            pages_removed,
            large_pages_removed,
            zone_reservations_removed,
            pool_emptied: normal_pools_empty && large_pool_empty && zone_pool_empty,
        }
    }

    /// Returns the number of pages in the local pool for the given isolate.
    pub unsafe fn get_count(this: *const Self, isolate: *mut Isolate) -> usize {
        PoolImpl::<PooledPage>::local_size(&raw const (*this).page_pool, isolate)
    }

    /// Returns the number of pages in the shared pool.
    pub unsafe fn get_shared_count(this: *const Self) -> usize {
        PoolImpl::<PooledPage>::shared_size(&raw const (*this).page_pool)
    }

    /// Returns the number of pages cached in all local pools and the shared pool.
    pub unsafe fn get_total_count(this: *const Self) -> usize {
        PoolImpl::<PooledPage>::size(&raw const (*this).page_pool)
    }

    /// Adds page to the pool.
    pub unsafe fn add(this: *mut Self, isolate: *mut Isolate, page: *mut MutablePage) {
        {
            rt::temp!(t, PooledPage);
            PooledPage::create(
                t.p(),
                page as *mut NormalPage,
                AtomicBaseUsize::load(&raw const (*this).current_epoch.base.base, MEMORY_ORDER_RELAXED),
            );
            PoolImpl::<PooledPage>::put_local(&raw mut (*this).page_pool, isolate, t.live());
        }
        Self::post_delayed_release_task_if_needed(this, isolate);
    }

    /// Tries to get page from the pool. Order of priority for pools:
    /// 1. Local pool for the isolate.
    /// 2. Shared pool.
    /// 3. Steal from another isolate.
    pub unsafe fn remove(this: *mut Self, isolate: *mut Isolate) -> optional<PooledPageResult> {
        let mut result = rt::room!(optional_2<PooledPage, OptionalMoveBasePooledPage>);
        PoolImpl::<PooledPage>::get(&raw mut result, &raw mut (*this).page_pool, isolate);
        let _result = rt::guard(&raw mut result);
        if !optional_2::<PooledPage, OptionalMoveBasePooledPage>::to_bool(&raw const result) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_5(&mut PooledPage::to_result(
            optional_2::<PooledPage, OptionalMoveBasePooledPage>::arrow_mut_2(&raw mut result),
        ))
    }

    pub unsafe fn add_large(this: *mut Self, isolate: *mut Isolate, pages: *mut VectorLargePage) {
        LargePagePoolImpl::add(
            &raw mut (*this).large_pool,
            pages,
            AtomicBaseUsize::load(&raw const (*this).current_epoch.base.base, MEMORY_ORDER_RELAXED),
        );
        Self::post_delayed_release_task_if_needed(this, isolate);
    }

    /// Tries to get a large page from the pool with at least `chunk_size` usable
    /// bytes.
    pub unsafe fn remove_large(
        this: *mut Self,
        isolate: *mut Isolate,
        chunk_size: usize,
    ) -> optional<PooledPageResult> {
        LargePagePoolImpl::remove(&raw mut (*this).large_pool, isolate, chunk_size)
    }

    /// Adds a zone reservation to the pool. A zone reservation doesn't need to
    /// be necessarily associated with an `isolate` (i.e. `isolate` may be
    /// nullptr).
    pub unsafe fn add_zone_reservation(this: *mut Self, isolate: *mut Isolate, zone_reservation: *mut VirtualMemory) {
        {
            rt::temp!(t, VirtualMemory);
            rt::temp!(t_2, PooledVirtualMemory);
            PooledVirtualMemory::construct(
                t_2.p(),
                {
                    VirtualMemory::construct_move(t.p(), zone_reservation);
                    t.live()
                },
                AtomicBaseUsize::load(&raw const (*this).current_epoch.base.base, MEMORY_ORDER_RELAXED),
            );
            PoolImpl::<PooledVirtualMemory>::put_local(&raw mut (*this).zone_pool, isolate, t_2.live());
        }
        Self::post_delayed_release_task_if_needed(this, isolate);
    }

    /// Tries to get a zone reservation from the pool. See Remove() for details.
    /// A zone reservation doesn't need to be necessarily associated with an
    /// `isolate` (i.e. `isolate` may be nullptr).
    pub unsafe fn remove_zone_reservation(
        ret: *mut optional_2<VirtualMemory, OptionalMoveBaseVirtualMemory>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) {
        let mut result = rt::room!(optional_2<PooledVirtualMemory, OptionalMoveBasePooledVirtualMemory>);
        PoolImpl::<PooledVirtualMemory>::get(&raw mut result, &raw mut (*this).zone_pool, isolate);
        let _result = rt::guard(&raw mut result);
        if optional_2::<PooledVirtualMemory, OptionalMoveBasePooledVirtualMemory>::to_bool(&raw const result) {
            optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::construct_from_v(
                ret,
                PooledVirtualMemory::virtual_memory(optional_2::<
                    PooledVirtualMemory,
                    OptionalMoveBasePooledVirtualMemory,
                >::arrow_mut_2(&raw mut result)),
            );
        } else {
            *ret = optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::from_nullopt_t(NULLOPT);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleasePooledChunksTask {
    pub base: CancelableTask,
    pub config: MemoryPoolConfig,
    pub isolate: *mut Isolate,
    pub pool: *mut MemoryPool,
    pub release_epoch: usize,
}

impl ReleasePooledChunksTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        config: MemoryPoolConfig,
        isolate: *mut Isolate,
        pool: *mut MemoryPool,
        release_epoch: usize,
    ) {
        CancelableTask::construct_from_cancelable_task_manager(
            this as *mut CancelableTask,
            if config.single_threaded && !isolate.is_null() {
                Isolate::cancelable_task_manager(isolate)
            } else {
                (*pool).cancellable_task_manager.get()
            },
        );
        (*this).base.base_cancelable.vptr = &raw const RELEASE_POOLED_CHUNKS_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const RELEASE_POOLED_CHUNKS_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).config = config;
        (*this).isolate = isolate;
        (*this).pool = pool;
        (*this).release_epoch = release_epoch;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        let stats = MemoryPool::release_up_to((*this).pool, (*this).release_epoch);
        if (*this).config.trace_gc_nvp {
            // Run printing on *some* isolate. The isolate field may be destroyed -
            // it's only used for posting a task on the single threaded configuration.
            IsolateGroup::find_another_isolate_locked(
                (*(*this).pool).isolate_group,
                std::ptr::null_mut::<Isolate>(),
                ReleasePooledChunksTaskRunInternalClosure { stats: &raw const stats },
            );
        }
        // Repost itself to the next heartbeat only if pool is not fully emptied.
        if !stats.pool_emptied {
            MemoryPool::post_delayed_release_task(
                (*this).pool,
                (*this).isolate,
                TimeDelta::from_seconds((*this).config.timeout_in_sec as isize),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleasePooledChunksTaskRunInternalClosure {
    pub stats: *const ReleaseStats,
}

impl ReleasePooledChunksTaskRunInternalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate) {
        Isolate::print_with_timestamp(
            isolate,
            c"Memory pool: Removed pages: %zu, removed large pages: %zu, removed zone reservations: %zu\n".as_ptr(),
            rt::va!(
                (*(*this).stats).pages_removed,
                (*(*this).stats).large_pages_removed,
                (*(*this).stats).zone_reservations_removed
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleasePooledChunksTaskVtable {
    pub destroy: unsafe fn(*mut ReleasePooledChunksTask),
    pub delete: unsafe fn(*mut ReleasePooledChunksTask),
    pub run: unsafe fn(*mut ReleasePooledChunksTask),
    pub run_internal: unsafe fn(*mut ReleasePooledChunksTask),
}

pub static RELEASE_POOLED_CHUNKS_TASK_VTABLE: rt::Const<(
    rt::VTable<ReleasePooledChunksTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReleasePooledChunksTaskVtable {
            destroy: ReleasePooledChunksTask::destroy,
            delete: |p0| unsafe {
                ReleasePooledChunksTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ReleasePooledChunksTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ReleasePooledChunksTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                ReleasePooledChunksTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task))
                        as *mut ReleasePooledChunksTask,
                )
            },
            delete: |p0| unsafe {
                ReleasePooledChunksTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task))
                        as *mut ReleasePooledChunksTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl MemoryPool {
    pub unsafe fn post_delayed_release_task(this: *mut Self, isolate: *mut Isolate, delay: TimeDelta) {
        // With these scheme, a pooled page may be reclaimed in [timeout, 2 * timeout)
        // second. This helps to prevent the case when a page is too prematurely
        // freed, e.g. when a GC runs right before the task is executed.
        let release_epoch =
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).current_epoch.base, 1, MEMORY_ORDER_RELAXED);
        rt::scoped!(
            UniquePtrReleasePooledChunksTask,
            task = make_unique_release_pooled_chunks_task((*this).config, isolate, this, release_epoch)
        );
        if (*this).config.single_threaded && !isolate.is_null() {
            TaskRunner::post_delayed_task(
                rt::scoped(Isolate::task_runner(isolate)).0.arrow(),
                UniquePtrTask::from_unique_ptr_release_pooled_chunks_task(&raw mut task),
                TimeDelta::in_seconds_f(&raw const delay),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_340_VALUE.p() }),
            );
        } else {
            // We use priority `UserVisible` to avoid priority inversion with the main
            // thread when taking a global lock to work with the memory pool.
            Platform::post_delayed_task_on_worker_thread(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrTask::from_unique_ptr_release_pooled_chunks_task(&raw mut task),
                TimeDelta::in_seconds_f(&raw const delay),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_512_VALUE.p() }),
            );
        }
        AtomicBaseTimeTicks::store(&raw mut (*this).posted_time.base, TimeTicks::now(), MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn post_delayed_release_task_if_needed(this: *mut Self, isolate: *mut Isolate) {
        // Allow some seconds slack if the task was not executed. This could happen if
        // the worker thread on which the task was scheduled has died.
        let pool_timeout = (*this).config.timeout_in_sec;
        if pool_timeout == 0 || AtomicBaseBool::load(&raw const (*this).task_disabled.base, MEMORY_ORDER_SEQ_CST) {
            return;
        }
        let delta = TimeDelta::from_seconds(pool_timeout as isize).add(TIME_SLACK);
        let now = TimeTicks::now();
        let deadline =
            AtomicBaseTimeTicks::load(&raw const (*this).posted_time.base, MEMORY_ORDER_RELAXED).base.add(delta);
        if gt_strong_ordering_2(now.base.cmp(deadline.base), CmpUnspecifiedParam { _empty: 0 }) {
            Self::post_delayed_release_task(this, isolate, TimeDelta::new());
        }
    }
}

/// Allow some seconds slack if the task was not executed. This could happen if
/// the worker thread on which the task was scheduled has died.
pub const TIME_SLACK: TimeDelta = TimeDelta { delta: 4000000 };

impl MemoryPool {
    pub unsafe fn cancel_and_wait_for_task_to_finish_for_testing(this: *mut Self) {
        CancelableTaskManager::cancel_and_wait((*this).cancellable_task_manager.arrow());
        AtomicBaseBool::store(&raw mut (*this).task_disabled.base, true, MEMORY_ORDER_SEQ_CST);
    }

    pub unsafe fn reenable_task_for_testing(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).task_disabled.base, false, MEMORY_ORDER_SEQ_CST);
    }
}
