// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc

use crate::lib::memory::allocator;
use crate::lib::utility::PairIsolatePtrPooledPage;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::memory_pool::{PoolImpl, PooledPage, ReleaseUpToClosure};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypePooledPage;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator,
};

impl PoolImpl<PooledPage> {
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let mut count: usize = 0;
        let mut begin = raw_hash_set_2::begin::<MapSlotTypePooledPage>(&raw const (*this).local_pools.base.base);
        let end = raw_hash_set_2::end::<MapSlotTypePooledPage>(&raw const (*this).local_pools.base.base);
        while ne_const_iterator(&raw const begin, &raw const end) {
            let entry = raw_hash_set_const_iterator::deref_2::<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>(
                &raw const begin,
            );
            count = count.wrapping_add(vector::size(&raw const (*entry).second));
            raw_hash_set_const_iterator::inc(&raw mut begin);
        }
        count = count.wrapping_add(vector::size(&raw const (*this).shared_pool));
        count
    }

    pub unsafe fn local_size(this: *const Self, isolate: *mut Isolate) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let it = raw_hash_set_2::find::<
            _,
            MapSlotTypePooledPage,
            *mut Isolate,
            PairIsolatePtrPooledPage,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw const (*this).local_pools.base.base, &raw const isolate);
        if ne_const_iterator(
            &raw const it,
            &raw_hash_set_2::end::<MapSlotTypePooledPage>(&raw const (*this).local_pools.base.base),
        ) {
            vector::size(
                &raw const (*raw_hash_set_const_iterator::arrow::<
                    *mut Isolate,
                    vector<PooledPage, allocator<PooledPage>>,
                >(&raw const it))
                .second,
            )
        } else {
            0
        }
    }

    pub unsafe fn shared_size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        vector::size(&raw const (*this).shared_pool)
    }
}

impl ReleaseUpToClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut PooledPage) -> bool {
        if PooledPage::epoch(entry) <= (*this).release_epoch {
            (*(*this).this_).total_size = (*(*this).this_).total_size.wrapping_sub(PooledPage::size(entry));
            vector::push_back_move_2((*this).entries_to_free, entry);
            return true;
        }
        false
    }
}
