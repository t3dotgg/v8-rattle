// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h

use std::ptr;
use crate::imports::madvise;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission, Task, TaskPriority, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{CallWithFirst, CallWithFirstString, __copy_impl, __move_backward_impl};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicTimeTicks, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, make_move_iterator, move_iterator};
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    Construct, NULLOPT, OptionalPooledPage, OptionalPooledVirtualMemory, OptionalVirtualMemory,
    __optional_destruct_base, __optional_move_base, optional, optional_3,
};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_635_VALUE, SOURCE_LOCATION_IMPL_842_VALUE, SOURCE_LOCATION_IMPL_84_VALUE, source_location,
};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::{PairIsolatePtrPooledPage, PairIsolatePtrPooledVirtualMemory, pair, swap_mut_isolate};
use crate::lib::vector::{VectorConstructTransaction, erase_if, erase_if_2, vector};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::memory::{
    make_unique_cancelable_task_manager, make_unique_prepare_pages_task, make_unique_release_pooled_chunks_task,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::utils::allocation::VirtualMemory;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyPooledPage, FlatHashMapPolicyPooledVirtualMemory, FlatHashMapPooledPage,
    FlatHashMapPooledVirtualMemory, flat_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypePooledPage, MapSlotTypePooledVirtualMemory, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GetDestroySlotFn, POf, Value, eq_2, ne_2, ne_const_iterator_2, raw_hash_set_2, raw_hash_set_iterator,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::base_page::BasePage};

/// PooledPage converts a metadata object into a pooled entry. The metadata entry
/// should be considered invalid after invoking `Create()`. PooledPage takes over
/// memory reservations from the MemoryChunk and the metadata objects.
///
/// The purpose of PooledPage is making explicit where destructors are called and
/// memory is freed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPage {
    pub uninitialized_metadata: Ptr<rt::c_void>,
    /// The reservation that was previously used by MemoryChunk.
    pub reservation: VirtualMemory,
    pub epoch: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPageResult {
    pub uninitialized_metadata: Ptr<rt::c_void>,
    pub uninitialized_chunk: AddressRegion,
}

impl PooledPage {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().uninitialized_metadata = other.uninitialized_metadata;
        self.reservation.construct_move(other.reservation.p());
        self.m().epoch = other.epoch;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().uninitialized_metadata = other.uninitialized_metadata;
        self.reservation.assign_move(other.reservation.p());
        self.m().epoch = other.epoch;
        self.p()
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.reservation.size() }

    #[inline]
    pub unsafe fn epoch(&self) -> usize { self.epoch }
}

impl rt::Destroy for PooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PooledPage) { PooledPage::destroy(&*this) }
}

rt::forward!(PooledPage as ConstructMove: construct_move(&self, other: Ptr<PooledPage>) = Self::construct_move);

/// Pool that keeps memory cached until explicitly flushed. The pool assumes that
/// memory can be freely reused and globally shared. E.g., pages entering the
/// pool can immediately be reused by some other Isolate.
///
/// Currently used for pages and zone reservations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool {
    pub isolate_group: Ptr<IsolateGroup>,
    pub config: MemoryPoolConfig,
    pub task_disabled: AtomicBool,
    /// Whether there is a PreparePagesTask.
    pub is_preparing: AtomicBool,
    pub page_pool: PoolImpl<PooledPage>,
    pub zone_pool: PoolImpl<PooledVirtualMemory>,
    pub large_pool: LargePagePoolImpl,
    pub current_epoch: atomic<usize, __atomic_base<usize>>,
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
    pub max_zone_pool_size: usize,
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
        Ptr<Isolate>,
        vector<PoolEntry, allocator<PoolEntry>>,
        HashEqHash<Ptr<Isolate>>,
        HashEqEq<Ptr<Isolate>>,
        allocator<pair<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>,
        raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>,
    >,
    pub shared_pool: vector<PoolEntry, allocator<PoolEntry>>,
    pub mutex: Mutex,
}

