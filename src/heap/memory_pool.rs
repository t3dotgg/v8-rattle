// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h

use crate::include::v8_internal::MB;
use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_TimeTicks_0, atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__iterator::move_iterator::make_move_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_CancelableTaskManager};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_PooledPage_0,
    __optional_move_base_PooledVirtualMemory_0, __optional_move_base_VirtualMemory_0,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::erase::{
    erase_if_21cf, erase_if_LargePage_ptr_5946, erase_if_PooledPage_640c, erase_if_PooledPage_78ec,
};
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_LargePage_ptr, vector_PooledPage, vector_PooledVirtualMemory};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_1a1f4, __Cr_source_location___impl_value_4c0ee, source_location,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_CancelableTaskManager_0, make_unique_ReleasePooledChunksTask_0,
};
use crate::src::copies::lib::__utility::swap::{swap_aa6b, swap_b8d8};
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
    FlatHashMapPolicy, flat_hash_map, flat_hash_map_Isolate_ptr_8510, flat_hash_map_Isolate_ptr_9a48,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_94c3, raw_hash_map_e56d,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_4462b,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f,
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, raw_hash_set_1bc9, raw_hash_set_1bc9_const_iterator,
    raw_hash_set_1bc9_iterator, raw_hash_set_6dd8, raw_hash_set_6dd8_iterator,
};
use rt::offset_of;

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

    /// Bottlenecks for converting metadata objects into the pooled page
    /// counterpart.
    pub unsafe fn Create_NormalPage_ptr(ret: *mut Self, metadata: *mut NormalPage, epoch: usize) {
        // This method is called only on the main thread and only during the
        // atomic pause so a lock is not needed.
        // Ensure that ReleaseAllAllocatedMemory() was called on the page.
        rt::local!(chunk_reservation, VirtualMemory);
        VirtualMemory::ctor_VirtualMemory_ref(chunk_reservation, BasePage::reserved_memory(metadata as *mut BasePage));
        let _chunk_reservation = rt::guard(chunk_reservation);
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        NormalPage::dtor(metadata);
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), chunk_reservation);
            Self::ctor_void_ptr(ret, metadata as *mut rt::c_void, t_1.live(), epoch);
        }
    }

    pub unsafe fn Create(ret: *mut Self, metadata: *mut LargePage, epoch: usize) {
        // Ensure that ReleaseAllAllocatedMemory() was called on the page.
        rt::local!(chunk_reservation, VirtualMemory);
        VirtualMemory::ctor_VirtualMemory_ref(chunk_reservation, BasePage::reserved_memory(metadata as *mut BasePage));
        let _chunk_reservation = rt::guard(chunk_reservation);
        // Destroy the chunk and the metadata object but do not release the underlying
        // memory as that is going to be pooled.
        LargePage::dtor(metadata);
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), chunk_reservation);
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

    /// Transfers ownership to a `Result` that is then used by the callers to
    /// initialize the chunk and metadata.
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

