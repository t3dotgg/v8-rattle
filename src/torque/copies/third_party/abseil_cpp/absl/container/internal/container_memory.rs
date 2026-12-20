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

use crate::src::torque::copies::lib::__functional::operations::{equal_to_Item, equal_to_pair_usize_Symbol_ptr};
use crate::src::torque::copies::lib::__utility::pair::{__Cr_pair_iterator_bool_9a942, pair_61bd, pair_usize_Symbol_ptr};
use crate::src::torque::copies::lib::set::set_const_Item_ptr;
use crate::src::torque::copies::src::base::hashing::{hash_Item, hash_pair_usize_Symbol_ptr};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable;
use crate::src::torque::earley_parser::Item;

// Ensures the argument is a std::pair, and returns std::pair::first as const&.
// Necessary for proper handling of public subclasses of std::pair.
pub unsafe fn PairConstFirst_7457(p: *const pair_61bd) -> *const pair_usize_Symbol_ptr { &raw const (*p).first }

// A helper function for implementing apply() in map policies.
pub unsafe fn DecomposePair_bc10(f: *mut EqualElement_9964, p: *mut pair_61bd) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_9964::call_d3ff(f, *PairConstFirst_7457(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn DecomposePair_2599(f: *mut HashElement_hash_pair_usize_Symbol_ptr_0_8, p: *mut pair_61bd) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_hash_pair_usize_Symbol_ptr_0_8::call_979c(
        f,
        PairConstFirst_7457(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

// A helper function for implementing apply() in set policies.
pub unsafe fn DecomposeValue_1f2d(f: *mut EqualElement_Item_equal_to_Item, arg: *mut Item) -> bool {
    let key: *const Item = arg;
    EqualElement_Item_equal_to_Item::call_Item_Item_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_d311(f: *mut HashElement_hash_Item_0_8, arg: *mut Item) -> usize {
    let key: *const Item = arg;
    HashElement_hash_Item_0_8::call_Item_Item_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_const_Item(
    f: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
    arg: *const Item,
) -> __Cr_pair_iterator_bool_9a942 {
    let key: *const Item = arg;
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable::call_Item_const_Item(f, key, arg)
}

// Variadic arguments hash function that ignore the rest of the arguments.
// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_hash_pair_usize_Symbol_ptr_0_8 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_hash_Item_0_8 {
    pub seed: usize,
}

impl HashElement_hash_pair_usize_Symbol_ptr_0_8 {
    #[inline]
    pub unsafe fn new(h: hash_pair_usize_Symbol_ptr, s: usize) -> Self { Self { seed: s >> 8 } }
}

impl HashElement_hash_Item_0_8 {
    #[inline]
    pub unsafe fn new(h: hash_Item, s: usize) -> Self { Self { seed: s >> 8 } }
}

impl HashElement_hash_pair_usize_Symbol_ptr_0_8 {
    #[inline]
    pub unsafe fn call_979c(
        this: *const Self,
        key: *const pair_usize_Symbol_ptr,
        p2: *const pair_usize_Symbol_ptr,
        p3: *mut set_const_Item_ptr,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(this as *const hash_pair_usize_Symbol_ptr)).call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_pair_usize_Symbol_ptr(this: *const Self, key: *const pair_usize_Symbol_ptr) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(this as *const hash_pair_usize_Symbol_ptr)).call(key) ^ (*this).seed
    }
}

impl HashElement_hash_Item_0_8 {
    #[inline]
    pub unsafe fn call_Item_Item_ref(this: *const Self, key: *const Item, p2: *mut Item) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(this as *const hash_Item)).call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_Item(this: *const Self, key: *const Item) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(this as *const hash_Item)).call(key) ^ (*this).seed
    }
}

// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_b7f8 {
    pub key: pair_usize_Symbol_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_hash_Item_Item_0_8 {
    pub key: *const Item,
}

impl HashKey_b7f8 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_hash_pair_usize_Symbol_ptr_0_8::call_pair_usize_Symbol_ptr(
            &HashElement_hash_pair_usize_Symbol_ptr_0_8::new(*(this as *const hash_pair_usize_Symbol_ptr), seed),
            &raw const (*this).key,
        )
    }
}

impl HashKey_hash_Item_Item_0_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_hash_Item_0_8::call_Item(
            &HashElement_hash_Item_0_8::new(*(this as *const hash_Item), seed),
            (*this).key,
        )
    }
}

impl HashKey_b7f8 {
    // Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_hash_Item_Item_0_8 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

// Variadic arguments equality function that ignore the rest of the arguments.
// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_9964 {
    pub rhs: pair_usize_Symbol_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_Item_equal_to_Item {
    pub rhs: *const Item,
}

impl EqualElement_9964 {
    #[inline]
    pub unsafe fn call_d3ff(
        this: *const Self,
        lhs: pair_usize_Symbol_ptr,
        p2: *const pair_usize_Symbol_ptr,
        p3: *mut set_const_Item_ptr,
    ) -> bool {
        (*(this as *const equal_to_pair_usize_Symbol_ptr)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_Item_equal_to_Item {
    #[inline]
    pub unsafe fn call_Item_Item_ref(this: *const Self, lhs: *const Item, p2: *mut Item) -> bool {
        (*(this as *const equal_to_Item)).call(lhs, (*this).rhs)
    }
}

// Type erased function to apply `Fn` to data inside of the `*slot_ptr`.
// The data is expected to have type `T`.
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
    let slot: *const pair_usize_Symbol_ptr = (slot_ptr as *const *const pair_usize_Symbol_ptr).read_unaligned();
    HashElement_hash_pair_usize_Symbol_ptr_0_8::call_pair_usize_Symbol_ptr(
        &HashElement_hash_pair_usize_Symbol_ptr_0_8::new(*f, seed),
        slot,
    )
}

pub unsafe fn TypeErasedDerefAndApplyToSlotFn_hash_Item_Item_0_8(
    fn_: *const rt::c_void,
    slot_ptr: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const hash_Item;
    // We use memcpy to avoid a strict-aliasing violation when this is called from
    // NodeHashMapPolicy::get_hash_slot_fn(). In that case, slot_ptr has type
    // `std::pair<const T, mapped_type>**`, which is not safe to dereference as
    // `const T**`. Note that it is safe to dereference `slot` afterwards because
    // `IsLayoutCompatible` guarantees that `std::pair<const T, mapped_type>` is
    // standard-layout.
    let slot: *const Item = (slot_ptr as *const *const Item).read_unaligned();
    HashElement_hash_Item_0_8::call_Item(&HashElement_hash_Item_0_8::new(*f, seed), slot)
}