impl<PoolEntry: Copy> PoolImpl<PoolEntry> {
    #[inline]
    pub unsafe fn construct(&self, config: MemoryPoolConfig) {
        self.m().config = config;
        self.m().local_pools = flat_hash_map::<
            Ptr<Isolate>,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<Ptr<Isolate>>,
            HashEqEq<Ptr<Isolate>>,
            allocator<pair<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>,
            raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>,
        >::new();
        self.m().shared_pool = vector::<PoolEntry, allocator<PoolEntry>>::new();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Ptr<PoolEntry>: DestroyAt<()>,
        raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>: POf,
    {
        // DCHECK(local_pools.empty());
        // DCHECK(shared_pool.empty());
        self.mutex.destroy();
        self.shared_pool.destroy_2();
        self.local_pools.destroy_2();
    }

    pub unsafe fn tear_down(&self)
    where
        Ptr<PoolEntry>: DestroyAt<()>,
    {
        // Destroy the entry for the "nullptr-isolate".
        self.local_pools.erase_ptrrtcvoid(Ptr::to(&mut Ptr::null()));
        // DCHECK(local_pools.empty());
        self.shared_pool.clear_2();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn put_local(&self, isolate: Ptr<Isolate>, entry: Ptr<PoolEntry>)
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>: Value,
        Ptr<PoolEntry>: ConstructAtChunkSourceChunk<Ptr<PoolEntry>, PoolEntry, 0, 0, false> + DestroyAt<()>,
    {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.local_pools.index_flat_hash_map_policy::<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>, Ptr<Isolate>, raw_hash_set_iterator<FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>, map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>>(isolate.p()).emplace_back_with_arg_2::<PoolEntry, PoolEntry>(entry);
    }

    pub unsafe fn get(
        &self,
        ret: Ptr<optional<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>>,
        isolate: Ptr<Isolate>,
    ) where
        PoolEntry: rt::Destroy + ConstructMove,
        Ptr<PoolEntry>: DestroyAt<()>,
        __optional_destruct_base<PoolEntry>: Construct<PoolEntry, PoolEntry>,
    {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = self.local_pools.find_mut::<Ptr<Isolate>, map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>, HashEqHash<Ptr<Isolate>>>(isolate.p());
        if eq_2(
            it.p(),
            Ptr::to(
                &mut self.local_pools.end_mut::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>(),
            ),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !self.shared_pool.empty() {
                rt::object!(
                    PoolEntry,
                    shared_entry = <PoolEntry as ConstructMove>::construct_move(self.shared_pool.back_mut())
                );
                self.shared_pool.pop_back_2();
                ret.construct_from_value(shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = self.local_pools.begin_mut::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>();
        }
        if ne_2(
            it.p(),
            Ptr::to(
                &mut self.local_pools.end_mut::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>(),
            ),
        ) {
            let entries = it.second.p();
            // DCHECK(!entries.empty());
            rt::object!(PoolEntry, local_entry = <PoolEntry as ConstructMove>::construct_move(entries.back_mut()));
            entries.pop_back_2();
            if entries.empty() {
                self.local_pools.erase_raw_hash_set_iterator_2(it);
            }
            ret.construct_from_value(local_entry);
            return;
        }
        *ret.m() = optional::from_nullopt_t(NULLOPT);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn move_local_to_shared(&self, isolate: Ptr<Isolate>) -> bool
    where
        VectorConstructTransaction<PoolEntry, allocator<PoolEntry>, vector<PoolEntry, allocator<PoolEntry>>>:
            rt::Destroy,
        SplitBufferConstructTransaction<PoolEntry, allocator<PoolEntry>, __split_buffer<PoolEntry>>: rt::Destroy,
        __split_buffer<PoolEntry>: rt::Destroy,
        Ptr<PoolEntry>: ConstructAtChunkSourceChunk<Ptr<PoolEntry>, PoolEntry, 0, 0, false> + DestroyAt<()>,
        __move_backward_impl: CallWithFirstString<PoolEntry, Ptr<PoolEntry>>,
        __copy_impl: CallWithFirst<move_iterator<__wrap_iter<Ptr<PoolEntry>>>, PoolEntry, Ptr<PoolEntry>>,
    {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.local_pools.find_mut::<Ptr<Isolate>, map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>, HashEqHash<Ptr<Isolate>>>(isolate.p());
        if ne_2(
            it.p(),
            Ptr::to(
                &mut self.local_pools.end_mut::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>(),
            ),
        ) {
            // DCHECK(!it->second.empty());
            self.shared_pool.insert_copy_with_last_move_iterator(
                __wrap_iter::from_ptr(self.shared_pool.end_mut()),
                make_move_iterator(it.second.begin_mut()),
                make_move_iterator(it.second.end_mut()),
            );
            self.local_pools.erase_raw_hash_set_iterator_2(it);
        }
        !self.shared_pool.empty()
    }

    pub unsafe fn release_shared(&self)
    where
        Ptr<PoolEntry>: DestroyAt<()>,
    {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.shared_pool.clear_2();
    }

    pub unsafe fn release_local(&self)
    where
        raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>: GetDestroySlotFn,
    {
        let _page_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.local_pools.clear::<false, 32, 8>();
    }

    pub unsafe fn release_local_with_isolate(&self, isolate: Ptr<Isolate>)
    where
        Ptr<PoolEntry>: DestroyAt<()>,
    {
        let _page_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.local_pools.erase::<Ptr<Isolate>, map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>, HashEqHash<Ptr<Isolate>>>(isolate.p());
    }

    pub unsafe fn size(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut count: usize = 0;
        let begin = self.local_pools.begin::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>();
        let end = self.local_pools.end::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>();
        while ne_const_iterator_2(begin.p(), end.p()) {
            let entry = begin.deref::<pair<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>();
            count = count.wrapping_add(entry.second.size());
            begin.inc();
        }
        count = count.wrapping_add(self.shared_pool.size());
        count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePagePoolImpl {
    pub config: MemoryPoolConfig,
    pub mutex: Mutex,
    pub pages: vector<PooledPage, allocator<PooledPage>>,
    pub total_size: usize,
}

impl LargePagePoolImpl {
    #[inline]
    pub unsafe fn construct(&self, config: MemoryPoolConfig) {
        self.m().config = config;
        self.mutex.construct();
        self.m().pages = vector::<PooledPage, allocator<PooledPage>>::new();
        self.m().total_size = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(pages.empty());
        self.pages.destroy_2();
        self.mutex.destroy();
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
    pub unsafe fn construct(&self, memory: Ptr<VirtualMemory>, epoch: usize) {
        self.memory.construct_move(memory);
        self.m().epoch = epoch;
    }

    #[inline]
    pub unsafe fn virtual_memory(&self) -> Ptr<VirtualMemory> { self.memory.p() }

    #[inline]
    pub unsafe fn epoch(&self) -> usize { self.epoch }
}

impl rt::Destroy for PooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut PooledVirtualMemory) { PooledVirtualMemory::destroy(&*this) }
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
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.memory.construct_move(other.memory.p());
        self.m().epoch = other.epoch;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.memory.assign_move(other.memory.p());
        self.m().epoch = other.epoch;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.memory.destroy(); }
}

rt::forward!(PooledVirtualMemory as ConstructMove: construct_move(&self, other: Ptr<PooledVirtualMemory>) = Self::construct_move);

impl PooledPage {
    pub unsafe fn construct(
        &self,
        uninitialized_metadata: Ptr<rt::c_void>,
        reservation: Ptr<VirtualMemory>,
        epoch: usize,
    ) {
        self.m().uninitialized_metadata = uninitialized_metadata;
        self.reservation.construct_move(reservation);
        self.m().epoch = epoch;
    }

    /// Bottlenecks for converting metadata objects into the pooled page
    /// counterpart.
    pub unsafe fn create(ret: Ptr<Self>, metadata: Ptr<NormalPage>, epoch: usize) {
        // This method is called only on the main thread and only during the
        // atomic pause so a lock is not needed.
        rt::dcheck!(!metadata.is_null());
        rt::dcheck!(BasePage::size(&*metadata) == NormalPage::PAGE_SIZE as usize);
        rt::dcheck!(!BasePage::is_large(&*metadata));
        rt::dcheck!(!BasePage::is_trusted(&*metadata));
        rt::dcheck!(!BasePage::is_executable(&*metadata));
        // Ensure that release_all_allocated_memory() was called on the page.
        rt::dcheck!(!MutablePage::contains_any_slots(&*metadata));
        rt::dcheck!(BasePage::reserved_memory(&*metadata).is_reserved());
        rt::dcheck!(BasePage::reserved_memory(&*metadata).size() == BasePage::size(&*metadata));
        rt::object!(chunk_reservation = VirtualMemory::construct_move(metadata.reserved_memory()));
        rt::dcheck!(chunk_reservation.size() == BasePage::size(&*metadata));
        rt::dcheck!(chunk_reservation.address() == BasePage::chunk_address(&*metadata));
        rt::dcheck!(!BasePage::is_read_only_page(&*metadata));
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        metadata.destroy();
        rt::object!(t = VirtualMemory::construct_move(chunk_reservation));
        ret.construct(metadata.cast(), t, epoch);
    }

    pub unsafe fn create_large_page(ret: Ptr<Self>, metadata: Ptr<LargePage>, epoch: usize) {
        rt::dcheck!(!metadata.is_null());
        rt::dcheck!(BasePage::is_large(&*metadata));
        // Ensure that release_all_allocated_memory() was called on the page.
        rt::dcheck!(!MutablePage::contains_any_slots(&*metadata));
        rt::object!(chunk_reservation = VirtualMemory::construct_move(metadata.reserved_memory()));
        rt::dcheck!(chunk_reservation.size() == BasePage::size(&*metadata));
        rt::dcheck!(chunk_reservation.address() == BasePage::chunk_address(&*metadata));
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        metadata.destroy();
        rt::object!(t = VirtualMemory::construct_move(chunk_reservation));
        ret.construct(metadata.cast(), t, epoch);
    }

    pub unsafe fn destroy(&self) {
        'body: {
            if !self.reservation.is_reserved() {
                break 'body;
            }
            self.reservation.free();
            rt::free(self.uninitialized_metadata);
        }
        self.reservation.destroy();
    }

    /// Transfers ownership to a `Result` that is then used by the callers to
    /// initialize the chunk and metadata.
    pub unsafe fn to_result(&self) -> PooledPageResult {
        let uninitialized_chunk = *self.reservation.region();
        let uninitialized_metadata = self.uninitialized_metadata;
        // Reset the reservation without returning the memory which is now owned by
        // the caller of `Release()`.
        self.reservation.reset();
        self.m().uninitialized_metadata = Ptr::null();
        PooledPageResult { uninitialized_metadata, uninitialized_chunk }
    }
}

impl PoolImpl<PooledPage> {
    pub unsafe fn put_shared(&self, entry: Ptr<PooledPage>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.shared_pool.emplace_back_with_arg_2::<PooledPage, PooledPage>(entry);
    }

    pub unsafe fn local_size(&self, isolate: Ptr<Isolate>) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = raw_hash_set_2::<FlatHashMapPolicyPooledPage>::find::<
            Ptr<Isolate>,
            MapSlotTypePooledPage,
            HashEqHash<Ptr<Isolate>>,
        >(&self.local_pools, isolate.p());
        if ne_const_iterator_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicyPooledPage>::end::<MapSlotTypePooledPage>(
                &self.local_pools,
            )),
        ) {
            it.second.size()
        } else {
            0
        }
    }

    pub unsafe fn shared_size(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.shared_pool.size()
    }

    pub unsafe fn release_up_to(&self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(vector<PooledPage, allocator<PooledPage>>, entries_to_free = vector::<PooledPage, allocator<PooledPage>>::new());
        let mut pool_emptied = false;
        let collect_entries = {
            let entries_to_free = entries_to_free.p();
            move |entry: Ptr<PooledPage>| -> bool {
                if entry.epoch() <= release_epoch {
                    entries_to_free.push_back_move_2(entry);
                    return true;
                }
                false
            }
        };
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // Release shared pages of isolates that were recently torn down.
            erase_if::<PooledPage>(self.shared_pool.p(), collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(FlatHashMapPooledPage, non_empty_local_pools = FlatHashMapPooledPage::new());
            let begin =
                raw_hash_set_2::<FlatHashMapPolicyPooledPage>::begin_mut::<MapSlotTypePooledPage>(&self.local_pools);
            let end =
                raw_hash_set_2::<FlatHashMapPolicyPooledPage>::end_mut::<MapSlotTypePooledPage>(&self.local_pools);
            while ne_2(begin.p(), end.p()) {
                let parts = begin.deref::<PairIsolatePtrPooledPage>();
                let isolate = parts.first.p();
                let entries = parts.second.p();
                erase_if::<PooledPage>(entries, collect_entries);
                if !entries.empty() {
                    raw_hash_set_2::<FlatHashMapPolicyPooledPage>::emplace_move(
                        &non_empty_local_pools,
                        isolate,
                        entries,
                    );
                }
                begin.inc();
            }
            swap_mut_isolate::<PooledPage>(self.local_pools.p(), non_empty_local_pools.p());
            if raw_hash_set_2::<FlatHashMapPolicyPooledPage>::empty(&self.local_pools) && self.shared_pool.empty() {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: entries_to_free.size(), pool_emptied }
    }
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(&self, other: Ptr<Self>);
}

impl PoolImpl<PooledVirtualMemory> {
    pub unsafe fn release_up_to(&self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>, entries_to_free = vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::new());
        let mut pool_emptied = false;
        let collect_entries = {
            let entries_to_free = entries_to_free.p();
            move |entry: Ptr<PooledVirtualMemory>| -> bool {
                if entry.epoch() <= release_epoch {
                    entries_to_free.push_back_move_2(entry);
                    return true;
                }
                false
            }
        };
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // Release shared pages of isolates that were recently torn down.
            erase_if::<PooledVirtualMemory>(self.shared_pool.p(), collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(FlatHashMapPooledVirtualMemory, non_empty_local_pools = FlatHashMapPooledVirtualMemory::new());
            let begin = raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::begin_mut::<
                MapSlotTypePooledVirtualMemory,
            >(&self.local_pools);
            let end = raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::end_mut::<MapSlotTypePooledVirtualMemory>(
                &self.local_pools,
            );
            while ne_2(begin.p(), end.p()) {
                let parts = begin.deref::<PairIsolatePtrPooledVirtualMemory>();
                let isolate = parts.first.p();
                let entries = parts.second.p();
                erase_if::<PooledVirtualMemory>(entries, collect_entries);
                if !entries.empty() {
                    raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::emplace_move(
                        &non_empty_local_pools,
                        isolate,
                        entries,
                    );
                }
                begin.inc();
            }
            swap_mut_isolate::<PooledVirtualMemory>(self.local_pools.p(), non_empty_local_pools.p());
            if raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::empty(&self.local_pools)
                && self.shared_pool.empty()
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: entries_to_free.size(), pool_emptied }
    }
}

impl LargePagePoolImpl {
    pub unsafe fn add(&self, pages: Ptr<vector<Ptr<LargePage>, allocator<Ptr<LargePage>>>>, epoch: usize) -> bool {
        let mut added_to_pool = false;
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(self.total_size == self.compute_total_size());
        let max_total_size = self.config.max_large_page_pool_size.wrapping_mul(MB as usize);
        erase_if_2(pages, {
            let added_to_pool = added_to_pool.p();
            move |page: Ptr<LargePage>| -> bool {
                if self.total_size.wrapping_add(page.size()) > max_total_size {
                    return false;
                }
                self.m().total_size = self.total_size.wrapping_add(page.size());
                {
                    rt::object!(t = PooledPage::create_large_page(page, epoch));
                    self.pages.emplace_back_with_arg_2::<PooledPage, PooledPage>(t);
                }
                *added_to_pool.m() = true;
                true
            }
        });
        rt::dcheck!(self.total_size == self.compute_total_size());
        added_to_pool
    }