impl MemoryPool_PoolImpl<MemoryPool_PooledVirtualMemory> {
    pub unsafe fn internal_TearDown_dfc79(this: *mut Self) {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set_6dd8::container_internal_erase_mutrtcvoid_mutrtcvoid_ref_3338_f063a(
            &raw mut (*this).local_pools_.base.base,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        vector_PooledVirtualMemory::__Cr_clear_57f53(&raw mut (*this).shared_pool_);
    }

    pub unsafe fn PutLocal_PooledVirtualMemory(
        this: *mut Self,
        isolate: *mut Isolate,
        entry: *mut MemoryPool_PooledVirtualMemory,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_PooledVirtualMemory::emplace_back_PooledVirtualMemory(
            raw_hash_map_e56d::op_index_Isolate_ptr_5153(&raw mut (*this).local_pools_.base, &raw const isolate),
            entry,
        );
    }

    pub unsafe fn internal_Get_Isolate_ptr_83049(
        ret: *mut __Cr_optional_695cf<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set_6dd8::container_internal_find_T_3509_5921d(
            &raw mut (*this).local_pools_.base.base,
            &raw const isolate,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
            map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        >(
            &raw const it,
            &raw_hash_set_6dd8::end::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                &raw mut (*this).local_pools_.base.base,
            ),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector_PooledVirtualMemory::empty(&raw const (*this).shared_pool_) {
                rt::local!(shared_entry, MemoryPool_PooledVirtualMemory);
                MemoryPool_PooledVirtualMemory::ctor(
                    shared_entry,
                    vector_PooledVirtualMemory::back(&raw mut (*this).shared_pool_),
                );
                let _shared_entry = rt::guard(shared_entry);
                vector_PooledVirtualMemory::__Cr_pop_back_c61b9(&raw mut (*this).shared_pool_);
                __Cr_optional_695cf::<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>::ctor_PooledVirtualMemory_0(ret, shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set_6dd8::begin::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                &raw mut (*this).local_pools_.base.base,
            );
        }
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
            map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        >(
            &raw const it,
            &raw_hash_set_6dd8::end::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                &raw mut (*this).local_pools_.base.base,
            ),
        ) {
            let entries = &raw mut (*raw_hash_set_6dd8_iterator::op_arrow(&raw const it)).second;
            rt::local!(local_entry, MemoryPool_PooledVirtualMemory);
            MemoryPool_PooledVirtualMemory::ctor(local_entry, vector_PooledVirtualMemory::back(entries));
            let _local_entry = rt::guard(local_entry);
            vector_PooledVirtualMemory::__Cr_pop_back_c61b9(entries);
            if vector_PooledVirtualMemory::empty(entries) {
                raw_hash_set_6dd8::container_internal_erase_iterator_ef6f9(&raw mut (*this).local_pools_.base.base, it);
            }
            __Cr_optional_695cf::<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>::ctor_PooledVirtualMemory_0(ret, local_entry);
            return;
        }
        *ret = __Cr_optional_695cf::<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>::__Cr_new_nullopt_t_77985(nullopt);
    }

    pub unsafe fn internal_MoveLocalToShared_Isolate_ptr_e5794(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = raw_hash_set_6dd8::container_internal_find_T_3509_5921d(
            &raw mut (*this).local_pools_.base.base,
            &raw const isolate,
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
            map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        >(
            &raw const it,
            &raw_hash_set_6dd8::end::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                &raw mut (*this).local_pools_.base.base,
            ),
        ) {
            vector_PooledVirtualMemory::insert_4b2c(
                &raw mut (*this).shared_pool_,
                __wrap_iter::<*const MemoryPool_PooledVirtualMemory>::new_T_56(vector_PooledVirtualMemory::end(
                    &raw mut (*this).shared_pool_,
                )),
                make_move_iterator::<MemoryPool_PooledVirtualMemory>(vector_PooledVirtualMemory::begin(
                    &raw mut (*raw_hash_set_6dd8_iterator::op_arrow(&raw const it)).second,
                )),
                make_move_iterator::<MemoryPool_PooledVirtualMemory>(vector_PooledVirtualMemory::end(
                    &raw mut (*raw_hash_set_6dd8_iterator::op_arrow(&raw const it)).second,
                )),
            );
            raw_hash_set_6dd8::container_internal_erase_iterator_ef6f9(&raw mut (*this).local_pools_.base.base, it);
        }
        !vector_PooledVirtualMemory::empty(&raw const (*this).shared_pool_)
    }

    pub unsafe fn internal_ReleaseShared_bf9e0(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_PooledVirtualMemory::__Cr_clear_57f53(&raw mut (*this).shared_pool_);
    }

    pub unsafe fn internal_ReleaseLocal_f7d1c(this: *mut Self) {
        let _page_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        raw_hash_set_6dd8::container_internal_clear_208e4(&raw mut (*this).local_pools_.base.base);
    }

    pub unsafe fn internal_ReleaseLocal_Isolate_ptr_b96fe(this: *mut Self, isolate: *mut Isolate) {
        let _page_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        raw_hash_set_6dd8::container_internal_erase_Isolate_ptr_Isolate_ptr_ref_3338_2cebc(
            &raw mut (*this).local_pools_.base.base,
            &raw const isolate,
        );
    }

    pub unsafe fn internal_ReleaseUpTo_usize_aac8d(
        this: *mut Self,
        release_epoch: usize,
    ) -> MemoryPool_PoolReleaseStats {
        let mut entries_to_free = vector_PooledVirtualMemory::new();
        let _entries_to_free = rt::guard(&raw mut entries_to_free);
        let mut pool_emptied = false;
        let collect_entries = MemoryPool_PoolImpl_ReleaseUpTo_Lambda::<MemoryPool_PooledVirtualMemory> {
            entries_to_free: &raw mut entries_to_free,
            release_epoch,
        };
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            // Release shared pages of isolates that were recently torn down.
            erase_if_21cf(&raw mut (*this).shared_pool_, collect_entries);
            // Release pooled pages of local pools.
            let mut non_empty_local_pools = flat_hash_map_Isolate_ptr_8510::absl_new_62f29();
            let _non_empty_local_pools = rt::guard(&raw mut non_empty_local_pools);
            let mut begin_1 = raw_hash_set_6dd8::begin::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                &raw mut (*this).local_pools_.base.base,
            );
            let end_1 = raw_hash_set_6dd8::end::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                &raw mut (*this).local_pools_.base.base,
            );
            while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
                map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
            >(&raw const begin_1, &raw const end_1)
            {
                let parts = raw_hash_set_6dd8_iterator::container_internal_op_deref_const_d7557(&raw const begin_1);
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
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

    #[inline]
    pub unsafe fn internal_dtor_c242c(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        vector_PooledVirtualMemory::__Cr_dtor_5b19b(&raw mut (*this).shared_pool_);
        flat_hash_map_Isolate_ptr_8510::absl_dtor_7ee50(&raw mut (*this).local_pools_);
    }
}

impl MemoryPool_PoolImpl<PooledPage> {
    pub unsafe fn internal_TearDown_b2952(this: *mut Self) {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set_1bc9::container_internal_erase_mutrtcvoid_mutrtcvoid_ref_3338_b03a9(
            &raw mut (*this).local_pools_.base.base,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        vector_PooledPage::__Cr_clear_d453a(&raw mut (*this).shared_pool_);
    }

    pub unsafe fn PutLocal(this: *mut Self, isolate: *mut Isolate, entry: *mut PooledPage) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_PooledPage::emplace_back_PooledPage(
            raw_hash_map_94c3::op_index_Isolate_ptr_d94a(&raw mut (*this).local_pools_.base, &raw const isolate),
            entry,
        );
    }

