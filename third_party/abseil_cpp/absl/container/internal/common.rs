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

use crate::lib::__memory::allocator::{allocator, allocator_pair_const_i32_GapMoveTargets};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_a75c9, pair,
};
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4,
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d,
};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits, common_policy_traits_afba,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits, hash_policy_traits_815f,
};

/// The node_handle concept from C++17.
/// We specialize node_handle for sets and maps. node_handle_base holds the
/// common API of both.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct node_handle_base<PolicyTraits, Alloc> {
    pub alloc_: __Cr_optional_15d95<Alloc>,
    pub pad_2: [u8; 6],
    pub slot_space_: [u8; 48],
    pub _of: std::marker::PhantomData<PolicyTraits>,
}

pub type node_handle_base_b413 = node_handle_base<
    hash_policy_traits<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>,
    allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>,
>;

pub type node_handle_base_847a = node_handle_base<
    hash_policy_traits<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>,
    allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>,
>;

impl<T: Copy> node_handle_base<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            alloc_: __Cr_optional_15d95::<allocator<pair<i32, T>>>::__Cr_new_0c043(),
            pad_2: [0; 6],
            slot_space_: [0; 48],
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { !(*this).alloc_.__Cr_to_bool_const_b2e93() }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        __Cr_optional_15d95::<allocator<pair<i32, T>>>::op_assign_nullopt_t(&raw mut (*this).alloc_, nullopt);
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> *mut map_slot_type<i32, T> {
        &raw mut (*(this as *mut Self)).slot_space_ as *mut map_slot_type<i32, T>
    }

    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut allocator<pair<i32, T>> {
        __Cr_optional_15d95::<allocator<pair<i32, T>>>::__Cr_op_deref_67575(&raw mut (*this).alloc_)
    }
}

impl<T: Copy>
    node_handle_base<
        hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_dtor_083ab(this: *mut Self) { Self::container_internal_destroy_b41dd(this); }

    #[inline]
    pub unsafe fn container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_bd841(
        this: *mut Self,
        p1: node_handle_base_transfer_tag_t<
            hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >,
        a: allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        s: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        (*this).alloc_ =
            __Cr_optional_15d95::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_new_T_389_124fd(
                a,
            );
        (*this).slot_space_ = [0; 48];
        common_policy_traits::<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>::transfer_allocator_pair_const_i32_GapMoveTargets_ptr(Self::alloc_(this), Self::slot(this), s);
    }

    #[inline]
    pub unsafe fn container_internal_destroy_b41dd(this: *mut Self) {
        if !Self::empty(this) {
            common_policy_traits::<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>::destroy_allocator_pair_const_i32_GapMoveTargets_ptr(Self::alloc_(this), Self::slot(this));
            Self::reset(this);
        }
    }
}

impl node_handle_base<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets> {
    #[inline]
    pub unsafe fn container_internal_dtor_9db6d(this: *mut Self) { Self::container_internal_destroy_77ef5(this); }

    #[inline]
    pub unsafe fn container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_6e055(
        this: *mut Self,
        p1: node_handle_base_transfer_tag_t<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets>,
        a: allocator_pair_const_i32_GapMoveTargets,
        s: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) {
        (*this).alloc_ = __Cr_optional_15d95::<allocator_pair_const_i32_GapMoveTargets>::__Cr_new_T_389_124fd(a);
        (*this).slot_space_ = [0; 48];
        common_policy_traits_afba::transfer_4c95(Self::alloc_(this), Self::slot(this), s);
    }

    #[inline]
    pub unsafe fn container_internal_destroy_77ef5(this: *mut Self) {
        if !Self::empty(this) {
            common_policy_traits_afba::destroy_a99e(Self::alloc_(this), Self::slot(this));
            Self::reset(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base_transfer_tag_t<PolicyTraits, Alloc> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(PolicyTraits, Alloc)>,
}

pub type node_handle_base_b413_transfer_tag_t = node_handle_base_transfer_tag_t<
    hash_policy_traits<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>,
    allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>,
>;

pub type node_handle_base_847a_transfer_tag_t = node_handle_base_transfer_tag_t<
    hash_policy_traits<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>,
    allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>,
>;

/// For maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle<Policy, Alloc> {
    pub base: node_handle_base<hash_policy_traits<Policy>, Alloc>,
    pub _of: std::marker::PhantomData<Policy>,
}

pub type node_handle_fd18 = node_handle<
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d,
    allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>,
>;

impl rt::Destroy for node_handle_fd18 {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle_fd18) { node_handle_fd18::container_internal_dtor_9a0f7(this) }
}

impl<T: Copy>
    node_handle<
        FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_ca355(
        this: *mut Self,
        p1: node_handle_base_transfer_tag_t<
            hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >,
        p2: allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        p3: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        node_handle_base::<
            hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >::container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_bd841(
            this as *mut node_handle_base<
                hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
                allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            >,
            p1,
            p2,
            p3,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_9a0f7(this: *mut Self) {
        node_handle_base::<
            hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >::container_internal_dtor_083ab(
            this as *mut node_handle_base<
                hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
                allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            >,
        );
    }
}

pub type node_handle_67ec = node_handle<
    FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    allocator_pair_const_i32_GapMoveTargets,
>;

impl rt::Destroy for node_handle_67ec {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle_67ec) { node_handle_67ec::container_internal_dtor_63ea5(this) }
}

impl node_handle_67ec {
    #[inline]
    pub unsafe fn container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_81df5(
        this: *mut Self,
        p1: node_handle_base_transfer_tag_t<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets>,
        p2: allocator_pair_const_i32_GapMoveTargets,
        p3: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) {
        node_handle_base::<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets>::container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_6e055(this as *mut node_handle_base<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets>, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn container_internal_dtor_63ea5(this: *mut Self) {
        node_handle_base::<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets>::container_internal_dtor_9db6d(this as *mut node_handle_base<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets>);
    }
}

pub type node_handle_35d7 = node_handle<
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4,
    allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>,
>;

impl rt::Destroy for node_handle_35d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle_35d7) { node_handle_35d7::container_internal_dtor_9a0f7(this) }
}

impl<T: Copy> node_handle<FlatHashMapPolicy<i32, T>, allocator<pair<i32, T>>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: node_handle_base::<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn mapped(this: *const Self) -> *mut T {
        hash_policy_traits::<FlatHashMapPolicy<i32, T>>::value(
            common_policy_traits::<FlatHashMapPolicy<i32, T>>::container_internal_element_T_85_aed8b(
                node_handle_base::<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>::slot(
                    this as *const node_handle_base<
                        hash_policy_traits<FlatHashMapPolicy<i32, T>>,
                        allocator<pair<i32, T>>,
                    >,
                ),
            ),
        )
    }
}

/// Provide access to non-public node-handle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonAccess {
    pub _empty: u8,
}

impl CommonAccess {
    #[inline]
    pub unsafe fn Transfer<T: Copy>(
        ret: *mut node_handle<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >,
        args: allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        args_2: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        node_handle::<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >::container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_ca355(
            ret,
            node_handle_base_transfer_tag_t::<
                hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
                allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn Transfer_0987(
        ret: *mut node_handle_67ec,
        args: allocator_pair_const_i32_GapMoveTargets,
        args_2: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) {
        node_handle_67ec::container_internal_ctor_transfer_tag_t_allocator_pair_const_i32_GapMove_81df5(
            ret,
            node_handle_base_transfer_tag_t::<hash_policy_traits_815f, allocator_pair_const_i32_GapMoveTargets> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            args,
            args_2,
        );
    }
}