    pub unsafe fn remove(&self, isolate: Ptr<Isolate>, chunk_size: usize) -> optional_3<PooledPageResult> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut selected = self.pages.end_mut();
        rt::dcheck!(self.total_size == self.compute_total_size());
        // Best-fit: Select smallest large page large with a size of at least
        // |chunk_size|. In case the page is larger than necessary, the next full GC
        // will trim down its size.
        let it = self.pages.begin_mut();
        while !eq_wrap_iter(it, self.pages.end_mut()) {
            'next: {
                let page_size = it.size();
                if page_size < chunk_size {
                    break 'next;
                }
                if eq_wrap_iter(selected, self.pages.end_mut()) || page_size < selected.size() {
                    selected = it;
                }
            }
            it.post_inc(0);
        }
        if eq_wrap_iter(selected, self.pages.end_mut()) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        rt::object!(result = PooledPage::construct_move(selected.deref()));
        self.m().total_size = self.total_size.wrapping_sub(result.size());
        self.pages.erase(__wrap_iter::from_ptr(selected));
        rt::dcheck!(self.total_size == self.compute_total_size());
        optional_3::from_value_4(Ptr::to(&mut result.to_result()))
    }

    pub unsafe fn release_all(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.pages.clear_2();
        self.m().total_size = 0;
    }

    pub unsafe fn release_up_to(&self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(vector<PooledPage, allocator<PooledPage>>, entries_to_free = vector::<PooledPage, allocator<PooledPage>>::new());
        let mut pool_emptied = false;
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            crate::src::copies::lib::vector::erase_if(
                self.pages.p(),
                ReleaseUpToClosure { this_: self.p(), entries_to_free: entries_to_free.p(), release_epoch },
            );
            if self.pages.empty() {
                pool_emptied = true;
            }
            rt::dcheck!(self.total_size == self.compute_total_size());
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: entries_to_free.size(), pool_emptied }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseUpToClosure {
    pub this_: Ptr<LargePagePoolImpl>,
    pub entries_to_free: Ptr<vector<PooledPage, allocator<PooledPage>>>,
    pub release_epoch: usize,
}

