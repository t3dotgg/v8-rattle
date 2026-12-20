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
// From third_party/abseil-cpp/absl/container/internal/common.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::utility::{PairI32ConstGapMoveTargets, PairI32ConstGapMoveTargets_2, pair};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyGapMoveTargets, FlatHashMapPolicyGapMoveTargets_2,
};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;

/// The node_handle concept from C++17.
/// We specialize node_handle for sets and maps. node_handle_base holds the
/// common API of both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base<T> {
    pub alloc_: optional<allocator<pair<i32, T>>>,
    pub slot_space: rt::Room<map_slot_type<i32, T>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base_transfer_tag_t<PolicyTraits, Alloc> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(PolicyTraits, Alloc)>,
}

impl<T: Copy> node_handle_base<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { alloc_: optional::<allocator<pair<i32, T>>>::new(), slot_space: rt::bit_cast([0u8; 48]) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_2(this);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { !(*this).alloc_.to_bool() }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: node_handle_base_transfer_tag_t<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>,
        a: allocator<pair<i32, T>>,
        s: *mut map_slot_type<i32, T>,
    ) where
        pair<i32, T>: ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        (*this).alloc_ = optional::<allocator<pair<i32, T>>>::from_v_2(a);
        *(&raw mut (*this).slot_space as *mut [u8; 48]) = [0; 48];
        common_policy_traits::<FlatHashMapPolicy<i32, T>>::transfer_pair_allocator_ptr_2::<0, 0>(
            Self::alloc(this),
            Self::slot(this),
            s,
        );
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if !Self::empty(this) {
            common_policy_traits::<FlatHashMapPolicy<i32, T>>::destroy::<allocator<pair<i32, T>>, map_slot_type<i32, T>>(
                Self::alloc(this),
                Self::slot(this),
            );
            Self::reset(this);
        }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        optional::<allocator<pair<i32, T>>>::assign(&raw mut (*this).alloc_, NULLOPT);
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> *mut map_slot_type<i32, T> {
        &raw mut (*(this as *mut Self)).slot_space as *mut map_slot_type<i32, T>
    }

    #[inline]
    pub unsafe fn alloc(this: *mut Self) -> *mut allocator<pair<i32, T>> {
        optional::<allocator<pair<i32, T>>>::deref_mut(&raw mut (*this).alloc_)
    }
}

pub type node_handle_base_transfer_tag_t_2 = node_handle_base_transfer_tag_t<
    hash_policy_traits<FlatHashMapPolicyGapMoveTargets>,
    allocator<PairI32ConstGapMoveTargets>,
>;

pub type node_handle_base_transfer_tag_t_3 = node_handle_base_transfer_tag_t<
    hash_policy_traits<FlatHashMapPolicyGapMoveTargets_2>,
    allocator<PairI32ConstGapMoveTargets_2>,
>;

/// For maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle<T> {
    pub base: node_handle_base<T>,
}

impl<T: Copy> node_handle<T> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: node_handle_base_transfer_tag_t<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>,
        p2: allocator<pair<i32, T>>,
        p3: *mut map_slot_type<i32, T>,
    ) where
        pair<i32, T>: ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        node_handle_base::<T>::construct(this as *mut node_handle_base<T>, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        node_handle_base::<T>::destroy(this as *mut node_handle_base<T>);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: node_handle_base::<T>::new() } }

    #[inline]
    pub unsafe fn mapped(this: *const Self) -> *mut T {
        hash_policy_traits::<FlatHashMapPolicy<i32, T>>::value(
            common_policy_traits::<FlatHashMapPolicy<i32, T>>::element::<
                map_slot_type<i32, T>,
                pair<i32, T>,
                FlatHashMapPolicy<i32, T>,
            >(node_handle_base::<T>::slot(this as *const node_handle_base<T>)),
        )
    }
}

impl<T: Copy> rt::Destroy for node_handle<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle<T>) { node_handle::<T>::destroy(this) }
}

/// Provide access to non-public node-handle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonAccess {
    pub _empty: u8,
}

impl CommonAccess {
    #[inline]
    pub unsafe fn transfer<T: Copy>(
        ret: *mut node_handle<T>,
        args: allocator<pair<i32, T>>,
        args_2: *mut map_slot_type<i32, T>,
    ) where
        pair<i32, T>: ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        node_handle::<T>::construct(
            ret,
            node_handle_base_transfer_tag_t::<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            args,
            args_2,
        );
    }
}
