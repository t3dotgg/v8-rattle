// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h

use std::ptr;
use crate::include::v8_internal::MB;
use crate::include::v8_maybe::{Dtor, OpAssign};
use crate::include::v8_platform::{Platform, Task, TaskPriority, TaskRunner, TaskVtable};
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, AtomicTimeTicks, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, make_move_iterator};
use crate::lib::memory::{ConstructWithIsolateGroup, Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::optional::{NULLOPT, __optional_destruct_base, __optional_move_base, optional, optional_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::lib::utility::{pair, swap_mut_4};
use crate::lib::vector::{RemoveIf, VectorConstructTransaction, erase_if, erase_if_2, vector};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, flat_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GetDestroySlotFn, POf, Value, eq_2, ne, raw_hash_set_2, raw_hash_set_iterator,
};
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::lib::optional::{OptionalPooledPage, OptionalPooledVirtualMemory, OptionalVirtualMemory};
#[cfg(feature = "v8")]
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_341_VALUE, SOURCE_LOCATION_IMPL_515_VALUE, source_location};
#[cfg(feature = "v8")]
use crate::src::copies::lib::memory::make_unique_release_pooled_chunks_task;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::base_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::init::isolate_group::IsolateGroup;
#[cfg(feature = "v8")]
use crate::src::init::v8::V8;
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use rt::offset_of;

/// PooledPage converts a metadata object into a pooled entry. The metadata entry
/// should be considered invalid after invoking `Create()`. PooledPage takes over
/// memory reservations from the MemoryChunk and the metadata objects.
///
/// The purpose of PooledPage is making explicit where destructors are called and
/// memory is freed.
#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
impl PooledPage {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).uninitialized_metadata = (*other).uninitialized_metadata;
        VirtualMemory::construct_move(&raw mut (*this).reservation, &raw mut (*other).reservation);
        (*this).epoch = (*other).epoch;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).uninitialized_metadata = (*other).uninitialized_metadata;
        VirtualMemory::assign_move(&raw mut (*this).reservation, &raw mut (*other).reservation);
        (*this).epoch = (*other).epoch;
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VirtualMemory::size(&raw const (*this).reservation) }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch }
}

#[cfg(feature = "v8")]
impl rt::Destroy for PooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PooledPage) { PooledPage::destroy(this) }
}