impl ReleaseUpToClosure {
    #[inline]
    pub unsafe fn call(&self, entry: Ptr<PooledPage>) -> bool {
        if entry.epoch() <= self.release_epoch {
            self.this_.m().total_size = self.this_.total_size.wrapping_sub(entry.size());
            self.entries_to_free.push_back_move_2(entry);
            return true;
        }
        false
    }
}

impl LargePagePoolImpl {
    pub unsafe fn compute_total_size(&self) -> usize {
        let mut result: usize = 0;
        for entry in rt::each(self.pages.begin().__i, self.pages.end().__i) {
            result = result.wrapping_add(entry.size());
        }
        result
    }

    pub unsafe fn tear_down(&self) {
        check!(self.pages.empty(), c"pages_.empty()");
    }
}

impl MemoryPool {
    /// Creates a pooled page with current epoch.
    pub unsafe fn create_pooled_page(&self, ret: Ptr<PooledPage>, metadata: Ptr<NormalPage>) {
        PooledPage::create(ret, metadata, self.current_epoch.load(MEMORY_ORDER_RELAXED));
    }

    pub unsafe fn construct(&self, isolate_group: Ptr<IsolateGroup>, config: MemoryPoolConfig) {
        self.m().isolate_group = isolate_group;
        self.m().config = config;
        self.m().task_disabled = AtomicBool::from_value(false);
        self.m().is_preparing = AtomicBool::from_value(false);
        self.page_pool.construct(config);
        self.zone_pool.construct(config);
        self.large_pool.construct(config);
        self.m().current_epoch = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().posted_time = AtomicTimeTicks::new();
        self.m().cancellable_task_manager = make_unique_cancelable_task_manager();
    }

