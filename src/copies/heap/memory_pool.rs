// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc

use crate::lib::memory::allocator;
use crate::lib::utility::swap_mut_4;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::copies::lib::vector::{erase_if_pooled_page, erase_if_pooled_virtual_memory};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::memory_pool::{PoolImpl, PoolReleaseStats, PooledPage, PooledVirtualMemory, ReleaseUpToClosure};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyPooledPage, FlatHashMapPolicyPooledVirtualMemory, FlatHashMapPooledPage,
    FlatHashMapPooledVirtualMemory,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypePooledPage, MapSlotTypePooledVirtualMemory,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne, ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator, raw_hash_set_iterator,
};

impl PoolImpl<PooledPage> {
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let mut count: usize = 0;
        let mut begin = raw_hash_set_2::<FlatHashMapPolicyPooledPage>::begin::<MapSlotTypePooledPage>(
            &raw const (*this).local_pools.base.base,
        );
        let end = raw_hash_set_2::<FlatHashMapPolicyPooledPage>::end::<MapSlotTypePooledPage>(
            &raw const (*this).local_pools.base.base,
        );
        while ne_const_iterator::<raw_hash_set_iterator<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>>(
            &raw const begin,
            &raw const end,
        ) {
            let entry = raw_hash_set_const_iterator::<
                raw_hash_set_iterator<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>,
            >::deref_2::<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>(
                &raw const begin
            );
            count = count.wrapping_add(vector::<PooledPage, allocator<PooledPage>>::size(&raw const (*entry).second));
            raw_hash_set_const_iterator::<raw_hash_set_iterator<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>>::inc(&raw mut begin);
        }
        count = count.wrapping_add(vector::<PooledPage, allocator<PooledPage>>::size(&raw const (*this).shared_pool));
        count
    }

    pub unsafe fn local_size(this: *const Self, isolate: *mut Isolate) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let it = raw_hash_set_2::<FlatHashMapPolicyPooledPage>::find::<
            *mut Isolate,
            MapSlotTypePooledPage,
            (),
            (),
            HashEqHash<*mut Isolate>,
        >(&raw const (*this).local_pools.base.base, &raw const isolate);
        if ne_const_iterator::<raw_hash_set_iterator<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>>(
            &raw const it,
            &raw_hash_set_2::<FlatHashMapPolicyPooledPage>::end::<MapSlotTypePooledPage>(
                &raw const (*this).local_pools.base.base,
            ),
        ) {
            vector::<PooledPage, allocator<PooledPage>>::size(
                &raw const (*raw_hash_set_const_iterator::<
                    raw_hash_set_iterator<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>,
                >::arrow::<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>(
                    &raw const it
                ))
                .second,
            )
        } else {
            0
        }
    }

    pub unsafe fn shared_size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        vector::<PooledPage, allocator<PooledPage>>::size(&raw const (*this).shared_pool)
    }

    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(vector<PooledPage, allocator<PooledPage>>, entries_to_free = vector::<PooledPage, allocator<PooledPage>>::new());
        let mut pool_emptied = false;
        let collect_entries = {
            let entries_to_free = &raw mut entries_to_free;
            move |entry: *mut PooledPage| -> bool {
                if PooledPage::epoch(entry) <= release_epoch {
                    vector::<PooledPage, allocator<PooledPage>>::push_back_move_2(entries_to_free, entry);
                    return true;
                }
                false
            }
        };
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            // Release shared pages of isolates that were recently torn down.
            erase_if_pooled_page(&raw mut (*this).shared_pool, collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(FlatHashMapPooledPage, non_empty_local_pools = FlatHashMapPooledPage::new());
            let mut begin = raw_hash_set_2::<FlatHashMapPolicyPooledPage>::begin_mut::<MapSlotTypePooledPage>(
                &raw mut (*this).local_pools.base.base,
            );
            let end = raw_hash_set_2::<FlatHashMapPolicyPooledPage>::end_mut::<MapSlotTypePooledPage>(
                &raw mut (*this).local_pools.base.base,
            );
            while ne::<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>(&raw const begin, &raw const end) {
                let parts = raw_hash_set_iterator::<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>::deref(
                    &raw const begin,
                );
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
                erase_if_pooled_page(entries, collect_entries);
                if !vector::<PooledPage, allocator<PooledPage>>::empty(entries) {
                    raw_hash_set_2::<FlatHashMapPolicyPooledPage>::emplace::<
                        *const *mut Isolate,
                        vector<PooledPage, allocator<PooledPage>>,
                        *const *mut Isolate,
                        vector<PooledPage, allocator<PooledPage>>,
                        (),
                    >(&raw mut non_empty_local_pools.base.base, isolate, entries);
                }
                raw_hash_set_iterator::<FlatHashMapPolicyPooledPage, MapSlotTypePooledPage>::inc(&raw mut begin);
            }
            swap_mut_4::<
                FlatHashMapPooledPage,
                MapSlotTypePooledPage,
                false,
                HashEqHash<*mut Isolate>,
                HashEqEq<*mut Isolate>,
            >(&raw mut (*this).local_pools, &raw mut non_empty_local_pools);
            if raw_hash_set_2::<FlatHashMapPolicyPooledPage>::empty(&raw const (*this).local_pools.base.base)
                && vector::<PooledPage, allocator<PooledPage>>::empty(&raw const (*this).shared_pool)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats {
            removed_entries: vector::<PooledPage, allocator<PooledPage>>::size(&raw const entries_to_free),
            pool_emptied,
        }
    }
}

