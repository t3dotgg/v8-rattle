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

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, equal_to_pair_usize_Symbol_ptr};
use crate::lib::__utility::pair::{pair, pair_61bd};
use crate::lib::set::set_const_Item_ptr;
use crate::src::base::hashing::{hash, hash_pair_usize_Symbol_ptr};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_9964, EqualElement_Item_equal_to_Item, HashElement_hash_Item_0_8,
    HashElement_hash_pair_usize_Symbol_ptr_0_8, HashKey_b7f8, HashKey_hash_Item_Item_0_8, PairConstFirst,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
};

/// A helper function for implementing apply() in map policies.
pub unsafe fn DecomposePair_bc10(f: *mut EqualElement_9964, p: *mut pair_61bd) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_9964::call_d3ff(
        f,
        *PairConstFirst::<pair<usize, *mut Symbol>, set_const_Item_ptr>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_2599(f: *mut HashElement_hash_pair_usize_Symbol_ptr_0_8, p: *mut pair_61bd) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_hash_pair_usize_Symbol_ptr_0_8::call_979c(
        f,
        PairConstFirst::<pair<usize, *mut Symbol>, set_const_Item_ptr>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn DecomposeValue_1f2d(f: *mut EqualElement_Item_equal_to_Item, arg: *mut Item) -> bool {
    let key = arg as *const Item;
    EqualElement_Item_equal_to_Item::call_Item_Item_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_d311(f: *mut HashElement_hash_Item_0_8, arg: *mut Item) -> usize {
    let key = arg as *const Item;
    HashElement_hash_Item_0_8::call_Item_Item_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_const_Item(
    f: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
    arg: *const Item,
) -> pair<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool> {
    let key = arg;
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable::call_Item_const_Item(f, key, arg)
}

impl HashElement_hash_pair_usize_Symbol_ptr_0_8 {
    #[inline]
    pub unsafe fn call_979c(
        this: *const Self,
        key: *const pair<usize, *mut Symbol>,
        p2: *const pair<usize, *mut Symbol>,
        p3: *mut set_const_Item_ptr,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash_pair_usize_Symbol_ptr { _empty: 0, _of: std::marker::PhantomData }.call_pair_usize_Symbol_ptr_ref(key)
            ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_pair_usize_Symbol_ptr(this: *const Self, key: *const pair<usize, *mut Symbol>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash_pair_usize_Symbol_ptr { _empty: 0, _of: std::marker::PhantomData }.call_pair_usize_Symbol_ptr_ref(key)
            ^ (*this).seed
    }
}

impl HashElement_hash_Item_0_8 {
    #[inline]
    pub unsafe fn call_Item_Item_ref(this: *const Self, key: *const Item, p2: *mut Item) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Item> { _empty: 0, _of: std::marker::PhantomData }.call_Item_ref(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_Item(this: *const Self, key: *const Item) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Item> { _empty: 0, _of: std::marker::PhantomData }.call_Item_ref(key) ^ (*this).seed
    }
}

impl HashKey_b7f8 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_2b737(this: *const Self, seed: usize) -> usize {
        HashElement_hash_pair_usize_Symbol_ptr_0_8::call_pair_usize_Symbol_ptr(
            &HashElement_hash_pair_usize_Symbol_ptr_0_8::container_internal_new_T_usize_42673(
                hash_pair_usize_Symbol_ptr { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            &raw const (*this).key,
        )
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_33106(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_2b737(data as *const Self, seed)
    }
}

impl HashKey_hash_Item_Item_0_8 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_841ea(this: *const Self, seed: usize) -> usize {
        HashElement_hash_Item_0_8::call_Item(
            &HashElement_hash_Item_0_8::container_internal_new_T_usize_42673(
                hash::<Item> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_fbf33(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_841ea(data as *const Self, seed)
    }
}

impl EqualElement_9964 {
    #[inline]
    pub unsafe fn call_d3ff(
        this: *const Self,
        lhs: pair<usize, *mut Symbol>,
        p2: *const pair<usize, *mut Symbol>,
        p3: *mut set_const_Item_ptr,
    ) -> bool {
        equal_to_pair_usize_Symbol_ptr { _empty: 0, _of: std::marker::PhantomData }
            .call_pair_usize_Symbol_ptr_ref(lhs, (*this).rhs)
    }
}

impl EqualElement_Item_equal_to_Item {
    #[inline]
    pub unsafe fn call_Item_Item_ref(this: *const Self, lhs: *const Item, p2: *mut Item) -> bool {
        __Cr_equal_to_7c429::<Item> { _empty: 0, _of: std::marker::PhantomData }.call_Item_ref(lhs, (*this).rhs)
    }
}

/// Type erased function to apply `Fn` to data inside of the `*slot_ptr`.
/// The data is expected to have type `T`.
pub unsafe fn TypeErasedDerefAndApplyToSlotFn_b879(
    fn_: *const rt::c_void,
    slot_ptr: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const hash_pair_usize_Symbol_ptr;
    // We use memcpy to avoid a strict-aliasing violation when this is called from
    // NodeHashMapPolicy::get_hash_slot_fn(). In that case, slot_ptr has type
    // `std::pair<const T, mapped_type>**`, which is not safe to dereference as
    // `const T**`. Note that it is safe to dereference `slot` afterwards because
    // `IsLayoutCompatible` guarantees that `std::pair<const T, mapped_type>` is
    // standard-layout.
    let slot: *const pair<usize, *mut Symbol> = (slot_ptr as *const *const pair<usize, *mut Symbol>).read_unaligned();
    HashElement_hash_pair_usize_Symbol_ptr_0_8::call_pair_usize_Symbol_ptr(
        &HashElement_hash_pair_usize_Symbol_ptr_0_8::container_internal_new_T_usize_42673(*f, seed),
        slot,
    )
}

pub unsafe fn TypeErasedDerefAndApplyToSlotFn_hash_Item_Item_0_8(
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
    HashElement_hash_Item_0_8::call_Item(
        &HashElement_hash_Item_0_8::container_internal_new_T_usize_42673(*f, seed),
        slot,
    )
}