    pub unsafe fn destroy(&self) {
        self.cancellable_task_manager.destroy::<(), (), (), ()>();
        self.large_pool.destroy();
        self.zone_pool.destroy();
        self.page_pool.destroy();
    }

    /// Used to release the local page pool for this isolate on isolate teardown.
    /// If a task can be scheduled on another isolate, freeing of pooled pages will
    /// be delayed to give other isolates the chance to make use of its pooled
    /// pages. If this is not possible pages will be freed immediately.
    pub unsafe fn release_on_tear_down(&self, isolate: Ptr<Isolate>) {
        if !self.config.share_memory_on_teardown {
            self.release_immediately(isolate);
            return;
        }
        self.page_pool.move_local_to_shared(isolate);
        self.zone_pool.move_local_to_shared(isolate);
        self.large_pool.release_all();
    }

    pub unsafe fn release_immediately(&self, isolate: Ptr<Isolate>) {
        self.page_pool.release_local_with_isolate(isolate);
        self.zone_pool.release_local_with_isolate(isolate);
        self.large_pool.release_all();
    }

    /// Releases all the pooled pages immediately.
    pub unsafe fn release_all_immediately(&self) {
        self.page_pool.release_local();
        self.page_pool.release_shared();
        self.zone_pool.release_local();
        self.zone_pool.release_shared();
        self.large_pool.release_all();
    }

    /// Tear down this page pool. Frees all pooled pages immediately.
    pub unsafe fn tear_down(&self) {
        // Cancel all the scheduled releasing tasks first.
        self.cancellable_task_manager.cancel_and_wait();
        self.page_pool.tear_down();
        self.zone_pool.tear_down();
        self.large_pool.tear_down();
    }

