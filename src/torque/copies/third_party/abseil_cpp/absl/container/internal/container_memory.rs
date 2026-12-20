// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/container_memory.h

use crate::lib::functional::equal_to;
use crate::lib::set::SetItem;
use crate::lib::utility::pair;
use crate::src::base::hashing::{HashUsizeSymbol, hash};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementItem, HashElementItem, HashElementUsizePairHash, HashKeyItem, HashKeyUsizePair,
};

impl HashElementUsizePairHash {
    #[inline]
    pub unsafe fn call_usize_pair_usize_pair(
        this: *const Self,
        key: *const pair<usize, *mut Symbol>,
        p2: *const pair<usize, *mut Symbol>,
        p3: *mut SetItem,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashUsizeSymbol { _empty: 0, _of: std::marker::PhantomData }.call_usize(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_usize_pair_usize_pair_hash(this: *const Self, key: *const pair<usize, *mut Symbol>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashUsizeSymbol { _empty: 0, _of: std::marker::PhantomData }.call_usize(key) ^ (*this).seed
    }
}

impl HashElementItem {
    #[inline]
    pub unsafe fn call_item_item_ref(this: *const Self, key: *const Item, p2: *mut Item) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Item> { _empty: 0, _of: std::marker::PhantomData }.call_4(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_item_item_hash(this: *const Self, key: *const Item) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Item> { _empty: 0, _of: std::marker::PhantomData }.call_4(key) ^ (*this).seed
    }
}

impl HashKeyUsizePair {
    #[inline]
    pub unsafe fn call_usize_pair_hash(this: *const Self, seed: usize) -> usize {
        HashElementUsizePairHash::call_usize_pair_usize_pair_hash(
            &HashElementUsizePairHash::new_2(HashUsizeSymbol { _empty: 0, _of: std::marker::PhantomData }, seed),
            &raw const (*this).key,
        )
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_pair_hash(data as *const Self, seed)
    }
}

impl HashKeyItem {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize {
        Self::call_usize_3(data as *const Self, seed)
    }
}

impl EqualElementItem {
    #[inline]
    pub unsafe fn call_item(this: *const Self, lhs: *const Item, p2: *mut Item) -> bool {
        return equal_to::<Item> { _empty: 0, _of: std::marker::PhantomData }.call_7(lhs, (*this).rhs);
    }
}

/// Type erased function to apply `Fn` to data inside of the `*slot_ptr`.
/// The data is expected to have type `T`.
pub unsafe fn type_erased_deref_and_apply_to_slot_fn_usize(
    fn_: *const rt::c_void,
    slot_ptr: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashUsizeSymbol;
    // We use memcpy to avoid a strict-aliasing violation when this is called from
    // NodeHashMapPolicy::get_hash_slot_fn(). In that case, slot_ptr has type
    // `std::pair<const T, mapped_type>**`, which is not safe to dereference as
    // `const T**`. Note that it is safe to dereference `slot` afterwards because
    // `IsLayoutCompatible` guarantees that `std::pair<const T, mapped_type>` is
    // standard-layout.
    let slot: *const pair<usize, *mut Symbol> = (slot_ptr as *const *const pair<usize, *mut Symbol>).read_unaligned();
    HashElementUsizePairHash::call_usize_pair_usize_pair_hash(&HashElementUsizePairHash::new_2(*f, seed), slot)
}

pub unsafe fn type_erased_deref_and_apply_to_slot_fn_item(
    fn_: *const rt::c_void,
    slot_ptr: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const hash<Item>;
    // We use memcpy to avoid a strict-aliasing violation when this is called from
    // NodeHashMapPolicy::get_hash_slot_fn(). In that case, slot_ptr has type
    // `std::pair<const T, mapped_type>**`, which is not safe to dereference as
    // `const T**`. Note that it is safe to dereference `slot` afterwards because
    // `IsLayoutCompatible` guarantees that `std::pair<const T, mapped_type>` is
    // standard-layout.
    let slot: *const Item = (slot_ptr as *const *const Item).read_unaligned();
    HashElementItem::call_item_item_hash(&HashElementItem::new_2(*f, seed), slot)
}