#[cfg(feature = "v8")]
rt::forward!(PooledPage as Ctor<*mut PooledPage, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "v8")]
rt::forward!(PooledPage as OpAssign<*mut PooledPage, (), (), ()>: op_assign(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
#[cfg(feature = "v8")]
rt::forward!(PooledPage as Epoch: epoch(this: *const Self) -> usize = Self::epoch);

/// Pool that keeps memory cached until explicitly flushed. The pool assumes that
/// memory can be freely reused and globally shared. E.g., pages entering the
/// pool can immediately be reused by some other Isolate.
///
/// Currently used for pages and zone reservations.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool {
    pub isolate_group: *mut IsolateGroup,
    pub config: MemoryPoolConfig,
    pub task_disabled: AtomicBool,
    pub page_pool: PoolImpl<PooledPage>,
    pub zone_pool: PoolImpl<PooledVirtualMemory>,
    pub large_pool: LargePagePoolImpl,
    pub current_epoch: atomic<usize, AtomicBaseTrue<usize>>,
    pub posted_time: AtomicTimeTicks,
    pub cancellable_task_manager: unique_ptr<CancelableTaskManager, default_delete<CancelableTaskManager>>,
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

#[cfg(feature = "v8")]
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
        raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
    >,
    pub shared_pool: vector<PoolEntry, allocator<PoolEntry>>,
    pub mutex: Mutex,
}

#[cfg(feature = "v8")]
impl<PoolEntry: Copy> PoolImpl<PoolEntry> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, config: MemoryPoolConfig) {
        (*this).config = config;
        (*this).local_pools = flat_hash_map::new();
        (*this).shared_pool = vector::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        PoolEntry: Dtor<(), (), (), 0, 0, 0>,
        raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: POf,
    {
        // DCHECK(local_pools.empty());
        // DCHECK(shared_pool.empty());
        Mutex::destroy(&raw mut (*this).mutex);
        vector::<PoolEntry, allocator<PoolEntry>>::destroy_2(&raw mut (*this).shared_pool);
        flat_hash_map::<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >::destroy_2(&raw mut (*this).local_pools);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn tear_down(this: *mut Self)
    where
        PoolEntry: Dtor<(), (), (), 0, 0, 0>,
    {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_mutrtcvoid(
            &raw mut (*this).local_pools.base.base,
            &ptr::null_mut::<rt::c_void>(),
        );
        // DCHECK(local_pools.empty());
        vector::<PoolEntry, allocator<PoolEntry>>::clear_2(&raw mut (*this).shared_pool);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn put_local(this: *mut Self, isolate: *mut Isolate, entry: *mut PoolEntry)
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        PoolEntry: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>,
        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>: Value,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        vector::<PoolEntry, allocator<PoolEntry>>::emplace_back_with_arg_3::<*mut PoolEntry>(
            raw_hash_map::index_flat_hash_map_policy_2::<
                _,
                vector<PoolEntry, allocator<PoolEntry>>,
                raw_hash_set_iterator<
                    FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >,
                (),
            >(&raw mut (*this).local_pools.base, &raw const isolate),
            entry,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get(
        ret: *mut optional_2<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) where
        PoolEntry:
            rt::Destroy + Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set_2::find_mut::<
            _,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            *mut Isolate,
            pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
        if eq_2(
            &raw const it,
            &raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            ),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector::empty(&raw const (*this).shared_pool) {
                rt::object!(
                    PoolEntry,
                    shared_entry = <PoolEntry as Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(
                        vector::back_mut(&raw mut (*this).shared_pool)
                    )
                );
                vector::<PoolEntry, allocator<PoolEntry>>::pop_back_2(&raw mut (*this).shared_pool);
                optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::construct_from_value(ret, shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set_2::begin_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            );
        }
        if ne(
            &raw const it,
            &raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            ),
        ) {
            let entries = &raw mut (*raw_hash_set_iterator::arrow(&raw const it)).second;
            // DCHECK(!entries.empty());
            rt::object!(
                PoolEntry,
                local_entry = <PoolEntry as Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(
                    vector::back_mut(entries)
                )
            );
            vector::<PoolEntry, allocator<PoolEntry>>::pop_back_2(entries);
            if vector::empty(entries) {
                raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_raw_hash_set_iterator_2(&raw mut (*this).local_pools.base.base, it);
            }
            optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::construct_from_value(ret, local_entry);
            return;
        }
        *ret = optional_2::from_nullopt_t(NULLOPT);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn move_local_to_shared(this: *mut Self, isolate: *mut Isolate) -> bool
    where
        VectorConstructTransaction<PoolEntry, allocator<PoolEntry>, vector<PoolEntry, allocator<PoolEntry>>>:
            rt::Destroy,
        SplitBufferConstructTransaction<PoolEntry, allocator<PoolEntry>, __split_buffer<PoolEntry>>: rt::Destroy,
        __split_buffer<PoolEntry>: rt::Destroy,
        PoolEntry: Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>
            + OpAssign<*mut PoolEntry, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = raw_hash_set_2::find_mut::<
            _,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            *mut Isolate,
            pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
        if ne(
            &raw const it,
            &raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            ),
        ) {
            // DCHECK(!it->second.empty());
            vector::<PoolEntry, allocator<PoolEntry>>::insert_copy_with_last_wrap_iter_4(
                &raw mut (*this).shared_pool,
                __wrap_iter::from_ptr(vector::end_mut(&raw mut (*this).shared_pool)),
                make_move_iterator(vector::begin_mut(&raw mut (*raw_hash_set_iterator::arrow(&raw const it)).second)),
                make_move_iterator(vector::end_mut(&raw mut (*raw_hash_set_iterator::arrow(&raw const it)).second)),
            );
            raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_raw_hash_set_iterator_2(&raw mut (*this).local_pools.base.base, it);
        }
        !vector::empty(&raw const (*this).shared_pool)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_shared(this: *mut Self)
    where
        PoolEntry: Dtor<(), (), (), 0, 0, 0>,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        vector::<PoolEntry, allocator<PoolEntry>>::clear_2(&raw mut (*this).shared_pool);
    }