    pub unsafe fn internal_Get_Isolate_ptr_7eeab(
        ret: *mut __Cr_optional_695cf<PooledPage, __optional_move_base_PooledPage_0>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set_1bc9::container_internal_find_T_3509_5921d(
            &raw mut (*this).local_pools_.base.base,
            &raw const isolate,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
            map_slot_type<*mut Isolate, vector_PooledPage>,
        >(
            &raw const it,
            &raw_hash_set_1bc9::end::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw mut (*this).local_pools_.base.base,
            ),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector_PooledPage::empty(&raw const (*this).shared_pool_) {
                rt::local!(shared_entry, PooledPage);
                PooledPage::ctor(shared_entry, vector_PooledPage::back(&raw mut (*this).shared_pool_));
                let _shared_entry = rt::guard(shared_entry);
                vector_PooledPage::__Cr_pop_back_fdd4d(&raw mut (*this).shared_pool_);
                __Cr_optional_695cf::<PooledPage, __optional_move_base_PooledPage_0>::ctor_PooledPage_0(
                    ret,
                    shared_entry,
                );
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set_1bc9::begin::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw mut (*this).local_pools_.base.base,
            );
        }
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
            map_slot_type<*mut Isolate, vector_PooledPage>,
        >(
            &raw const it,
            &raw_hash_set_1bc9::end::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw mut (*this).local_pools_.base.base,
            ),
        ) {
            let entries = &raw mut (*raw_hash_set_1bc9_iterator::op_arrow(&raw const it)).second;
            rt::local!(local_entry, PooledPage);
            PooledPage::ctor(local_entry, vector_PooledPage::back(entries));
            let _local_entry = rt::guard(local_entry);
            vector_PooledPage::__Cr_pop_back_fdd4d(entries);
            if vector_PooledPage::empty(entries) {
                raw_hash_set_1bc9::container_internal_erase_iterator_42c65(&raw mut (*this).local_pools_.base.base, it);
            }
            __Cr_optional_695cf::<PooledPage, __optional_move_base_PooledPage_0>::ctor_PooledPage_0(ret, local_entry);
            return;
        }
        *ret = __Cr_optional_695cf::<PooledPage, __optional_move_base_PooledPage_0>::__Cr_new_nullopt_t_77985(nullopt);
    }

    pub unsafe fn internal_MoveLocalToShared_Isolate_ptr_c07de(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = raw_hash_set_1bc9::container_internal_find_T_3509_5921d(
            &raw mut (*this).local_pools_.base.base,
            &raw const isolate,
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
            map_slot_type<*mut Isolate, vector_PooledPage>,
        >(
            &raw const it,
            &raw_hash_set_1bc9::end::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw mut (*this).local_pools_.base.base,
            ),
        ) {
            vector_PooledPage::insert_d739(
                &raw mut (*this).shared_pool_,
                __wrap_iter::<*const PooledPage>::new_T_56(vector_PooledPage::end(&raw mut (*this).shared_pool_)),
                make_move_iterator::<PooledPage>(vector_PooledPage::begin(
                    &raw mut (*raw_hash_set_1bc9_iterator::op_arrow(&raw const it)).second,
                )),
                make_move_iterator::<PooledPage>(vector_PooledPage::end(
                    &raw mut (*raw_hash_set_1bc9_iterator::op_arrow(&raw const it)).second,
                )),
            );
            raw_hash_set_1bc9::container_internal_erase_iterator_42c65(&raw mut (*this).local_pools_.base.base, it);
        }
        !vector_PooledPage::empty(&raw const (*this).shared_pool_)
    }

