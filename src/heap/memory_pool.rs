// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h

use crate::include::v8_internal::MB;
use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __atomic_base_bool_0, __atomic_base_usize_0, __atomic_base_usize_1, atomic_bool, atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__vector::erase::{
    erase_if_21cf, erase_if_LargePage_ptr_5946, erase_if_PooledPage_640c, erase_if_PooledPage_78ec,
};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_1a1f4, __Cr_source_location___impl_value_4c0ee, source_location,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__atomic::atomic::{__atomic_base_TimeTicks_0, atomic_TimeTicks};
use crate::src::copies::lib::__iterator::move_iterator::{
    make_move_iterator_846e, make_move_iterator___wrap_iter_PooledPage_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_PooledPage_ptr, __wrap_iter_const_PooledPage_ptr, __wrap_iter_const_PooledVirtualMemory_ptr,
    op_eq___wrap_iter_PooledPage_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_3300, make_unique_CancelableTaskManager_0, unique_ptr_CancelableTaskManager,
};
use crate::src::copies::lib::__optional::optional::{
    optional_PooledPage, optional_PooledVirtualMemory, optional_Result_, optional_VirtualMemory,
};
use crate::src::copies::lib::__utility::pair::{get_0_0829, get_0_e59a, get_1_2210, get_1_41e7, pair_4984, pair_49fb};
use crate::src::copies::lib::__utility::swap::{swap_aa6b, swap_b8d8};
use crate::src::copies::lib::__vector::vector::{vector_LargePage_ptr, vector_PooledPage, vector_PooledVirtualMemory};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_94c3, raw_hash_map_e56d,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_1695d, container_internal_op_eq_iterator_ref_iterator_ref_1e24a,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_006ae,
    container_internal_op_ne_iterator_ref_iterator_ref_1c7c0, container_internal_op_ne_iterator_ref_iterator_ref_f73b4,
    raw_hash_set_1bc9, raw_hash_set_1bc9_const_iterator, raw_hash_set_1bc9_iterator, raw_hash_set_6dd8,
    raw_hash_set_6dd8_iterator,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::utils::allocation::VirtualMemory;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    flat_hash_map_Isolate_ptr_8510, flat_hash_map_Isolate_ptr_9a48,
};