    pub unsafe fn release_local(this: *mut Self)
    where
        raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: GetDestroySlotFn,
    {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::clear::<false, 32>(
            &raw mut (*this).local_pools.base.base,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_local_with_isolate(this: *mut Self, isolate: *mut Isolate)
    where
        PoolEntry: Dtor<(), (), (), 0, 0, 0>,
    {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        raw_hash_set_2::erase::<
            _,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            *mut Isolate,
            pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        flat_hash_map<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >: rt::Destroy,
        vector<PoolEntry, allocator<PoolEntry>>: rt::Destroy,
        PoolEntry: Epoch
            + Dtor<(), (), (), 0, 0, 0>
            + Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>
            + OpAssign<*mut PoolEntry, (), (), ()>,
        __wrap_iter<*mut PoolEntry>: RemoveIf<*mut PoolEntry>,
        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>: Value,
        raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: POf,
    {
        rt::scoped!(vector<PoolEntry, allocator<PoolEntry>>, entries_to_free = vector::<PoolEntry, allocator<PoolEntry>>::new());
        let mut pool_emptied = false;
        let collect_entries = {
            let entries_to_free = &raw mut entries_to_free;
            move |entry: *mut PoolEntry| -> bool {
                if <PoolEntry as Epoch>::epoch(entry) <= release_epoch {
                    vector::<PoolEntry, allocator<PoolEntry>>::push_back_move_2(entries_to_free, entry);
                    return true;
                }
                false
            }
        };
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            // Release shared pages of isolates that were recently torn down.
            erase_if(&raw mut (*this).shared_pool, collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(
                flat_hash_map<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                >,
                non_empty_local_pools = flat_hash_map::<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                >::new()
            );
            let mut begin = raw_hash_set_2::begin_mut::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base);
            let end = raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            );
            while ne(&raw const begin, &raw const end) {
                let parts = raw_hash_set_iterator::deref::<
                    *mut pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >(&raw const begin);
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
                erase_if(entries, collect_entries);
                if !vector::empty(entries) {
                    raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::emplace::<
                        *const *mut Isolate,
                        vector<PoolEntry, allocator<PoolEntry>>,
                        *const *mut Isolate,
                        vector<PoolEntry, allocator<PoolEntry>>,
                        (),
                    >(&raw mut non_empty_local_pools.base.base, isolate, entries);
                }
                raw_hash_set_iterator::inc(&raw mut begin);
            }
            swap_mut_4::<
                flat_hash_map<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                >,
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                false,
                HashEqHash<*mut Isolate>,
                HashEqEq<*mut Isolate>,
            >(&raw mut (*this).local_pools, &raw mut non_empty_local_pools);
            if raw_hash_set_2::empty(&raw const (*this).local_pools.base.base)
                && vector::empty(&raw const (*this).shared_pool)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: vector::size(&raw const entries_to_free), pool_emptied }
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePagePoolImpl {
    pub config: MemoryPoolConfig,
    pub mutex: Mutex,
    pub pages: vector<PooledPage, allocator<PooledPage>>,
    pub total_size: usize,
}

#[cfg(feature = "v8")]
impl LargePagePoolImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, config: MemoryPoolConfig) {
        (*this).config = config;
        Mutex::construct(&raw mut (*this).mutex);
        (*this).pages = vector::new();
        (*this).total_size = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // DCHECK(pages.empty());
        vector::destroy_2(&raw mut (*this).pages);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledVirtualMemory {
    pub memory: VirtualMemory,
    pub epoch: usize,
}

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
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

#[cfg(feature = "v8")]
impl PooledVirtualMemory {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        VirtualMemory::construct_move(&raw mut (*this).memory, &raw mut (*other).memory);
        (*this).epoch = (*other).epoch;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        VirtualMemory::assign_move(&raw mut (*this).memory, &raw mut (*other).memory);
        (*this).epoch = (*other).epoch;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VirtualMemory::destroy(&raw mut (*this).memory); }
}

#[cfg(feature = "v8")]
rt::forward!(PooledVirtualMemory as Ctor<*mut PooledVirtualMemory, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "v8")]
rt::forward!(PooledVirtualMemory as OpAssign<*mut PooledVirtualMemory, (), (), ()>: op_assign(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
#[cfg(feature = "v8")]
rt::forward!(PooledVirtualMemory as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(PooledVirtualMemory as Epoch: epoch(this: *const Self) -> usize = Self::epoch);

#[cfg(feature = "v8")]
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
        rt::dcheck!(!metadata.is_null());
        rt::dcheck!(BasePage::size(metadata as *const BasePage) == NormalPage::PAGE_SIZE as usize);
        rt::dcheck!(!BasePage::is_large(metadata as *const BasePage));
        rt::dcheck!(!BasePage::is_trusted(metadata as *const BasePage));
        rt::dcheck!(!BasePage::is_executable(metadata as *const BasePage));
        // Ensure that release_all_allocated_memory() was called on the page.
        rt::dcheck!(!MutablePage::contains_any_slots(metadata as *const MutablePage));
        rt::dcheck!(VirtualMemory::is_reserved(BasePage::reserved_memory(metadata as *mut BasePage)));
        rt::dcheck!(
            VirtualMemory::size(BasePage::reserved_memory(metadata as *mut BasePage))
                == BasePage::size(metadata as *const BasePage)
        );
        rt::object!(
            chunk_reservation = VirtualMemory::construct_move(BasePage::reserved_memory(metadata as *mut BasePage))
        );
        rt::dcheck!(VirtualMemory::size(chunk_reservation) == BasePage::size(metadata as *const BasePage));
        rt::dcheck!(VirtualMemory::address(chunk_reservation) == BasePage::chunk_address(metadata as *const BasePage));
        rt::dcheck!(!BasePage::is_read_only_page(metadata as *const BasePage));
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
        rt::dcheck!(!metadata.is_null());
        rt::dcheck!(BasePage::is_large(metadata as *const BasePage));
        // Ensure that release_all_allocated_memory() was called on the page.
        rt::dcheck!(!MutablePage::contains_any_slots(metadata as *const MutablePage));
        rt::object!(
            chunk_reservation = VirtualMemory::construct_move(BasePage::reserved_memory(metadata as *mut BasePage))
        );
        rt::dcheck!(VirtualMemory::size(chunk_reservation) == BasePage::size(metadata as *const BasePage));
        rt::dcheck!(VirtualMemory::address(chunk_reservation) == BasePage::chunk_address(metadata as *const BasePage));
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

#[cfg(feature = "v8")]
rt::forward!(PooledPage as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[cfg(feature = "v8")]
impl PooledPage {
    /// Transfers ownership to a `Result` that is then used by the callers to
    /// initialize the chunk and metadata.
    pub unsafe fn to_result(this: *mut Self) -> PooledPageResult {
        let uninitialized_chunk = *VirtualMemory::region(&raw const (*this).reservation);
        let uninitialized_metadata = (*this).uninitialized_metadata;
        // Reset the reservation without returning the memory which is now owned by
        // the caller of `Release()`.
        VirtualMemory::reset(&raw mut (*this).reservation);
        (*this).uninitialized_metadata = ptr::null_mut();
        PooledPageResult { uninitialized_metadata, uninitialized_chunk }
    }
}

pub trait Ctor<T, const N: usize, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>: Sized {
    unsafe fn ctor(this: *mut Self, other: T);
}

pub trait Epoch: Sized {
    unsafe fn epoch(this: *const Self) -> usize;
}

#[cfg(feature = "v8")]
impl LargePagePoolImpl {
    pub unsafe fn add(
        this: *mut Self,
        pages: *mut vector<*mut LargePage, allocator<*mut LargePage>>,
        epoch: usize,
    ) -> bool {
        let mut added_to_pool = false;
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        rt::dcheck!((*this).total_size == Self::compute_total_size(this));
        let max_total_size = (*this).config.max_large_page_pool_size.wrapping_mul(MB as usize);
        erase_if_2(pages, {
            let added_to_pool = &raw mut added_to_pool;
            move |page: *mut LargePage| -> bool {
                if (*this).total_size.wrapping_add(BasePage::size(page as *const BasePage)) > max_total_size {
                    return false;
                }
                (*this).total_size = (*this).total_size.wrapping_add(BasePage::size(page as *const BasePage));
                {
                    rt::temp!(t, PooledPage);
                    PooledPage::create_large_page(t.p(), page, epoch);
                    vector::emplace_back_with_arg_3::<*mut PooledPage>(&raw mut (*this).pages, t.live());
                }
                *added_to_pool = true;
                true
            }
        });
        rt::dcheck!((*this).total_size == Self::compute_total_size(this));
        added_to_pool
    }

    pub unsafe fn remove(this: *mut Self, isolate: *mut Isolate, chunk_size: usize) -> optional<PooledPageResult> {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut selected = vector::end_mut(&raw mut (*this).pages);
        rt::dcheck!((*this).total_size == Self::compute_total_size(this));
        // Best-fit: Select smallest large page large with a size of at least
        // |chunk_size|. In case the page is larger than necessary, the next full GC
        // will trim down its size.
        let mut it = vector::begin_mut(&raw mut (*this).pages);
        while !eq_wrap_iter(it, vector::end_mut(&raw mut (*this).pages)) {
            'next: {
                let page_size = PooledPage::size(it.arrow());
                if page_size < chunk_size {
                    break 'next;
                }
                if eq_wrap_iter(selected, vector::end_mut(&raw mut (*this).pages))
                    || page_size < PooledPage::size(selected.arrow())
                {
                    selected = it;
                }
            }
            __wrap_iter::post_inc(&raw mut it, 0);
        }
        if eq_wrap_iter(selected, vector::end_mut(&raw mut (*this).pages)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        rt::object!(result = PooledPage::construct_move(selected.deref()));
        (*this).total_size = (*this).total_size.wrapping_sub(PooledPage::size(result));
        vector::erase(&raw mut (*this).pages, __wrap_iter::from_ptr(selected));
        rt::dcheck!((*this).total_size == Self::compute_total_size(this));
        optional::from_value_4(&mut PooledPage::to_result(result))
    }

    pub unsafe fn release_all(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        vector::clear_2(&raw mut (*this).pages);
        (*this).total_size = 0;
    }

    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(vector<PooledPage, allocator<PooledPage>>, entries_to_free = vector::<PooledPage, allocator<PooledPage>>::new());
        let mut pool_emptied = false;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            crate::src::copies::lib::vector::erase_if(
                &raw mut (*this).pages,
                ReleaseUpToClosure { this_: this, entries_to_free: &raw mut entries_to_free, release_epoch },
            );
            if vector::empty(&raw const (*this).pages) {
                pool_emptied = true;
            }
            rt::dcheck!((*this).total_size == Self::compute_total_size(this));
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: vector::size(&raw const entries_to_free), pool_emptied }
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseUpToClosure {
    pub this_: *mut LargePagePoolImpl,
    pub entries_to_free: *mut vector<PooledPage, allocator<PooledPage>>,
    pub release_epoch: usize,
}

#[cfg(feature = "v8")]
rt::forward!(ReleaseUpToClosure as CallWithArgsAndArgs<*mut PooledPage, bool, PooledPage, (), 0, 0, 0>: call(this: *const Self, entry: *mut PooledPage) -> bool = Self::call);

#[cfg(feature = "v8")]
impl LargePagePoolImpl {
    pub unsafe fn compute_total_size(this: *const Self) -> usize {
        let mut result: usize = 0;
        for entry in rt::each(vector::begin(&raw const (*this).pages).__i, vector::end(&raw const (*this).pages).__i) {
            result = result.wrapping_add(PooledPage::size(entry));
        }
        result
    }

    pub unsafe fn tear_down(this: *mut Self) {
        check!(vector::empty(&raw const (*this).pages), c"pages_.empty()");
    }
}

#[cfg(feature = "v8")]
impl MemoryPool {
    /// Creates a pooled page with current epoch.
    pub unsafe fn create_pooled_page(ret: *mut PooledPage, this: *mut Self, metadata: *mut NormalPage) {
        PooledPage::create(
            ret,
            metadata,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const (*this).current_epoch.base.base,
                MEMORY_ORDER_RELAXED,
            ),
        );
    }

    pub unsafe fn construct(this: *mut Self, isolate_group: *mut IsolateGroup, config: MemoryPoolConfig) {
        (*this).isolate_group = isolate_group;
        (*this).config = config;
        (*this).task_disabled = AtomicBool::from_value(false);
        PoolImpl::construct(&raw mut (*this).page_pool, config);
        PoolImpl::construct(&raw mut (*this).zone_pool, config);
        LargePagePoolImpl::construct(&raw mut (*this).large_pool, config);
        (*this).current_epoch = atomic::from_value(0);
        (*this).posted_time = AtomicTimeTicks::new();
        (*this).cancellable_task_manager = make_unique_2();
    }
}

#[cfg(feature = "v8")]
rt::forward!(MemoryPool as ConstructWithIsolateGroup<IsolateGroup, MemoryPoolConfig>: construct(this: *mut Self, isolate_group: *mut IsolateGroup, config: MemoryPoolConfig) = Self::construct);

#[cfg(feature = "v8")]
impl MemoryPool {
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CancelableTaskManager, default_delete<CancelableTaskManager>>::destroy_2::<()>(
            &raw mut (*this).cancellable_task_manager,
        );
        LargePagePoolImpl::destroy(&raw mut (*this).large_pool);
        PoolImpl::destroy(&raw mut (*this).zone_pool);
        PoolImpl::destroy(&raw mut (*this).page_pool);
    }
}

#[cfg(feature = "v8")]
rt::forward!(MemoryPool as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[cfg(feature = "v8")]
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
        PoolImpl::move_local_to_shared(&raw mut (*this).page_pool, isolate);
        PoolImpl::move_local_to_shared(&raw mut (*this).zone_pool, isolate);
        LargePagePoolImpl::release_all(&raw mut (*this).large_pool);
    }

    pub unsafe fn release_immediately(this: *mut Self, isolate: *mut Isolate) {
        PoolImpl::release_local_with_isolate(&raw mut (*this).page_pool, isolate);
        PoolImpl::release_local_with_isolate(&raw mut (*this).zone_pool, isolate);
        LargePagePoolImpl::release_all(&raw mut (*this).large_pool);
    }

    /// Releases all the pooled pages immediately.
    pub unsafe fn release_all_immediately(this: *mut Self) {
        PoolImpl::release_local(&raw mut (*this).page_pool);
        PoolImpl::release_shared(&raw mut (*this).page_pool);
        PoolImpl::release_local(&raw mut (*this).zone_pool);
        PoolImpl::release_shared(&raw mut (*this).zone_pool);
        LargePagePoolImpl::release_all(&raw mut (*this).large_pool);
    }

    /// Tear down this page pool. Frees all pooled pages immediately.
    pub unsafe fn tear_down(this: *mut Self) {
        // Cancel all the scheduled releasing tasks first.
        CancelableTaskManager::cancel_and_wait((*this).cancellable_task_manager.arrow());
        PoolImpl::tear_down(&raw mut (*this).page_pool);
        PoolImpl::tear_down(&raw mut (*this).zone_pool);
        LargePagePoolImpl::tear_down(&raw mut (*this).large_pool);
    }

    /// Released shared pool pages at least as old as `release_epoch`. Returns the
    /// number of freed pages.
    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> ReleaseStats {
        let PoolReleaseStats { removed_entries: pages_removed, pool_emptied: normal_pools_empty } =
            PoolImpl::release_up_to(&raw mut (*this).page_pool, release_epoch);
        let PoolReleaseStats { removed_entries: large_pages_removed, pool_emptied: large_pool_empty } =
            LargePagePoolImpl::release_up_to(&raw mut (*this).large_pool, release_epoch);
        let PoolReleaseStats { removed_entries: zone_reservations_removed, pool_emptied: zone_pool_empty } =
            PoolImpl::release_up_to(&raw mut (*this).zone_pool, release_epoch);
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
        rt::dcheck!(!isolate.is_null());
        {
            rt::temp!(t, PooledPage);
            PooledPage::create(
                t.p(),
                page as *mut NormalPage,
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                    &raw const (*this).current_epoch.base.base,
                    MEMORY_ORDER_RELAXED,
                ),
            );
            PoolImpl::put_local(&raw mut (*this).page_pool, isolate, t.live());
        }
        Self::post_delayed_release_task_if_needed(this, isolate);
    }

    /// Tries to get page from the pool. Order of priority for pools:
    /// 1. Local pool for the isolate.
    /// 2. Shared pool.
    /// 3. Steal from another isolate.
    pub unsafe fn remove(this: *mut Self, isolate: *mut Isolate) -> optional<PooledPageResult> {
        rt::dcheck!(!isolate.is_null());
        let mut result = rt::room!(OptionalPooledPage);
        PoolImpl::get(&raw mut result, &raw mut (*this).page_pool, isolate);
        let _result = rt::guard(&raw mut result);
        if !OptionalPooledPage::to_bool(&raw const result) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_value_4(&mut PooledPage::to_result(OptionalPooledPage::arrow_mut_2(&raw mut result)))
    }

    pub unsafe fn add_large(
        this: *mut Self,
        isolate: *mut Isolate,
        pages: *mut vector<*mut LargePage, allocator<*mut LargePage>>,
    ) {
        LargePagePoolImpl::add(
            &raw mut (*this).large_pool,
            pages,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const (*this).current_epoch.base.base,
                MEMORY_ORDER_RELAXED,
            ),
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
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                    &raw const (*this).current_epoch.base.base,
                    MEMORY_ORDER_RELAXED,
                ),
            );
            PoolImpl::put_local(&raw mut (*this).zone_pool, isolate, t_2.live());
        }
        Self::post_delayed_release_task_if_needed(this, isolate);
    }

    /// Tries to get a zone reservation from the pool. See Remove() for details.
    /// A zone reservation doesn't need to be necessarily associated with an
    /// `isolate` (i.e. `isolate` may be nullptr).
    pub unsafe fn remove_zone_reservation(ret: *mut OptionalVirtualMemory, this: *mut Self, isolate: *mut Isolate) {
        let mut result = rt::room!(OptionalPooledVirtualMemory);
        PoolImpl::get(&raw mut result, &raw mut (*this).zone_pool, isolate);
        let _result = rt::guard(&raw mut result);
        if OptionalPooledVirtualMemory::to_bool(&raw const result) {
            OptionalVirtualMemory::construct_from_value(
                ret,
                PooledVirtualMemory::virtual_memory(OptionalPooledVirtualMemory::arrow_mut_2(&raw mut result)),
            );
        } else {
            *ret = OptionalVirtualMemory::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleasePooledChunksTask {
    pub base: CancelableTask,
    pub config: MemoryPoolConfig,
    pub isolate: *mut Isolate,
    pub pool: *mut MemoryPool,
    pub release_epoch: usize,
}

#[cfg(feature = "v8")]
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
        (*this).base.base_cancelable.vptr = rt::table!(RELEASE_POOLED_CHUNKS_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(RELEASE_POOLED_CHUNKS_TASK_VTABLE, 1);
        (*this).config = config;
        (*this).isolate = isolate;
        (*this).pool = pool;
        (*this).release_epoch = release_epoch;
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ReleasePooledChunksTaskVtable)).delete)(this) }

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
                ptr::null_mut(),
                move |isolate: *mut Isolate| {
                    Isolate::print_with_timestamp(
                        isolate,
                        c"Memory pool: Removed pages: %zu, removed large pages: %zu, removed zone reservations: %zu\n"
                            .as_ptr(),
                        rt::va!(stats.pages_removed, stats.large_pages_removed, stats.zone_reservations_removed),
                    );
                },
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

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleasePooledChunksTaskVtable {
    pub destroy: unsafe fn(*mut ReleasePooledChunksTask),
    pub delete: unsafe fn(*mut ReleasePooledChunksTask),
    pub run: unsafe fn(*mut ReleasePooledChunksTask),
    pub run_internal: unsafe fn(*mut ReleasePooledChunksTask),
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub static RELEASE_POOLED_CHUNKS_TASK_VTABLE: rt::Const<(
    rt::VTable<ReleasePooledChunksTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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

#[cfg(feature = "v8")]
rt::forward!(ReleasePooledChunksTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "v8")]
impl MemoryPool {
    pub unsafe fn post_delayed_release_task(this: *mut Self, isolate: *mut Isolate, delay: TimeDelta) {
        rt::dcheck!((*this).config.timeout_in_sec != 0);
        // DCHECK(!task_disabled.load());
        // With these scheme, a pooled page may be reclaimed in [timeout, 2 * timeout)
        // second. This helps to prevent the case when a page is too prematurely
        // freed, e.g. when a GC runs right before the task is executed.
        let release_epoch = AtomicBaseTrue::fetch_add(&raw mut (*this).current_epoch.base, 1, MEMORY_ORDER_RELAXED);
        rt::scoped!(unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>, task = make_unique_release_pooled_chunks_task((*this).config, isolate, this, release_epoch));
        if (*this).config.single_threaded && !isolate.is_null() {
            TaskRunner::post_delayed_task(
                rt::scoped(Isolate::task_runner(isolate)).0.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_release_pooled_chunks_task(&raw mut task),
                TimeDelta::in_seconds_f(&raw const delay),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_341_VALUE.p() }),
            );
        } else {
            // We use priority `UserVisible` to avoid priority inversion with the main
            // thread when taking a global lock to work with the memory pool.
            Platform::post_delayed_task_on_worker_thread(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_release_pooled_chunks_task(&raw mut task),
                TimeDelta::in_seconds_f(&raw const delay),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() }),
            );
        }
        __atomic_base::store(&raw mut (*this).posted_time.base, TimeTicks::now(), MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn post_delayed_release_task_if_needed(this: *mut Self, isolate: *mut Isolate) {
        // Allow some seconds slack if the task was not executed. This could happen if
        // the worker thread on which the task was scheduled has died.
        let pool_timeout = (*this).config.timeout_in_sec;
        if pool_timeout == 0 || __atomic_base::load(&raw const (*this).task_disabled.base, MEMORY_ORDER_SEQ_CST) {
            return;
        }
        let delta = TimeDelta::from_seconds(pool_timeout as isize).add(TIME_SLACK);
        let now = TimeTicks::now();
        let deadline = __atomic_base::load(&raw const (*this).posted_time.base, MEMORY_ORDER_RELAXED).base.add(delta);
        if gt_strong_ordering_2(now.base.cmp(deadline.base), CmpUnspecifiedParam { _empty: 0 }) {
            Self::post_delayed_release_task(this, isolate, TimeDelta::new());
        }
    }
}

/// Allow some seconds slack if the task was not executed. This could happen if
/// the worker thread on which the task was scheduled has died.
pub const TIME_SLACK: TimeDelta = TimeDelta { delta: 4000000 };

#[cfg(feature = "v8")]
impl MemoryPool {
    pub unsafe fn cancel_and_wait_for_task_to_finish_for_testing(this: *mut Self) {
        CancelableTaskManager::cancel_and_wait((*this).cancellable_task_manager.arrow());
        __atomic_base::store(&raw mut (*this).task_disabled.base, true, MEMORY_ORDER_SEQ_CST);
    }

    pub unsafe fn reenable_task_for_testing(this: *mut Self) {
        __atomic_base::store(&raw mut (*this).task_disabled.base, false, MEMORY_ORDER_SEQ_CST);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_pool.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