    pub unsafe fn internal_ReleaseShared_debf5(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_PooledPage::__Cr_clear_d453a(&raw mut (*this).shared_pool_);
    }

    pub unsafe fn internal_ReleaseLocal_701a7(this: *mut Self) {
        let _page_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        raw_hash_set_1bc9::container_internal_clear_76f2d(&raw mut (*this).local_pools_.base.base);
    }

    pub unsafe fn internal_ReleaseLocal_Isolate_ptr_2f115(this: *mut Self, isolate: *mut Isolate) {
        let _page_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        raw_hash_set_1bc9::container_internal_erase_Isolate_ptr_Isolate_ptr_ref_3338_e32a5(
            &raw mut (*this).local_pools_.base.base,
            &raw const isolate,
        );
    }

    pub unsafe fn Size(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut count: usize = 0;
        let mut begin_1 = raw_hash_set_1bc9::begin_const::<map_slot_type<*mut Isolate, vector_PooledPage>>(
            &raw const (*this).local_pools_.base.base,
        );
        let end_1 = raw_hash_set_1bc9::end_const::<map_slot_type<*mut Isolate, vector_PooledPage>>(
            &raw const (*this).local_pools_.base.base,
        );
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
            map_slot_type<*mut Isolate, vector_PooledPage>,
        >(&raw const begin_1, &raw const end_1)
        {
            let entry = raw_hash_set_1bc9_const_iterator::container_internal_op_deref_const_bf147(&raw const begin_1);
            count = count.wrapping_add(vector_PooledPage::size(&raw const (*entry).second));
            raw_hash_set_1bc9_const_iterator::op_inc(&raw mut begin_1);
        }
        count = count.wrapping_add(vector_PooledPage::size(&raw const (*this).shared_pool_));
        count
    }