    /// Released shared pool pages at least as old as `release_epoch`. Returns the
    /// number of freed pages.
    pub unsafe fn release_up_to(&self, release_epoch: usize) -> ReleaseStats {
        let PoolReleaseStats { removed_entries: pages_removed, pool_emptied: normal_pools_empty } =
            self.page_pool.release_up_to(release_epoch);
        let PoolReleaseStats { removed_entries: large_pages_removed, pool_emptied: large_pool_empty } =
            self.large_pool.release_up_to(release_epoch);
        let PoolReleaseStats { removed_entries: zone_reservations_removed, pool_emptied: zone_pool_empty } =
            self.zone_pool.release_up_to(release_epoch);
        ReleaseStats {
            pages_removed,
            large_pages_removed,
            zone_reservations_removed,
            pool_emptied: normal_pools_empty && large_pool_empty && zone_pool_empty,
        }
    }

    /// Returns the number of pages in the local pool for the given isolate.
    pub unsafe fn get_count(&self, isolate: Ptr<Isolate>) -> usize { self.page_pool.local_size(isolate) }

    /// Returns the number of pages in the shared pool.
    pub unsafe fn get_shared_count(&self) -> usize { self.page_pool.shared_size() }

    /// Returns the number of pages cached in all local pools and the shared pool.
    pub unsafe fn get_total_count(&self) -> usize { self.page_pool.size() }

    /// Adds page to the pool.
    pub unsafe fn add(&self, isolate: Ptr<Isolate>, page: Ptr<MutablePage>) {
        rt::dcheck!(!isolate.is_null());
        {
            rt::object!(t = PooledPage::create(page.cast(), self.current_epoch.load(MEMORY_ORDER_RELAXED)));
            self.page_pool.put_local(isolate, t);
        }
        self.post_delayed_release_task_if_needed(isolate);
    }

    /// Tries to get page from the pool. Order of priority for pools:
    /// 1. Local pool for the isolate.
    /// 2. Shared pool.
    /// 3. Steal from another isolate.
    pub unsafe fn remove(&self, isolate: Ptr<Isolate>) -> optional_3<PooledPageResult> {
        rt::dcheck!(!isolate.is_null());
        rt::object!(OptionalPooledPage, mut result = self.page_pool.get(isolate));
        if !result.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_4(Ptr::to(&mut result.arrow_mut_2().to_result()))
    }

    pub unsafe fn add_large(
        &self,
        isolate: Ptr<Isolate>,
        pages: Ptr<vector<Ptr<LargePage>, allocator<Ptr<LargePage>>>>,
    ) {
        self.large_pool.add(pages, self.current_epoch.load(MEMORY_ORDER_RELAXED));
        self.post_delayed_release_task_if_needed(isolate);
    }

    /// Tries to get a large page from the pool with at least `chunk_size` usable
    /// bytes.
    pub unsafe fn remove_large(&self, isolate: Ptr<Isolate>, chunk_size: usize) -> optional_3<PooledPageResult> {
        self.large_pool.remove(isolate, chunk_size)
    }

    /// Adds a zone reservation to the pool. A zone reservation doesn't need to
    /// be necessarily associated with an `isolate` (i.e. `isolate` may be
    /// nullptr).
    pub unsafe fn add_zone_reservation(&self, isolate: Ptr<Isolate>, zone_reservation: Ptr<VirtualMemory>) {
        if self.zone_pool.size().wrapping_add(1).wrapping_mul(zone_reservation.size())
            > self.config.max_zone_pool_size.wrapping_mul(MB as usize)
        {
            // The reservation will be automatically freed here.
            return;
        }
        {
            rt::object!(t = VirtualMemory::construct_move(zone_reservation));
            rt::object!(t_2 = PooledVirtualMemory::construct(t, self.current_epoch.load(MEMORY_ORDER_RELAXED)));
            self.zone_pool.put_local(isolate, t_2);
        }
        self.post_delayed_release_task_if_needed(isolate);
    }