impl PooledPage {
    pub unsafe fn ctor_void_ptr(
        this: *mut Self,
        uninitialized_metadata: *mut rt::c_void,
        reservation: *mut VirtualMemory,
        epoch: usize,
    ) {
        (*this).uninitialized_metadata_ = uninitialized_metadata;
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).reservation_, reservation);
        (*this).epoch_ = epoch;
    }

    // static
    pub unsafe fn Create_NormalPage_ptr(ret: *mut Self, metadata: *mut NormalPage, epoch: usize) {
        let mut chunk_reservation = rt::room!(VirtualMemory);
        VirtualMemory::ctor_VirtualMemory_ref(
            &raw mut chunk_reservation,
            BasePage::reserved_memory(metadata as *mut BasePage),
        );
        let _chunk_reservation = rt::guard(&raw mut chunk_reservation);
        let chunk = BasePage::Chunk(metadata as *mut BasePage);
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        NormalPage::dtor(metadata);
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), &raw mut chunk_reservation);
            Self::ctor_void_ptr(ret, metadata as *mut rt::c_void, t_1.live(), epoch);
        }
    }

    // static
    pub unsafe fn Create(ret: *mut Self, metadata: *mut LargePage, epoch: usize) {
        let mut chunk_reservation = rt::room!(VirtualMemory);
        VirtualMemory::ctor_VirtualMemory_ref(
            &raw mut chunk_reservation,
            BasePage::reserved_memory(metadata as *mut BasePage),
        );
        let _chunk_reservation = rt::guard(&raw mut chunk_reservation);
        let chunk = BasePage::Chunk(metadata as *mut BasePage);
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        LargePage::dtor(metadata);
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), &raw mut chunk_reservation);
            Self::ctor_void_ptr(ret, metadata as *mut rt::c_void, t_1.live(), epoch);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            if !VirtualMemory::IsReserved(&raw const (*this).reservation_) {
                break 'body;
            }
            VirtualMemory::Free(&raw mut (*this).reservation_);
            rt::free((*this).uninitialized_metadata_);
        }
        VirtualMemory::dtor(&raw mut (*this).reservation_);
    }

    pub unsafe fn ToResult(this: *mut Self) -> PooledPage_Result_ {
        let uninitialized_chunk = *VirtualMemory::region(&raw const (*this).reservation_);
        let uninitialized_metadata = (*this).uninitialized_metadata_;
        // Reset the reservation without returning the memory which is now owned by
        // the caller of `Release()`.
        VirtualMemory::Reset(&raw mut (*this).reservation_);
        (*this).uninitialized_metadata_ = std::ptr::null_mut::<rt::c_void>();
        PooledPage_Result_ { uninitialized_metadata, uninitialized_chunk }
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn TearDown(this: *mut Self) {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set_6dd8::erase_mutrtcvoid(
            &raw mut (*this).local_pools_.base.base,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        vector_PooledVirtualMemory::clear(&raw mut (*this).shared_pool_);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn TearDown(this: *mut Self) {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set_1bc9::erase_mutrtcvoid(
            &raw mut (*this).local_pools_.base.base,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        vector_PooledPage::clear(&raw mut (*this).shared_pool_);
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn PutLocal(this: *mut Self, isolate: *mut Isolate, entry: *mut MemoryPool_PooledVirtualMemory) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_PooledVirtualMemory::emplace_back_PooledVirtualMemory(
            raw_hash_map_e56d::op_index_Isolate_ptr_5153(&raw mut (*this).local_pools_.base, &raw const isolate),
            entry,
        );
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn PutLocal(this: *mut Self, isolate: *mut Isolate, entry: *mut PooledPage) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_PooledPage::emplace_back_PooledPage(
            raw_hash_map_94c3::op_index_Isolate_ptr_d94a(&raw mut (*this).local_pools_.base, &raw const isolate),
            entry,
        );
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn Get(ret: *mut optional_PooledVirtualMemory, this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set_6dd8::find_Isolate_ptr(&raw mut (*this).local_pools_.base.base, &raw const isolate);
        if container_internal_op_eq_iterator_ref_iterator_ref_1695d(
            &raw const it,
            &raw_hash_set_6dd8::end(&raw mut (*this).local_pools_.base.base),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector_PooledVirtualMemory::empty(&raw const (*this).shared_pool_) {
                let mut shared_entry = rt::room!(MemoryPool_PooledVirtualMemory);
                MemoryPool_PooledVirtualMemory::ctor(
                    &raw mut shared_entry,
                    vector_PooledVirtualMemory::back(&raw mut (*this).shared_pool_),
                );
                let _shared_entry = rt::guard(&raw mut shared_entry);
                vector_PooledVirtualMemory::pop_back(&raw mut (*this).shared_pool_);
                optional_PooledVirtualMemory::ctor_PooledVirtualMemory_0(ret, &raw mut shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set_6dd8::begin(&raw mut (*this).local_pools_.base.base);
        }
        if container_internal_op_ne_iterator_ref_iterator_ref_f73b4(
            &raw const it,
            &raw_hash_set_6dd8::end(&raw mut (*this).local_pools_.base.base),
        ) {
            let entries: *mut vector_PooledVirtualMemory =
                &raw mut (*raw_hash_set_6dd8_iterator::op_arrow(&raw const it)).second;
            let mut local_entry = rt::room!(MemoryPool_PooledVirtualMemory);
            MemoryPool_PooledVirtualMemory::ctor(&raw mut local_entry, vector_PooledVirtualMemory::back(entries));
            let _local_entry = rt::guard(&raw mut local_entry);
            vector_PooledVirtualMemory::pop_back(entries);
            if vector_PooledVirtualMemory::empty(entries) {
                raw_hash_set_6dd8::erase(&raw mut (*this).local_pools_.base.base, it);
            }
            optional_PooledVirtualMemory::ctor_PooledVirtualMemory_0(ret, &raw mut local_entry);
            return;
        }
        *ret = optional_PooledVirtualMemory::new(nullopt);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn Get(ret: *mut optional_PooledPage, this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set_1bc9::find_Isolate_ptr(&raw mut (*this).local_pools_.base.base, &raw const isolate);
        if container_internal_op_eq_iterator_ref_iterator_ref_1e24a(
            &raw const it,
            &raw_hash_set_1bc9::end(&raw mut (*this).local_pools_.base.base),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector_PooledPage::empty(&raw const (*this).shared_pool_) {
                let mut shared_entry = rt::room!(PooledPage);
                PooledPage::ctor(&raw mut shared_entry, vector_PooledPage::back(&raw mut (*this).shared_pool_));
                let _shared_entry = rt::guard(&raw mut shared_entry);
                vector_PooledPage::pop_back(&raw mut (*this).shared_pool_);
                optional_PooledPage::ctor_PooledPage_0(ret, &raw mut shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set_1bc9::begin(&raw mut (*this).local_pools_.base.base);
        }
        if container_internal_op_ne_iterator_ref_iterator_ref_1c7c0(
            &raw const it,
            &raw_hash_set_1bc9::end(&raw mut (*this).local_pools_.base.base),
        ) {
            let entries: *mut vector_PooledPage =
                &raw mut (*raw_hash_set_1bc9_iterator::op_arrow(&raw const it)).second;
            let mut local_entry = rt::room!(PooledPage);
            PooledPage::ctor(&raw mut local_entry, vector_PooledPage::back(entries));
            let _local_entry = rt::guard(&raw mut local_entry);
            vector_PooledPage::pop_back(entries);
            if vector_PooledPage::empty(entries) {
                raw_hash_set_1bc9::erase(&raw mut (*this).local_pools_.base.base, it);
            }
            optional_PooledPage::ctor_PooledPage_0(ret, &raw mut local_entry);
            return;
        }
        *ret = optional_PooledPage::new(nullopt);
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn MoveLocalToShared(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = raw_hash_set_6dd8::find_Isolate_ptr(&raw mut (*this).local_pools_.base.base, &raw const isolate);
        if container_internal_op_ne_iterator_ref_iterator_ref_f73b4(
            &raw const it,
            &raw_hash_set_6dd8::end(&raw mut (*this).local_pools_.base.base),
        ) {
            vector_PooledVirtualMemory::insert_4b2c(
                &raw mut (*this).shared_pool_,
                __wrap_iter_const_PooledVirtualMemory_ptr::new_PooledVirtualMemory_ptr_0(
                    vector_PooledVirtualMemory::end(&raw mut (*this).shared_pool_),
                ),
                make_move_iterator_846e(vector_PooledVirtualMemory::begin(
                    &raw mut (*raw_hash_set_6dd8_iterator::op_arrow(&raw const it)).second,
                )),
                make_move_iterator_846e(vector_PooledVirtualMemory::end(
                    &raw mut (*raw_hash_set_6dd8_iterator::op_arrow(&raw const it)).second,
                )),
            );
            raw_hash_set_6dd8::erase(&raw mut (*this).local_pools_.base.base, it);
        }
        !vector_PooledVirtualMemory::empty(&raw const (*this).shared_pool_)
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn MoveLocalToShared(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = raw_hash_set_1bc9::find_Isolate_ptr(&raw mut (*this).local_pools_.base.base, &raw const isolate);
        if container_internal_op_ne_iterator_ref_iterator_ref_1c7c0(
            &raw const it,
            &raw_hash_set_1bc9::end(&raw mut (*this).local_pools_.base.base),
        ) {
            vector_PooledPage::insert_d739(
                &raw mut (*this).shared_pool_,
                __wrap_iter_const_PooledPage_ptr::new_PooledPage_ptr_0(vector_PooledPage::end(
                    &raw mut (*this).shared_pool_,
                )),
                make_move_iterator___wrap_iter_PooledPage_ptr(vector_PooledPage::begin(
                    &raw mut (*raw_hash_set_1bc9_iterator::op_arrow(&raw const it)).second,
                )),
                make_move_iterator___wrap_iter_PooledPage_ptr(vector_PooledPage::end(
                    &raw mut (*raw_hash_set_1bc9_iterator::op_arrow(&raw const it)).second,
                )),
            );
            raw_hash_set_1bc9::erase(&raw mut (*this).local_pools_.base.base, it);
        }
        !vector_PooledPage::empty(&raw const (*this).shared_pool_)
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn ReleaseShared(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_PooledVirtualMemory::clear(&raw mut (*this).shared_pool_);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn ReleaseShared(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_PooledPage::clear(&raw mut (*this).shared_pool_);
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn ReleaseLocal(this: *mut Self) {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        raw_hash_set_6dd8::clear(&raw mut (*this).local_pools_.base.base);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn ReleaseLocal(this: *mut Self) {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        raw_hash_set_1bc9::clear(&raw mut (*this).local_pools_.base.base);
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn ReleaseLocal_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        raw_hash_set_6dd8::erase_Isolate_ptr(&raw mut (*this).local_pools_.base.base, &raw const isolate);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn ReleaseLocal_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        raw_hash_set_1bc9::erase_Isolate_ptr(&raw mut (*this).local_pools_.base.base, &raw const isolate);
    }

    pub unsafe fn Size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut count: usize = 0;
        let mut begin_1 = raw_hash_set_1bc9::begin_const(&raw const (*this).local_pools_.base.base);
        let end_1 = raw_hash_set_1bc9::end_const(&raw const (*this).local_pools_.base.base);
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_006ae(&raw const begin_1, &raw const end_1)
        {
            let entry: *const pair_4984 = raw_hash_set_1bc9_const_iterator::op_deref(&raw const begin_1);
            count = count.wrapping_add(vector_PooledPage::size(&raw const (*entry).second));
            raw_hash_set_1bc9_const_iterator::op_inc(&raw mut begin_1);
        }
        count = count.wrapping_add(vector_PooledPage::size(&raw const (*this).shared_pool_));
        count
    }

    pub unsafe fn LocalSize(this: *const Self, isolate: *mut Isolate) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let it =
            raw_hash_set_1bc9::find_Isolate_ptr_const(&raw const (*this).local_pools_.base.base, &raw const isolate);
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_006ae(
            &raw const it,
            &raw_hash_set_1bc9::end_const(&raw const (*this).local_pools_.base.base),
        ) {
            vector_PooledPage::size(&raw const (*raw_hash_set_1bc9_const_iterator::op_arrow(&raw const it)).second)
        } else {
            0
        }
    }

    pub unsafe fn SharedSize(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        vector_PooledPage::size(&raw const (*this).shared_pool_)
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    pub unsafe fn ReleaseUpTo(this: *mut Self, release_epoch: usize) -> MemoryPool_PoolReleaseStats {
        let mut entries_to_free = vector_PooledVirtualMemory::new();
        let _entries_to_free = rt::guard(&raw mut entries_to_free);
        let mut pool_emptied: bool = false;
        let collect_entries = MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda {
            entries_to_free: &raw mut entries_to_free,
            release_epoch,
        };
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            // Release shared pages of isolates that were recently torn down.
            erase_if_21cf(&raw mut (*this).shared_pool_, collect_entries);
            // Release pooled pages of local pools.
            let mut non_empty_local_pools = flat_hash_map_Isolate_ptr_8510::new();
            let _non_empty_local_pools = rt::guard(&raw mut non_empty_local_pools);
            let mut begin_1 = raw_hash_set_6dd8::begin(&raw mut (*this).local_pools_.base.base);
            let end_1 = raw_hash_set_6dd8::end(&raw mut (*this).local_pools_.base.base);
            while container_internal_op_ne_iterator_ref_iterator_ref_f73b4(&raw const begin_1, &raw const end_1) {
                let parts: *mut pair_49fb = raw_hash_set_6dd8_iterator::op_deref(&raw const begin_1);
                let isolate: *const *mut Isolate = get_0_0829(parts);
                let entries: *mut vector_PooledVirtualMemory = get_1_2210(parts);
                erase_if_21cf(entries, collect_entries);
                if !vector_PooledVirtualMemory::empty(entries) {
                    raw_hash_set_6dd8::emplace_Isolate_ptr_ref_0ab3(
                        &raw mut non_empty_local_pools.base.base,
                        isolate,
                        entries,
                    );
                }
                raw_hash_set_6dd8_iterator::op_inc(&raw mut begin_1);
            }
            swap_aa6b(&raw mut (*this).local_pools_, &raw mut non_empty_local_pools);
            if raw_hash_set_6dd8::empty(&raw const (*this).local_pools_.base.base)
                && vector_PooledVirtualMemory::empty(&raw const (*this).shared_pool_)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        MemoryPool_PoolReleaseStats {
            removed_entries: vector_PooledVirtualMemory::size(&raw const entries_to_free),
            pool_emptied,
        }
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    pub unsafe fn ReleaseUpTo(this: *mut Self, release_epoch: usize) -> MemoryPool_PoolReleaseStats {
        let mut entries_to_free = vector_PooledPage::new();
        let _entries_to_free = rt::guard(&raw mut entries_to_free);
        let mut pool_emptied: bool = false;
        let collect_entries = MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda {
            entries_to_free: &raw mut entries_to_free,
            release_epoch,
        };
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            // Release shared pages of isolates that were recently torn down.
            erase_if_PooledPage_78ec(&raw mut (*this).shared_pool_, collect_entries);
            // Release pooled pages of local pools.
            let mut non_empty_local_pools = flat_hash_map_Isolate_ptr_9a48::new();
            let _non_empty_local_pools = rt::guard(&raw mut non_empty_local_pools);
            let mut begin_1 = raw_hash_set_1bc9::begin(&raw mut (*this).local_pools_.base.base);
            let end_1 = raw_hash_set_1bc9::end(&raw mut (*this).local_pools_.base.base);
            while container_internal_op_ne_iterator_ref_iterator_ref_1c7c0(&raw const begin_1, &raw const end_1) {
                let parts: *mut pair_4984 = raw_hash_set_1bc9_iterator::op_deref(&raw const begin_1);
                let isolate: *const *mut Isolate = get_0_e59a(parts);
                let entries: *mut vector_PooledPage = get_1_41e7(parts);
                erase_if_PooledPage_78ec(entries, collect_entries);
                if !vector_PooledPage::empty(entries) {
                    raw_hash_set_1bc9::emplace_Isolate_ptr_ref_dac7(
                        &raw mut non_empty_local_pools.base.base,
                        isolate,
                        entries,
                    );
                }
                raw_hash_set_1bc9_iterator::op_inc(&raw mut begin_1);
            }
            swap_b8d8(&raw mut (*this).local_pools_, &raw mut non_empty_local_pools);
            if raw_hash_set_1bc9::empty(&raw const (*this).local_pools_.base.base)
                && vector_PooledPage::empty(&raw const (*this).shared_pool_)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        MemoryPool_PoolReleaseStats {
            removed_entries: vector_PooledPage::size(&raw const entries_to_free),
            pool_emptied,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda {
    pub entries_to_free: *mut vector_PooledVirtualMemory,
    pub release_epoch: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda {
    pub entries_to_free: *mut vector_PooledPage,
    pub release_epoch: usize,
}

impl MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut MemoryPool_PooledVirtualMemory) -> bool {
        if MemoryPool_PooledVirtualMemory::epoch(entry) <= (*this).release_epoch {
            vector_PooledVirtualMemory::push_back((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut PooledPage) -> bool {
        if PooledPage::epoch(entry) <= (*this).release_epoch {
            vector_PooledPage::push_back((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl MemoryPool_LargePagePoolImpl {
    pub unsafe fn Add(this: *mut Self, pages: *mut vector_LargePage_ptr, epoch: usize) -> bool {
        let mut added_to_pool: bool = false;
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let max_total_size: usize = (*this).config_.max_large_page_pool_size.wrapping_mul(MB as usize);
        erase_if_LargePage_ptr_5946(
            pages,
            MemoryPool_LargePagePoolImpl_Add_Lambda {
                this_: this,
                added_to_pool: &raw mut added_to_pool,
                epoch,
                max_total_size,
            },
        );
        added_to_pool
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_LargePagePoolImpl_Add_Lambda {
    pub this_: *mut MemoryPool_LargePagePoolImpl,
    pub added_to_pool: *mut bool,
    pub epoch: usize,
    pub max_total_size: usize,
}

impl MemoryPool_LargePagePoolImpl_Add_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, page: *mut LargePage) -> bool {
        if (*(*this).this_).total_size_.wrapping_add(BasePage::size(page as *const BasePage)) > (*this).max_total_size {
            return false;
        }
        (*(*this).this_).total_size_ =
            (*(*this).this_).total_size_.wrapping_add(BasePage::size(page as *const BasePage));
        {
            rt::temp!(t_1, PooledPage);
            vector_PooledPage::emplace_back_PooledPage(&raw mut (*(*this).this_).pages_, {
                PooledPage::Create(t_1.p(), page, (*this).epoch);
                t_1.live()
            })
        };
        *(*this).added_to_pool = true;
        true
    }
}

impl MemoryPool_LargePagePoolImpl {
    pub unsafe fn Remove(this: *mut Self, isolate: *mut Isolate, chunk_size: usize) -> optional_Result_ {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut selected = vector_PooledPage::end(&raw mut (*this).pages_);
        // Best-fit: Select smallest large page large with a size of at least
        // |chunk_size|. In case the page is larger than necessary, the next full GC
        // will trim down its size.
        let mut it = vector_PooledPage::begin(&raw mut (*this).pages_);
        while !{
            let a_2 = vector_PooledPage::end(&raw mut (*this).pages_);
            op_eq___wrap_iter_PooledPage_ptr_ref(it, a_2)
        } {
            'next: {
                let page_size = PooledPage::size(it.op_arrow());
                if page_size < chunk_size {
                    break 'next;
                }
                let a_4 = vector_PooledPage::end(&raw mut (*this).pages_);
                if op_eq___wrap_iter_PooledPage_ptr_ref(selected, a_4)
                    || page_size < PooledPage::size(selected.op_arrow())
                {
                    selected = it;
                }
            }
            __wrap_iter_PooledPage_ptr::op_post_inc(&raw mut it, 0);
        }
        let a_6 = vector_PooledPage::end(&raw mut (*this).pages_);
        if op_eq___wrap_iter_PooledPage_ptr_ref(selected, a_6) {
            return optional_Result_::new_nullopt_t(nullopt);
        }
        let mut result = rt::room!(PooledPage);
        PooledPage::ctor(&raw mut result, selected.op_deref());
        let _result = rt::guard(&raw mut result);
        (*this).total_size_ = (*this).total_size_.wrapping_sub(PooledPage::size(&raw const result));
        vector_PooledPage::erase(
            &raw mut (*this).pages_,
            __wrap_iter_const_PooledPage_ptr::new_PooledPage_ptr_0(selected),
        );
        optional_Result_::new_Result__0(&mut PooledPage::ToResult(&raw mut result))
    }

    pub unsafe fn ReleaseAll(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_PooledPage::clear(&raw mut (*this).pages_);
        (*this).total_size_ = 0;
    }

    pub unsafe fn ReleaseUpTo(this: *mut Self, release_epoch: usize) -> MemoryPool_PoolReleaseStats {
        let mut entries_to_free = vector_PooledPage::new();
        let _entries_to_free = rt::guard(&raw mut entries_to_free);
        let mut pool_emptied: bool = false;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            erase_if_PooledPage_640c(
                &raw mut (*this).pages_,
                MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda {
                    this_: this,
                    entries_to_free: &raw mut entries_to_free,
                    release_epoch,
                },
            );
            if vector_PooledPage::empty(&raw const (*this).pages_) {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        MemoryPool_PoolReleaseStats {
            removed_entries: vector_PooledPage::size(&raw const entries_to_free),
            pool_emptied,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda {
    pub this_: *mut MemoryPool_LargePagePoolImpl,
    pub entries_to_free: *mut vector_PooledPage,
    pub release_epoch: usize,
}

impl MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda {
    #[inline]
    pub unsafe fn call_PooledPage(this: *const Self, entry: *mut PooledPage) -> bool {
        if PooledPage::epoch(entry) <= (*this).release_epoch {
            (*(*this).this_).total_size_ = (*(*this).this_).total_size_.wrapping_sub(PooledPage::size(entry));
            vector_PooledPage::push_back((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl MemoryPool_LargePagePoolImpl {
    pub unsafe fn ComputeTotalSize(this: *const Self) -> usize {
        let mut result: usize = 0;
        for entry in rt::each(
            vector_PooledPage::begin_const(&raw const (*this).pages_).__i_,
            vector_PooledPage::end_const(&raw const (*this).pages_).__i_,
        ) {
            result = result.wrapping_add(PooledPage::size(entry));
        }
        result
    }

    pub unsafe fn TearDown(this: *mut Self) {
        rt::check!(vector_PooledPage::empty(&raw const (*this).pages_), V8_Fatal, c"pages_.empty()");
    }
}

impl MemoryPool {
    pub unsafe fn CreatePooledPage(ret: *mut PooledPage, this: *mut Self, metadata: *mut NormalPage) {
        PooledPage::Create_NormalPage_ptr(
            ret,
            metadata,
            __atomic_base_usize_0::load(&raw const (*this).current_epoch_.base.base, memory_order_relaxed),
        );
    }

    pub unsafe fn ctor(this: *mut Self, isolate_group: *mut IsolateGroup, config: MemoryPool_Config) {
        (*this).isolate_group_ = isolate_group;
        (*this).config_ = config;
        (*this).task_disabled_ = atomic_bool::new_bool(false);
        MemoryPool_PoolImpl_PooledPage::ctor(&raw mut (*this).page_pool_, config);
        MemoryPool_PoolImpl_PooledVirtualMemory::ctor(&raw mut (*this).zone_pool_, config);
        MemoryPool_LargePagePoolImpl::ctor(&raw mut (*this).large_pool_, config);
        (*this).current_epoch_ = atomic_usize::new_usize(0);
        (*this).posted_time_ = atomic_TimeTicks::new();
        (*this).cancellable_task_manager_ = make_unique_CancelableTaskManager_0();
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CancelableTaskManager::dtor(&raw mut (*this).cancellable_task_manager_);
        MemoryPool_LargePagePoolImpl::dtor(&raw mut (*this).large_pool_);
        MemoryPool_PoolImpl_PooledVirtualMemory::dtor(&raw mut (*this).zone_pool_);
        MemoryPool_PoolImpl_PooledPage::dtor(&raw mut (*this).page_pool_);
    }

    pub unsafe fn ReleaseOnTearDown(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).config_.share_memory_on_teardown {
            Self::ReleaseImmediately(this, isolate);
            return;
        }
        MemoryPool_PoolImpl_PooledPage::MoveLocalToShared(&raw mut (*this).page_pool_, isolate);
        MemoryPool_PoolImpl_PooledVirtualMemory::MoveLocalToShared(&raw mut (*this).zone_pool_, isolate);
        MemoryPool_LargePagePoolImpl::ReleaseAll(&raw mut (*this).large_pool_);
    }

    pub unsafe fn ReleaseImmediately(this: *mut Self, isolate: *mut Isolate) {
        MemoryPool_PoolImpl_PooledPage::ReleaseLocal_Isolate_ptr(&raw mut (*this).page_pool_, isolate);
        MemoryPool_PoolImpl_PooledVirtualMemory::ReleaseLocal_Isolate_ptr(&raw mut (*this).zone_pool_, isolate);
        MemoryPool_LargePagePoolImpl::ReleaseAll(&raw mut (*this).large_pool_);
    }

    pub unsafe fn ReleaseAllImmediately(this: *mut Self) {
        MemoryPool_PoolImpl_PooledPage::ReleaseLocal(&raw mut (*this).page_pool_);
        MemoryPool_PoolImpl_PooledPage::ReleaseShared(&raw mut (*this).page_pool_);
        MemoryPool_PoolImpl_PooledVirtualMemory::ReleaseLocal(&raw mut (*this).zone_pool_);
        MemoryPool_PoolImpl_PooledVirtualMemory::ReleaseShared(&raw mut (*this).zone_pool_);
        MemoryPool_LargePagePoolImpl::ReleaseAll(&raw mut (*this).large_pool_);
    }

    pub unsafe fn TearDown(this: *mut Self) {
        // Cancel all the scheduled releasing tasks first.
        CancelableTaskManager::CancelAndWait((*this).cancellable_task_manager_.op_arrow());
        MemoryPool_PoolImpl_PooledPage::TearDown(&raw mut (*this).page_pool_);
        MemoryPool_PoolImpl_PooledVirtualMemory::TearDown(&raw mut (*this).zone_pool_);
        MemoryPool_LargePagePoolImpl::TearDown(&raw mut (*this).large_pool_);
    }

    pub unsafe fn ReleaseUpTo(this: *mut Self, release_epoch: usize) -> MemoryPool_ReleaseStats {
        let parts = MemoryPool_PoolImpl_PooledPage::ReleaseUpTo(&raw mut (*this).page_pool_, release_epoch);
        let parts_2 = MemoryPool_LargePagePoolImpl::ReleaseUpTo(&raw mut (*this).large_pool_, release_epoch);
        let parts_3 = MemoryPool_PoolImpl_PooledVirtualMemory::ReleaseUpTo(&raw mut (*this).zone_pool_, release_epoch);
        MemoryPool_ReleaseStats {
            pages_removed: parts.removed_entries,
            large_pages_removed: parts_2.removed_entries,
            zone_reservations_removed: parts_3.removed_entries,
            pool_emptied: parts.pool_emptied && parts_2.pool_emptied && parts_3.pool_emptied,
        }
    }

    pub unsafe fn GetCount(this: *const Self, isolate: *mut Isolate) -> usize {
        MemoryPool_PoolImpl_PooledPage::LocalSize(&raw const (*this).page_pool_, isolate)
    }

    pub unsafe fn GetSharedCount(this: *const Self) -> usize {
        MemoryPool_PoolImpl_PooledPage::SharedSize(&raw const (*this).page_pool_)
    }

    pub unsafe fn GetTotalCount(this: *const Self) -> usize {
        MemoryPool_PoolImpl_PooledPage::Size(&raw const (*this).page_pool_)
    }

    pub unsafe fn Add(this: *mut Self, isolate: *mut Isolate, page: *mut MutablePage) {
        {
            rt::temp!(t_1, PooledPage);
            PooledPage::Create_NormalPage_ptr(
                t_1.p(),
                page as *mut NormalPage,
                __atomic_base_usize_0::load(&raw const (*this).current_epoch_.base.base, memory_order_relaxed),
            );
            MemoryPool_PoolImpl_PooledPage::PutLocal(&raw mut (*this).page_pool_, isolate, t_1.live());
        }
        Self::PostDelayedReleaseTaskIfNeeded(this, isolate);
    }

    pub unsafe fn Remove(this: *mut Self, isolate: *mut Isolate) -> optional_Result_ {
        let mut result = rt::room!(optional_PooledPage);
        MemoryPool_PoolImpl_PooledPage::Get(&raw mut result, &raw mut (*this).page_pool_, isolate);
        let _result = rt::guard(&raw mut result);
        if !optional_PooledPage::to_bool(&raw const result) {
            return optional_Result_::new_nullopt_t(nullopt);
        }
        optional_Result_::new_Result__0(&mut PooledPage::ToResult(optional_PooledPage::op_arrow(&raw mut result)))
    }

    pub unsafe fn AddLarge(this: *mut Self, isolate: *mut Isolate, pages: *mut vector_LargePage_ptr) {
        MemoryPool_LargePagePoolImpl::Add(
            &raw mut (*this).large_pool_,
            pages,
            __atomic_base_usize_0::load(&raw const (*this).current_epoch_.base.base, memory_order_relaxed),
        );
        Self::PostDelayedReleaseTaskIfNeeded(this, isolate);
    }

    pub unsafe fn RemoveLarge(this: *mut Self, isolate: *mut Isolate, chunk_size: usize) -> optional_Result_ {
        MemoryPool_LargePagePoolImpl::Remove(&raw mut (*this).large_pool_, isolate, chunk_size)
    }

    pub unsafe fn AddZoneReservation(this: *mut Self, isolate: *mut Isolate, zone_reservation: *mut VirtualMemory) {
        {
            rt::temp!(t_2, VirtualMemory);
            rt::temp!(t_1, MemoryPool_PooledVirtualMemory);
            MemoryPool_PooledVirtualMemory::ctor_VirtualMemory(
                t_1.p(),
                {
                    VirtualMemory::ctor_VirtualMemory_ref(t_2.p(), zone_reservation);
                    t_2.live()
                },
                __atomic_base_usize_0::load(&raw const (*this).current_epoch_.base.base, memory_order_relaxed),
            );
            MemoryPool_PoolImpl_PooledVirtualMemory::PutLocal(&raw mut (*this).zone_pool_, isolate, t_1.live());
        }
        Self::PostDelayedReleaseTaskIfNeeded(this, isolate);
    }

    pub unsafe fn RemoveZoneReservation(ret: *mut optional_VirtualMemory, this: *mut Self, isolate: *mut Isolate) {
        let mut result = rt::room!(optional_PooledVirtualMemory);
        MemoryPool_PoolImpl_PooledVirtualMemory::Get(&raw mut result, &raw mut (*this).zone_pool_, isolate);
        let _result = rt::guard(&raw mut result);
        if optional_PooledVirtualMemory::to_bool(&raw const result) {
            optional_VirtualMemory::ctor_VirtualMemory_0(
                ret,
                MemoryPool_PooledVirtualMemory::virtual_memory(optional_PooledVirtualMemory::op_arrow(&raw mut result)),
            );
        } else {
            *ret = optional_VirtualMemory::new_nullopt_t(nullopt);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_ReleasePooledChunksTask {
    pub base: CancelableTask,
    pub config_: MemoryPool_Config,
    pub isolate_: *mut Isolate,
    pub pool_: *mut MemoryPool,
    pub release_epoch_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_ReleasePooledChunksTask_vtable {
    pub destroy: unsafe fn(*mut MemoryPool_ReleasePooledChunksTask),
    pub delete: unsafe fn(*mut MemoryPool_ReleasePooledChunksTask),
    pub Run: unsafe fn(*mut MemoryPool_ReleasePooledChunksTask),
    pub RunInternal: unsafe fn(*mut MemoryPool_ReleasePooledChunksTask),
}

pub static MemoryPool_ReleasePooledChunksTask_VTABLE: rt::Const<(
    rt::VTable<MemoryPool_ReleasePooledChunksTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryPool_ReleasePooledChunksTask_vtable {
            destroy: MemoryPool_ReleasePooledChunksTask::dtor,
            delete: |p0| unsafe {
                MemoryPool_ReleasePooledChunksTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: MemoryPool_ReleasePooledChunksTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                MemoryPool_ReleasePooledChunksTask::dtor(
                    (p0 as *mut u8).sub(32) as *mut MemoryPool_ReleasePooledChunksTask
                )
            },
            delete: |p0| unsafe {
                MemoryPool_ReleasePooledChunksTask::dtor(
                    (p0 as *mut u8).sub(32) as *mut MemoryPool_ReleasePooledChunksTask
                );
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl MemoryPool_ReleasePooledChunksTask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        config: MemoryPool_Config,
        isolate: *mut Isolate,
        pool: *mut MemoryPool,
        release_epoch: usize,
    ) {
        CancelableTask::ctor_CancelableTaskManager_ptr(
            this as *mut CancelableTask,
            if config.single_threaded && !isolate.is_null() {
                Isolate::cancelable_task_manager(isolate)
            } else {
                (*pool).cancellable_task_manager_.get()
            },
        );
        (*this).base.base_Cancelable.vptr =
            &raw const MemoryPool_ReleasePooledChunksTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr =
            &raw const MemoryPool_ReleasePooledChunksTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).config_ = config;
        (*this).isolate_ = isolate;
        (*this).pool_ = pool;
        (*this).release_epoch_ = release_epoch;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        let stats = MemoryPool::ReleaseUpTo((*this).pool_, (*this).release_epoch_);
        if (*this).config_.trace_gc_nvp {
            // Run printing on *some* isolate. The isolate_ field may be destroyed -
            // it's only used for posting a task on the single threaded configuration.
            IsolateGroup::FindAnotherIsolateLocked_Lambda(
                (*(*this).pool_).isolate_group_,
                std::ptr::null_mut::<Isolate>(),
                MemoryPool_ReleasePooledChunksTask_RunInternal_Lambda { stats: &raw const stats },
            );
        }
        // Repost itself to the next heartbeat only if pool is not fully emptied.
        if !stats.pool_emptied {
            MemoryPool::PostDelayedReleaseTask(
                (*this).pool_,
                (*this).isolate_,
                TimeDelta::FromSeconds((*this).config_.timeout_in_sec as isize),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_ReleasePooledChunksTask_RunInternal_Lambda {
    pub stats: *const MemoryPool_ReleaseStats,
}

impl MemoryPool_ReleasePooledChunksTask_RunInternal_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate) {
        Isolate::PrintWithTimestamp(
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

impl MemoryPool {
    pub unsafe fn PostDelayedReleaseTask(this: *mut Self, isolate: *mut Isolate, delay: TimeDelta) {
        // With these scheme, a pooled page may be reclaimed in [timeout, 2 * timeout)
        // second. This helps to prevent the case when a page is too prematurely
        // freed, e.g. when a GC runs right before the task is executed.
        let release_epoch =
            __atomic_base_usize_1::fetch_add(&raw mut (*this).current_epoch_.base, 1, memory_order_relaxed);
        let mut task = make_unique_3300(&raw const (*this).config_, isolate, this, release_epoch);
        let _task = rt::guard(&raw mut task);
        if (*this).config_.single_threaded && !isolate.is_null() {
            TaskRunner::PostDelayedTask(
                rt::scoped(Isolate::task_runner(isolate)).0.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_f9c0(&raw mut task),
                TimeDelta::InSecondsF(&raw const delay),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a1f4.p() }),
            );
        } else {
            // We use priority `kUserVisible` to avoid priority inversion with the main
            // thread when taking a global lock to work with the memory pool.
            Platform::PostDelayedTaskOnWorkerThread(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_Task_abff1::new_f9c0(&raw mut task),
                TimeDelta::InSecondsF(&raw const delay),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4c0ee.p() }),
            );
        }
        __atomic_base_TimeTicks_0::store(&raw mut (*this).posted_time_.base, TimeTicks::Now(), memory_order_relaxed);
    }

    pub unsafe fn PostDelayedReleaseTaskIfNeeded(this: *mut Self, isolate: *mut Isolate) {
        // Allow some seconds slack if the task was not executed. This could happen if
        // the worker thread on which the task was scheduled has died.
        let pool_timeout = (*this).config_.timeout_in_sec;
        if pool_timeout == 0 || __atomic_base_bool_0::load(&raw const (*this).task_disabled_.base, memory_order_seq_cst)
        {
            return;
        }
        let delta: TimeDelta =
            TimeDelta::FromSeconds(pool_timeout as isize).op_add(MemoryPool_PostDelayedReleaseTaskIfNeeded_kTimeSlack);
        let now = TimeTicks::Now();
        let deadline: TimeTicks =
            __atomic_base_TimeTicks_0::load(&raw const (*this).posted_time_.base, memory_order_relaxed)
                .base
                .op_add(delta);
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
            now.base.op_cmp(deadline.base),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            Self::PostDelayedReleaseTask(this, isolate, TimeDelta::new());
        }
    }
}

// Allow some seconds slack if the task was not executed. This could happen if
// the worker thread on which the task was scheduled has died.
pub const MemoryPool_PostDelayedReleaseTaskIfNeeded_kTimeSlack: TimeDelta = TimeDelta { delta_: 4000000 };

impl MemoryPool {
    pub unsafe fn CancelAndWaitForTaskToFinishForTesting(this: *mut Self) {
        CancelableTaskManager::CancelAndWait((*this).cancellable_task_manager_.op_arrow());
        __atomic_base_bool_0::store(&raw mut (*this).task_disabled_.base, true, memory_order_seq_cst);
    }

    pub unsafe fn ReenableTaskForTesting(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).task_disabled_.base, false, memory_order_seq_cst);
    }
}

// PooledPage converts a metadata object into a pooled entry. The metadata entry
// should be considered invalid after invoking `Create()`. PooledPage takes over
// memory reservations from the MemoryChunk and the metadata objects.
//
// The purpose of PooledPage is making explicit where destructors are called and
// memory is freed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPage {
    pub uninitialized_metadata_: *mut rt::c_void,
    // The reservation that was previously used by MemoryChunk.
    pub reservation_: VirtualMemory,
    pub epoch_: usize,
}

impl rt::Destroy for PooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PooledPage) { PooledPage::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPage_Result_ {
    pub uninitialized_metadata: *mut rt::c_void,
    pub uninitialized_chunk: AddressRegion,
}

impl PooledPage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).uninitialized_metadata_ = (*p1).uninitialized_metadata_;
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).reservation_, &raw mut (*p1).reservation_);
        (*this).epoch_ = (*p1).epoch_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).uninitialized_metadata_ = (*p1).uninitialized_metadata_;
        VirtualMemory::op_assign(&raw mut (*this).reservation_, &raw mut (*p1).reservation_);
        (*this).epoch_ = (*p1).epoch_;
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VirtualMemory::size(&raw const (*this).reservation_) }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch_ }
}

// Pool that keeps memory cached until explicitly flushed. The pool assumes that
// memory can be freely reused and globally shared. E.g., pages entering the
// pool can immediately be reused by some other Isolate.
//
// Currently used for pages and zone reservations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool {
    pub isolate_group_: *mut IsolateGroup,
    pub config_: MemoryPool_Config,
    pub task_disabled_: atomic_bool,
    pub page_pool_: MemoryPool_PoolImpl_PooledPage,
    pub zone_pool_: MemoryPool_PoolImpl_PooledVirtualMemory,
    pub large_pool_: MemoryPool_LargePagePoolImpl,
    pub current_epoch_: atomic_usize,
    pub posted_time_: atomic_TimeTicks,
    pub cancellable_task_manager_: unique_ptr_CancelableTaskManager,
}

// Config struct used to initialize MemoryPool. We save the flags in it and
// don't use v8_flags directly to avoid races (especially for tests using
// FlagScope).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_Config {
    pub single_threaded: bool,
    pub share_memory_on_teardown: bool,
    pub trace_gc_nvp: bool,
    pub max_large_page_pool_size: usize,
    pub timeout_in_sec: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PoolReleaseStats {
    pub removed_entries: usize,
    pub pool_emptied: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PoolImpl_PooledVirtualMemory {
    pub config_: MemoryPool_Config,
    pub local_pools_: flat_hash_map_Isolate_ptr_8510,
    pub shared_pool_: vector_PooledVirtualMemory,
    pub mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PoolImpl_PooledPage {
    pub config_: MemoryPool_Config,
    pub local_pools_: flat_hash_map_Isolate_ptr_9a48,
    pub shared_pool_: vector_PooledPage,
    pub mutex_: Mutex,
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, config: MemoryPool_Config) {
        (*this).config_ = config;
        (*this).local_pools_ = flat_hash_map_Isolate_ptr_8510::new();
        (*this).shared_pool_ = vector_PooledVirtualMemory::new();
        Mutex::ctor(&raw mut (*this).mutex_);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, config: MemoryPool_Config) {
        (*this).config_ = config;
        (*this).local_pools_ = flat_hash_map_Isolate_ptr_9a48::new();
        (*this).shared_pool_ = vector_PooledPage::new();
        Mutex::ctor(&raw mut (*this).mutex_);
    }
}

impl MemoryPool_PoolImpl_PooledVirtualMemory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        vector_PooledVirtualMemory::dtor(&raw mut (*this).shared_pool_);
        flat_hash_map_Isolate_ptr_8510::dtor(&raw mut (*this).local_pools_);
    }
}

impl MemoryPool_PoolImpl_PooledPage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        vector_PooledPage::dtor(&raw mut (*this).shared_pool_);
        flat_hash_map_Isolate_ptr_9a48::dtor(&raw mut (*this).local_pools_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_LargePagePoolImpl {
    pub config_: MemoryPool_Config,
    pub mutex_: Mutex,
    pub pages_: vector_PooledPage,
    pub total_size_: usize,
}

impl MemoryPool_LargePagePoolImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, config: MemoryPool_Config) {
        (*this).config_ = config;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).pages_ = vector_PooledPage::new();
        (*this).total_size_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_PooledPage::dtor(&raw mut (*this).pages_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PooledVirtualMemory {
    pub memory_: VirtualMemory,
    pub epoch_: usize,
}

impl rt::Destroy for MemoryPool_PooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryPool_PooledVirtualMemory) { MemoryPool_PooledVirtualMemory::dtor(this) }
}

impl MemoryPool_PooledVirtualMemory {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).memory_, &raw mut (*p1).memory_);
        (*this).epoch_ = (*p1).epoch_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        VirtualMemory::op_assign(&raw mut (*this).memory_, &raw mut (*p1).memory_);
        (*this).epoch_ = (*p1).epoch_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VirtualMemory::dtor(&raw mut (*this).memory_); }

    #[inline]
    pub unsafe fn ctor_VirtualMemory(this: *mut Self, memory: *mut VirtualMemory, epoch: usize) {
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).memory_, memory);
        (*this).epoch_ = epoch;
    }

    #[inline]
    pub unsafe fn virtual_memory(this: *mut Self) -> *mut VirtualMemory { &raw mut (*this).memory_ }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).epoch_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_ReleaseStats {
    pub pages_removed: usize,
    pub large_pages_removed: usize,
    pub zone_reservations_removed: usize,
    pub pool_emptied: bool,
}