    pub unsafe fn LocalSize(this: *const Self, isolate: *mut Isolate) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        let it = raw_hash_set_1bc9::find_Isolate_ptr(&raw const (*this).local_pools_.base.base, &raw const isolate);
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
            FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
            map_slot_type<*mut Isolate, vector_PooledPage>,
        >(
            &raw const it,
            &raw_hash_set_1bc9::end_const::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw const (*this).local_pools_.base.base,
            ),
        ) {
            vector_PooledPage::size(&raw const (*raw_hash_set_1bc9_const_iterator::op_arrow(&raw const it)).second)
        } else {
            0
        }
    }

    pub unsafe fn SharedSize(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        vector_PooledPage::size(&raw const (*this).shared_pool_)
    }

    pub unsafe fn internal_ReleaseUpTo_usize_c1127(
        this: *mut Self,
        release_epoch: usize,
    ) -> MemoryPool_PoolReleaseStats {
        let mut entries_to_free = vector_PooledPage::new();
        let _entries_to_free = rt::guard(&raw mut entries_to_free);
        let mut pool_emptied = false;
        let collect_entries = MemoryPool_PoolImpl_ReleaseUpTo_Lambda::<PooledPage> {
            entries_to_free: &raw mut entries_to_free,
            release_epoch,
        };
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            // Release shared pages of isolates that were recently torn down.
            erase_if_PooledPage_78ec(&raw mut (*this).shared_pool_, collect_entries);
            // Release pooled pages of local pools.
            let mut non_empty_local_pools = flat_hash_map_Isolate_ptr_9a48::absl_new_62f29();
            let _non_empty_local_pools = rt::guard(&raw mut non_empty_local_pools);
            let mut begin_1 = raw_hash_set_1bc9::begin::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw mut (*this).local_pools_.base.base,
            );
            let end_1 = raw_hash_set_1bc9::end::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                &raw mut (*this).local_pools_.base.base,
            );
            while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
                map_slot_type<*mut Isolate, vector_PooledPage>,
            >(&raw const begin_1, &raw const end_1)
            {
                let parts = raw_hash_set_1bc9_iterator::container_internal_op_deref_const_d7557(&raw const begin_1);
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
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

    #[inline]
    pub unsafe fn internal_dtor_96c58(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        vector_PooledPage::__Cr_dtor_86f37(&raw mut (*this).shared_pool_);
        flat_hash_map_Isolate_ptr_9a48::absl_dtor_dc4c6(&raw mut (*this).local_pools_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PoolEntry> {
    pub entries_to_free: *mut __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>,
    pub release_epoch: usize,
}

impl MemoryPool_PoolImpl_ReleaseUpTo_Lambda<MemoryPool_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn call_PooledVirtualMemory_ref(this: *const Self, entry: *mut MemoryPool_PooledVirtualMemory) -> bool {
        if MemoryPool_PooledVirtualMemory::epoch(entry) <= (*this).release_epoch {
            vector_PooledVirtualMemory::push_back_PooledVirtualMemory_ref((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PooledPage> {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut PooledPage) -> bool {
        if PooledPage::epoch(entry) <= (*this).release_epoch {
            vector_PooledPage::push_back_PooledPage_ref((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}

impl MemoryPool_LargePagePoolImpl {
    pub unsafe fn Add(this: *mut Self, pages: *mut vector_LargePage_ptr, epoch: usize) -> bool {
        let mut added_to_pool = false;
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let max_total_size = (*this).config_.max_large_page_pool_size.wrapping_mul(MB as usize);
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
            });
        }
        *(*this).added_to_pool = true;
        true
    }
}

impl MemoryPool_LargePagePoolImpl {
    pub unsafe fn Remove(
        this: *mut Self,
        isolate: *mut Isolate,
        chunk_size: usize,
    ) -> __Cr_optional_15d95<PooledPage_Result_> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut selected = vector_PooledPage::end(&raw mut (*this).pages_);
        // Best-fit: Select smallest large page large with a size of at least
        // |chunk_size|. In case the page is larger than necessary, the next full GC
        // will trim down its size.
        let mut it = vector_PooledPage::begin(&raw mut (*this).pages_);
        while !__Cr_op_eq_T_T_bc68b::<PooledPage>(it, vector_PooledPage::end(&raw mut (*this).pages_)) {
            'next: {
                let page_size = PooledPage::size(it.op_arrow());
                if page_size < chunk_size {
                    break 'next;
                }
                if __Cr_op_eq_T_T_bc68b::<PooledPage>(selected, vector_PooledPage::end(&raw mut (*this).pages_))
                    || page_size < PooledPage::size(selected.op_arrow())
                {
                    selected = it;
                }
            }
            __wrap_iter::<*mut PooledPage>::__Cr_op_post_inc_i32_623ed(&raw mut it, 0);
        }
        if __Cr_op_eq_T_T_bc68b::<PooledPage>(selected, vector_PooledPage::end(&raw mut (*this).pages_)) {
            return __Cr_optional_15d95::<PooledPage_Result_>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        rt::local!(result, PooledPage);
        PooledPage::ctor(result, selected.op_deref());
        let _result = rt::guard(result);
        (*this).total_size_ = (*this).total_size_.wrapping_sub(PooledPage::size(result));
        vector_PooledPage::erase___wrap_iter_const_PooledPage_ptr(
            &raw mut (*this).pages_,
            __wrap_iter::<*const PooledPage>::new_T_56(selected),
        );
        __Cr_optional_15d95::<PooledPage_Result_>::__Cr_new_T_389_566ab(&mut PooledPage::ToResult(result))
    }

    pub unsafe fn ReleaseAll(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_PooledPage::__Cr_clear_d453a(&raw mut (*this).pages_);
        (*this).total_size_ = 0;
    }

    pub unsafe fn ReleaseUpTo(this: *mut Self, release_epoch: usize) -> MemoryPool_PoolReleaseStats {
        let mut entries_to_free = vector_PooledPage::new();
        let _entries_to_free = rt::guard(&raw mut entries_to_free);
        let mut pool_emptied = false;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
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
            vector_PooledPage::push_back_PooledPage_ref((*this).entries_to_free, entry);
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
    /// Creates a pooled page with current epoch.
    pub unsafe fn CreatePooledPage(ret: *mut PooledPage, this: *mut Self, metadata: *mut NormalPage) {
        PooledPage::Create_NormalPage_ptr(
            ret,
            metadata,
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).current_epoch_.base.base,
                memory_order_relaxed,
            ),
        );
    }

    pub unsafe fn ctor(this: *mut Self, isolate_group: *mut IsolateGroup, config: MemoryPool_Config) {
        (*this).isolate_group_ = isolate_group;
        (*this).config_ = config;
        (*this).task_disabled_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        MemoryPool_PoolImpl::<PooledPage>::ctor(&raw mut (*this).page_pool_, config);
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::ctor(&raw mut (*this).zone_pool_, config);
        MemoryPool_LargePagePoolImpl::ctor(&raw mut (*this).large_pool_, config);
        (*this).current_epoch_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).posted_time_ = __Cr_atomic_d82f7::<TimeTicks, __atomic_base_TimeTicks_0>::__Cr_new_2005f();
        (*this).cancellable_task_manager_ = make_unique_CancelableTaskManager_0();
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CancelableTaskManager::__Cr_dtor_e45e4(&raw mut (*this).cancellable_task_manager_);
        MemoryPool_LargePagePoolImpl::dtor(&raw mut (*this).large_pool_);
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_dtor_c242c(&raw mut (*this).zone_pool_);
        MemoryPool_PoolImpl::<PooledPage>::internal_dtor_96c58(&raw mut (*this).page_pool_);
    }

    /// Used to release the local page pool for this isolate on isolate teardown.
    /// If a task can be scheduled on another isolate, freeing of pooled pages will
    /// be delayed to give other isolates the chance to make use of its pooled
    /// pages. If this is not possible pages will be freed immediately.
    pub unsafe fn ReleaseOnTearDown(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).config_.share_memory_on_teardown {
            Self::ReleaseImmediately(this, isolate);
            return;
        }
        MemoryPool_PoolImpl::<PooledPage>::internal_MoveLocalToShared_Isolate_ptr_c07de(
            &raw mut (*this).page_pool_,
            isolate,
        );
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_MoveLocalToShared_Isolate_ptr_e5794(
            &raw mut (*this).zone_pool_,
            isolate,
        );
        MemoryPool_LargePagePoolImpl::ReleaseAll(&raw mut (*this).large_pool_);
    }

    pub unsafe fn ReleaseImmediately(this: *mut Self, isolate: *mut Isolate) {
        MemoryPool_PoolImpl::<PooledPage>::internal_ReleaseLocal_Isolate_ptr_2f115(
            &raw mut (*this).page_pool_,
            isolate,
        );
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_ReleaseLocal_Isolate_ptr_b96fe(
            &raw mut (*this).zone_pool_,
            isolate,
        );
        MemoryPool_LargePagePoolImpl::ReleaseAll(&raw mut (*this).large_pool_);
    }

    /// Releases all the pooled pages immediately.
    pub unsafe fn ReleaseAllImmediately(this: *mut Self) {
        MemoryPool_PoolImpl::<PooledPage>::internal_ReleaseLocal_701a7(&raw mut (*this).page_pool_);
        MemoryPool_PoolImpl::<PooledPage>::internal_ReleaseShared_debf5(&raw mut (*this).page_pool_);
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_ReleaseLocal_f7d1c(&raw mut (*this).zone_pool_);
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_ReleaseShared_bf9e0(
            &raw mut (*this).zone_pool_,
        );
        MemoryPool_LargePagePoolImpl::ReleaseAll(&raw mut (*this).large_pool_);
    }

    /// Tear down this page pool. Frees all pooled pages immediately.
    pub unsafe fn TearDown(this: *mut Self) {
        // Cancel all the scheduled releasing tasks first.
        CancelableTaskManager::CancelAndWait((*this).cancellable_task_manager_.op_arrow());
        MemoryPool_PoolImpl::<PooledPage>::internal_TearDown_b2952(&raw mut (*this).page_pool_);
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_TearDown_dfc79(&raw mut (*this).zone_pool_);
        MemoryPool_LargePagePoolImpl::TearDown(&raw mut (*this).large_pool_);
    }

    /// Released shared pool pages at least as old as `release_epoch`. Returns the
    /// number of freed pages.
    pub unsafe fn ReleaseUpTo(this: *mut Self, release_epoch: usize) -> MemoryPool_ReleaseStats {
        let MemoryPool_PoolReleaseStats { removed_entries: pages_removed, pool_emptied: normal_pools_empty } =
            MemoryPool_PoolImpl::<PooledPage>::internal_ReleaseUpTo_usize_c1127(
                &raw mut (*this).page_pool_,
                release_epoch,
            );
        let MemoryPool_PoolReleaseStats { removed_entries: large_pages_removed, pool_emptied: large_pool_empty } =
            MemoryPool_LargePagePoolImpl::ReleaseUpTo(&raw mut (*this).large_pool_, release_epoch);
        let MemoryPool_PoolReleaseStats { removed_entries: zone_reservations_removed, pool_emptied: zone_pool_empty } =
            MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_ReleaseUpTo_usize_aac8d(
                &raw mut (*this).zone_pool_,
                release_epoch,
            );
        MemoryPool_ReleaseStats {
            pages_removed,
            large_pages_removed,
            zone_reservations_removed,
            pool_emptied: normal_pools_empty && large_pool_empty && zone_pool_empty,
        }
    }

    /// Returns the number of pages in the local pool for the given isolate.
    pub unsafe fn GetCount(this: *const Self, isolate: *mut Isolate) -> usize {
        MemoryPool_PoolImpl::<PooledPage>::LocalSize(&raw const (*this).page_pool_, isolate)
    }

    /// Returns the number of pages in the shared pool.
    pub unsafe fn GetSharedCount(this: *const Self) -> usize {
        MemoryPool_PoolImpl::<PooledPage>::SharedSize(&raw const (*this).page_pool_)
    }

    /// Returns the number of pages cached in all local pools and the shared pool.
    pub unsafe fn GetTotalCount(this: *const Self) -> usize {
        MemoryPool_PoolImpl::<PooledPage>::Size(&raw const (*this).page_pool_)
    }

    /// Adds page to the pool.
    pub unsafe fn Add(this: *mut Self, isolate: *mut Isolate, page: *mut MutablePage) {
        {
            rt::temp!(t_1, PooledPage);
            PooledPage::Create_NormalPage_ptr(
                t_1.p(),
                page as *mut NormalPage,
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).current_epoch_.base.base,
                    memory_order_relaxed,
                ),
            );
            MemoryPool_PoolImpl::<PooledPage>::PutLocal(&raw mut (*this).page_pool_, isolate, t_1.live());
        }
        Self::PostDelayedReleaseTaskIfNeeded(this, isolate);
    }

    /// Tries to get page from the pool. Order of priority for pools:
    /// 1. Local pool for the isolate.
    /// 2. Shared pool.
    /// 3. Steal from another isolate.
    pub unsafe fn Remove(this: *mut Self, isolate: *mut Isolate) -> __Cr_optional_15d95<PooledPage_Result_> {
        let mut result = rt::room!(__Cr_optional_695cf<PooledPage, __optional_move_base_PooledPage_0>);
        MemoryPool_PoolImpl::<PooledPage>::internal_Get_Isolate_ptr_7eeab(
            &raw mut result,
            &raw mut (*this).page_pool_,
            isolate,
        );
        let _result = rt::guard(&raw mut result);
        if !__Cr_optional_695cf::<PooledPage, __optional_move_base_PooledPage_0>::__Cr_to_bool_const_a5a8d(
            &raw const result,
        ) {
            return __Cr_optional_15d95::<PooledPage_Result_>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<PooledPage_Result_>::__Cr_new_T_389_566ab(&mut PooledPage::ToResult(
            __Cr_optional_695cf::<PooledPage, __optional_move_base_PooledPage_0>::__Cr_op_arrow_85e75(&raw mut result),
        ))
    }

    pub unsafe fn AddLarge(this: *mut Self, isolate: *mut Isolate, pages: *mut vector_LargePage_ptr) {
        MemoryPool_LargePagePoolImpl::Add(
            &raw mut (*this).large_pool_,
            pages,
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).current_epoch_.base.base,
                memory_order_relaxed,
            ),
        );
        Self::PostDelayedReleaseTaskIfNeeded(this, isolate);
    }

    /// Tries to get a large page from the pool with at least `chunk_size` usable
    /// bytes.
    pub unsafe fn RemoveLarge(
        this: *mut Self,
        isolate: *mut Isolate,
        chunk_size: usize,
    ) -> __Cr_optional_15d95<PooledPage_Result_> {
        MemoryPool_LargePagePoolImpl::Remove(&raw mut (*this).large_pool_, isolate, chunk_size)
    }

    /// Adds a zone reservation to the pool. A zone reservation doesn't need to
    /// be necessarily associated with an `isolate` (i.e. `isolate` may be
    /// nullptr).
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
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).current_epoch_.base.base,
                    memory_order_relaxed,
                ),
            );
            MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::PutLocal_PooledVirtualMemory(
                &raw mut (*this).zone_pool_,
                isolate,
                t_1.live(),
            );
        }
        Self::PostDelayedReleaseTaskIfNeeded(this, isolate);
    }

    /// Tries to get a zone reservation from the pool. See Remove() for details.
    /// A zone reservation doesn't need to be necessarily associated with an
    /// `isolate` (i.e. `isolate` may be nullptr).
    pub unsafe fn RemoveZoneReservation(
        ret: *mut __Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) {
        let mut result =
            rt::room!(__Cr_optional_695cf<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>);
        MemoryPool_PoolImpl::<MemoryPool_PooledVirtualMemory>::internal_Get_Isolate_ptr_83049(
            &raw mut result,
            &raw mut (*this).zone_pool_,
            isolate,
        );
        let _result = rt::guard(&raw mut result);
        if __Cr_optional_695cf::<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>::__Cr_to_bool_const_a5a8d(&raw const result) {
            __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::ctor_VirtualMemory_0(ret, MemoryPool_PooledVirtualMemory::virtual_memory(__Cr_optional_695cf::<MemoryPool_PooledVirtualMemory, __optional_move_base_PooledVirtualMemory_0>::__Cr_op_arrow_85e75(&raw mut result)));
        } else {
            *ret = __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_new_nullopt_t_77985(nullopt);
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
        offset_to_top: -(offset_of!(MemoryPool_ReleasePooledChunksTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                MemoryPool_ReleasePooledChunksTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(MemoryPool_ReleasePooledChunksTask, base.base_Task))
                        as *mut MemoryPool_ReleasePooledChunksTask,
                )
            },
            delete: |p0| unsafe {
                MemoryPool_ReleasePooledChunksTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(MemoryPool_ReleasePooledChunksTask, base.base_Task))
                        as *mut MemoryPool_ReleasePooledChunksTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MemoryPool_ReleasePooledChunksTask, base.base_Task))
                        as *mut rt::c_void,
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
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
        let release_epoch = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).current_epoch_.base,
            1,
            memory_order_relaxed,
        );
        let mut task = make_unique_ReleasePooledChunksTask_0((*this).config_, isolate, this, release_epoch);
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
        if pool_timeout == 0
            || <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).task_disabled_.base,
                memory_order_seq_cst,
            )
        {
            return;
        }
        let delta =
            TimeDelta::FromSeconds(pool_timeout as isize).op_add(MemoryPool_PostDelayedReleaseTaskIfNeeded_kTimeSlack);
        let now = TimeTicks::Now();
        let deadline = __atomic_base_TimeTicks_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).posted_time_.base,
            memory_order_relaxed,
        )
        .base
        .time_internal_op_add_TimeDelta_const_e8bf3(delta);
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
            now.base.op_cmp(deadline.base),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            Self::PostDelayedReleaseTask(this, isolate, TimeDelta::new());
        }
    }
}