    /// Tries to get a zone reservation from the pool. See Remove() for details.
    /// A zone reservation doesn't need to be necessarily associated with an
    /// `isolate` (i.e. `isolate` may be nullptr).
    pub unsafe fn remove_zone_reservation(&self, ret: Ptr<OptionalVirtualMemory>, isolate: Ptr<Isolate>) {
        rt::object!(OptionalPooledVirtualMemory, mut result = self.zone_pool.get(isolate));
        if result.to_bool() {
            ret.construct_from_value(result.arrow_mut_2().virtual_memory());
        } else {
            *ret.m() = OptionalVirtualMemory::from_nullopt_t(NULLOPT);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleasePooledChunksTask {
    pub base: CancelableTask,
    pub config: MemoryPoolConfig,
    pub isolate: Ptr<Isolate>,
    pub pool: Ptr<MemoryPool>,
    pub release_epoch: usize,
}

rt::derives!(ReleasePooledChunksTask, base: CancelableTask);

impl ReleasePooledChunksTask {
    #[inline]
    pub unsafe fn construct(
        &self,
        config: MemoryPoolConfig,
        isolate: Ptr<Isolate>,
        pool: Ptr<MemoryPool>,
        release_epoch: usize,
    ) {
        CancelableTask::construct_from_cancelable_task_manager(
            self,
            if config.single_threaded && !isolate.is_null() {
                isolate.cancelable_task_manager()
            } else {
                pool.cancellable_task_manager.get()
            },
        );
        self.m().vptr = Ptr::new(rt::table!(RELEASE_POOLED_CHUNKS_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(RELEASE_POOLED_CHUNKS_TASK_VTABLE, 1));
        self.m().config = config;
        self.m().isolate = isolate;
        self.m().pool = pool;
        self.m().release_epoch = release_epoch;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ReleasePooledChunksTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn run_internal(&self) {
        // From here on, whoever adds an entry posts the next task. If only the last
        // task's time counted, what comes within `TIME_SLACK` after the pool was
        // emptied would stay until something else is added, which may be never.
        AtomicBaseFalse::<TimeTicks, __cxx_atomic_base_impl<TimeTicks>>::store(
            &self.pool.posted_time,
            TimeTicks::new(),
            MEMORY_ORDER_RELAXED,
        );
        let stats = self.pool.release_up_to(self.release_epoch);
        if self.config.trace_gc_nvp {
            // Run printing on *some* isolate. The isolate field may be destroyed -
            // it's only used for posting a task on the single threaded configuration.
            self.pool.isolate_group.find_another_isolate_locked(Ptr::null(), move |isolate: Ptr<Isolate>| {
                isolate.print_with_timestamp(
                    c"Memory pool: Removed pages: %zu, removed large pages: %zu, removed zone reservations: %zu\n".p(),
                    rt::va!(stats.pages_removed, stats.large_pages_removed, stats.zone_reservations_removed),
                );
            });
        }
        // Repost itself to the next heartbeat only if pool is not fully emptied.
        if !stats.pool_emptied {
            self.pool.post_delayed_release_task_if_needed(self.isolate);
        }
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

#[cfg(not(feature = "libv8.so"))]
pub static RELEASE_POOLED_CHUNKS_TASK_VTABLE: rt::Const<(
    rt::VTable<ReleasePooledChunksTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ReleasePooledChunksTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ReleasePooledChunksTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ReleasePooledChunksTask, base.base_task))
                    .cast::<ReleasePooledChunksTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ReleasePooledChunksTask, base.base_task))
                    .cast::<ReleasePooledChunksTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ReleasePooledChunksTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparePagesTask {
    pub base: CancelableTask,
    pub pool: Ptr<MemoryPool>,
    pub count: usize,
}

rt::derives!(PreparePagesTask, base: CancelableTask);

impl PreparePagesTask {
    #[inline]
    pub unsafe fn construct(&self, pool: Ptr<MemoryPool>, count: usize) {
        CancelableTask::construct_from_cancelable_task_manager(self, pool.cancellable_task_manager.get());
        self.m().vptr = Ptr::new(rt::table!(PREPARE_PAGES_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(PREPARE_PAGES_TASK_VTABLE, 1));
        self.m().pool = pool;
        self.m().count = count;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PreparePagesTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn run_internal(&self) { self.pool.add_prepared_pages(self.count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparePagesTaskVtable {
    pub destroy: unsafe fn(*mut PreparePagesTask),
    pub delete: unsafe fn(*mut PreparePagesTask),
    pub run: unsafe fn(*mut PreparePagesTask),
    pub run_internal: unsafe fn(*mut PreparePagesTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static PREPARE_PAGES_TASK_VTABLE: rt::Const<(rt::VTable<PreparePagesTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: PreparePagesTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(PreparePagesTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(PreparePagesTask, base.base_task))
                        .cast::<PreparePagesTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(PreparePagesTask, base.base_task))
                        .cast::<PreparePagesTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(PreparePagesTask, base.base_task)).cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

#[cfg(not(feature = "libv8.so"))]
impl MemoryPool {
    /// Lets a worker thread add fresh pages until the pool has `count` of them, or
    /// as many as are worth the memory. The first access to memory is expensive:
    /// the system has to find pages and to clear them, 2 MB at once if they are
    /// huge. A heap that grows takes most of its pages during the atomic pause,
    /// for objects that get promoted, and there all threads would wait for that.
    /// Pages that nobody needs are released like all others in the pool.
    pub unsafe fn prepare_pages(&self, mut count: usize) {
        count = count.min(MAX_PREPARED_PAGES);
        // Without a timeout nobody would release what isn't needed.
        if self.config.single_threaded
            || self.config.timeout_in_sec == 0
            || AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.task_disabled, MEMORY_ORDER_SEQ_CST)
        {
            return;
        }
        if self.page_pool.size() >= count {
            return;
        }
        // With one or two processors the main thread would have to wait.
        if V8::get_current_platform().number_of_worker_threads() < 2 {
            return;
        }
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &self.is_preparing,
            true,
            MEMORY_ORDER_RELAXED,
        ) {
            return;
        }
        V8::get_current_platform().post_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_prepare_pages_task(Ptr::to(
                &mut rt::scoped(make_unique_prepare_pages_task(self.p(), count)).0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_635_VALUE.p() }),
        );
    }
}

pub const MAX_PREPARED_PAGES: usize = (16 * MB / NormalPage::PAGE_SIZE) as usize;

impl MemoryPool {
    #[cfg(not(feature = "libv8.so"))]
    /// The part of prepare_pages() on the worker thread.
    pub unsafe fn add_prepared_pages(&self, count: usize) {
        let size = NormalPage::PAGE_SIZE as usize;
        let page_allocator = self.isolate_group.page_allocator();
        let commit_page_size = page_allocator.commit_page_size();
        // Others may take pages in the meantime, so the number of rounds is limited.
        let mut i: usize = 0;
        while i < count && self.page_pool.size() < count {
            {
                rt::object!(
                    reservation = VirtualMemory::construct_with_page_allocator(
                        page_allocator,
                        size,
                        PageAllocatorAllocationHint::new(),
                        MemoryChunk::get_alignment_for_allocation() as usize,
                        PageAllocatorPermission::ReadWrite
                    )
                );
                if !reservation.is_reserved() {
                    break;
                }
                let start = reservation.address();
                // See MemoryAllocator::allocate_aligned_memory() for the last chunk of the
                // address space and for the call of madvise().
                if start.wrapping_add(size) == 0 {
                    break;
                }
                madvise(Ptr::new(start as *mut rt::c_void).raw(), size, 17);
                let mut offset: usize = 0;
                while offset < size {
                    rt::store_volatile(Ptr::new(start.wrapping_add(offset) as *mut u8), 0u8);
                    offset = offset.wrapping_add(commit_page_size);
                }
                rt::object!(t = VirtualMemory::construct_move(reservation));
                rt::object!(t_2 = PooledPage::construct(Ptr::null(), t, self.current_epoch.load(MEMORY_ORDER_RELAXED)));
                self.page_pool.put_shared(t_2);
            }
            i += 1;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_preparing, false, MEMORY_ORDER_RELAXED);
        self.post_delayed_release_task_if_needed(Ptr::null());
    }

    pub unsafe fn post_delayed_release_task(&self, isolate: Ptr<Isolate>, delay: TimeDelta) {
        rt::dcheck!(self.config.timeout_in_sec != 0);
        // DCHECK(!task_disabled.load());
        // With these scheme, a pooled page may be reclaimed in [timeout, 2 * timeout)
        // second. This helps to prevent the case when a page is too prematurely
        // freed, e.g. when a GC runs right before the task is executed.
        let release_epoch = self.current_epoch.fetch_add(1, MEMORY_ORDER_RELAXED);
        rt::scoped!(unique_ptr<ReleasePooledChunksTask, default_delete<ReleasePooledChunksTask>>, task = make_unique_release_pooled_chunks_task(self.config, isolate, self.p(), release_epoch));
        if self.config.single_threaded && !isolate.is_null() {
            rt::scoped(isolate.task_runner()).0.post_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_release_pooled_chunks_task(task.p()),
                delay.in_seconds_f(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_84_VALUE.p() }),
            );
        } else {
            // We use priority `UserVisible` to avoid priority inversion with the main
            // thread when taking a global lock to work with the memory pool.
            V8::get_current_platform().post_delayed_task_on_worker_thread(
                TaskPriority::UserVisible,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_release_pooled_chunks_task(task.p()),
                delay.in_seconds_f(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_842_VALUE.p() }),
            );
        }
        AtomicBaseFalse::<TimeTicks, __cxx_atomic_base_impl<TimeTicks>>::store(
            &self.posted_time,
            TimeTicks::now(),
            MEMORY_ORDER_RELAXED,
        );
    }

    pub unsafe fn post_delayed_release_task_if_needed(&self, isolate: Ptr<Isolate>) {
        // Allow some seconds slack if the task was not executed. This could happen if
        // the worker thread on which the task was scheduled has died.
        let pool_timeout = self.config.timeout_in_sec;
        if pool_timeout == 0
            || AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.task_disabled, MEMORY_ORDER_SEQ_CST)
        {
            return;
        }
        let delta = TimeDelta::from_seconds(pool_timeout as isize).add(TIME_SLACK);
        let now = TimeTicks::now();
        let deadline = AtomicBaseFalse::<TimeTicks, __cxx_atomic_base_impl<TimeTicks>>::load(
            &self.posted_time,
            MEMORY_ORDER_RELAXED,
        )
        .add(delta);
        if gt_strong_ordering_2(now.cmp(deadline.base), CmpUnspecifiedParam { _empty: 0 }) {
            self.post_delayed_release_task(isolate, TimeDelta::from_seconds(pool_timeout as isize));
        }
    }
}

/// Allow some seconds slack if the task was not executed. This could happen if
/// the worker thread on which the task was scheduled has died.
pub const TIME_SLACK: TimeDelta = TimeDelta { delta: 4000000 };

impl MemoryPool {
    pub unsafe fn cancel_and_wait_for_task_to_finish_for_testing(&self) {
        self.cancellable_task_manager.cancel_and_wait();
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.task_disabled, true, MEMORY_ORDER_SEQ_CST);
    }

    pub unsafe fn reenable_task_for_testing(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.task_disabled, false, MEMORY_ORDER_SEQ_CST);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_pool.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