impl PoolImpl<PooledVirtualMemory> {
    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats {
        rt::scoped!(vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>, entries_to_free = vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::new());
        let mut pool_emptied = false;
        let collect_entries = {
            let entries_to_free = &raw mut entries_to_free;
            move |entry: *mut PooledVirtualMemory| -> bool {
                if PooledVirtualMemory::epoch(entry) <= release_epoch {
                    vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::push_back_move_2(
                        entries_to_free,
                        entry,
                    );
                    return true;
                }
                false
            }
        };
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            // Release shared pages of isolates that were recently torn down.
            erase_if_pooled_virtual_memory(&raw mut (*this).shared_pool, collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(FlatHashMapPooledVirtualMemory, non_empty_local_pools = FlatHashMapPooledVirtualMemory::new());
            let mut begin = raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::begin_mut::<
                MapSlotTypePooledVirtualMemory,
            >(&raw mut (*this).local_pools.base.base);
            let end = raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::end_mut::<MapSlotTypePooledVirtualMemory>(
                &raw mut (*this).local_pools.base.base,
            );
            while ne::<FlatHashMapPolicyPooledVirtualMemory, MapSlotTypePooledVirtualMemory>(
                &raw const begin,
                &raw const end,
            ) {
                let parts = raw_hash_set_iterator::<FlatHashMapPolicyPooledVirtualMemory, MapSlotTypePooledVirtualMemory>::deref(&raw const begin);
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
                erase_if_pooled_virtual_memory(entries, collect_entries);
                if !vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::empty(entries) {
                    raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::emplace::<
                        *const *mut Isolate,
                        vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
                        *const *mut Isolate,
                        vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
                        (),
                    >(&raw mut non_empty_local_pools.base.base, isolate, entries);
                }
                raw_hash_set_iterator::<FlatHashMapPolicyPooledVirtualMemory, MapSlotTypePooledVirtualMemory>::inc(
                    &raw mut begin,
                );
            }
            swap_mut_4::<
                FlatHashMapPooledVirtualMemory,
                MapSlotTypePooledVirtualMemory,
                false,
                HashEqHash<*mut Isolate>,
                HashEqEq<*mut Isolate>,
            >(&raw mut (*this).local_pools, &raw mut non_empty_local_pools);
            if raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::empty(&raw const (*this).local_pools.base.base)
                && vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::empty(&raw const (*this).shared_pool)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats {
            removed_entries: vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::size(
                &raw const entries_to_free,
            ),
            pool_emptied,
        }
    }
}

impl ReleaseUpToClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut PooledPage) -> bool {
        if PooledPage::epoch(entry) <= (*this).release_epoch {
            (*(*this).this_).total_size = (*(*this).this_).total_size.wrapping_sub(PooledPage::size(entry));
            vector::<PooledPage, allocator<PooledPage>>::push_back_move_2((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}