/// Allow some seconds slack if the task was not executed. This could happen if
/// the worker thread on which the task was scheduled has died.
pub const MemoryPool_PostDelayedReleaseTaskIfNeeded_kTimeSlack: TimeDelta = TimeDelta { delta_: 4000000 };

impl MemoryPool {
    pub unsafe fn CancelAndWaitForTaskToFinishForTesting(this: *mut Self) {
        CancelableTaskManager::CancelAndWait((*this).cancellable_task_manager_.op_arrow());
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).task_disabled_.base, true, memory_order_seq_cst);
    }

    pub unsafe fn ReenableTaskForTesting(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).task_disabled_.base, false, memory_order_seq_cst);
    }
}

/// PooledPage converts a metadata object into a pooled entry. The metadata entry
/// should be considered invalid after invoking `Create()`. PooledPage takes over
/// memory reservations from the MemoryChunk and the metadata objects.
///
/// The purpose of PooledPage is making explicit where destructors are called and
/// memory is freed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PooledPage {
    pub uninitialized_metadata_: *mut rt::c_void,
    /// The reservation that was previously used by MemoryChunk.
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

/// Pool that keeps memory cached until explicitly flushed. The pool assumes that
/// memory can be freely reused and globally shared. E.g., pages entering the
/// pool can immediately be reused by some other Isolate.
///
/// Currently used for pages and zone reservations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPool {
    pub isolate_group_: *mut IsolateGroup,
    pub config_: MemoryPool_Config,
    pub task_disabled_: __Cr_atomic_d82f7<bool>,
    pub page_pool_: MemoryPool_PoolImpl<PooledPage>,
    pub zone_pool_: MemoryPool_PoolImpl<MemoryPool_PooledVirtualMemory>,
    pub large_pool_: MemoryPool_LargePagePoolImpl,
    pub current_epoch_: atomic_usize,
    pub posted_time_: __Cr_atomic_d82f7<TimeTicks, __atomic_base_TimeTicks_0>,
    pub cancellable_task_manager_: unique_ptr_CancelableTaskManager,
}

/// Config struct used to initialize MemoryPool. We save the flags in it and
/// don't use v8_flags directly to avoid races (especially for tests using
/// FlagScope).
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
pub struct MemoryPool_PoolImpl<PoolEntry> {
    pub config_: MemoryPool_Config,
    pub local_pools_: flat_hash_map<
        *mut Isolate,
        __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>,
        HashEq_Hash<*mut Isolate>,
        HashEq_Eq<*mut Isolate>,
        allocator<pair<*mut Isolate, __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>>>,
        container_internal_raw_hash_map_b3e01<
            FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>>,
        >,
    >,
    pub shared_pool_: __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>,
    pub mutex_: Mutex,
}

impl<PoolEntry: Copy> MemoryPool_PoolImpl<PoolEntry> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, config: MemoryPool_Config) {
        (*this).config_ = config;
        (*this).local_pools_ = flat_hash_map::<
            *mut Isolate,
            __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>,
            HashEq_Hash<*mut Isolate>,
            HashEq_Eq<*mut Isolate>,
            allocator<pair<*mut Isolate, __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>>>,
            container_internal_raw_hash_map_b3e01<
                FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<PoolEntry, allocator<PoolEntry>>>,
            >,
        >::absl_new_62f29();
        (*this).shared_pool_ = __Cr_vector_a38e9::<PoolEntry, allocator<PoolEntry>>::new();
        Mutex::ctor(&raw mut (*this).mutex_);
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
        vector_PooledPage::__Cr_dtor_86f37(&raw mut (*this).pages_);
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
