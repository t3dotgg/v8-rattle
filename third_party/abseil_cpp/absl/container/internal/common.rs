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

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_pair_const_i32_GapMoveTargets_2589d, __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
    __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
};
use crate::src::copies::lib::__optional::optional::{optional_0e79, optional_0eab, optional_4576};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits_8e66, common_policy_traits_94c2, common_policy_traits_afba,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    container_internal_map_slot_type_i32_GapMoveTargets_701de,
    container_internal_map_slot_type_i32_GapMoveTargets_d166b,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits_2e33, hash_policy_traits_815f, hash_policy_traits_cf1d,
};
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_Register_0_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
};

// The node_handle concept from C++17.
// We specialize node_handle for sets and maps. node_handle_base holds the
// common API of both.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct node_handle_base_b413 {
    pub alloc_: optional_0eab,
    pub pad_2: [u8; 6],
    pub slot_space_: [u8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct node_handle_base_aad0 {
    pub alloc_: optional_4576,
    pub pad_2: [u8; 6],
    pub slot_space_: [u8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct node_handle_base_847a {
    pub alloc_: optional_0e79,
    pub pad_2: [u8; 6],
    pub slot_space_: [u8; 48],
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn new() -> Self { Self { alloc_: optional_0eab::new(), pad_2: [0; 6], slot_space_: [0; 48] } }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { alloc_: optional_4576::new(), pad_2: [0; 6], slot_space_: [0; 48] } }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn new() -> Self { Self { alloc_: optional_0e79::new(), pad_2: [0; 6], slot_space_: [0; 48] } }
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this); }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this); }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this); }
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { !(*this).alloc_.to_bool() }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { !(*this).alloc_.to_bool() }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { !(*this).alloc_.to_bool() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base_b413_transfer_tag_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base_aad0_transfer_tag_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base_847a_transfer_tag_t {
    pub _empty: u8,
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: node_handle_base_b413_transfer_tag_t,
        a: __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        s: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) {
        (*this).alloc_ = optional_0eab::new_6986(a);
        (*this).slot_space_ = [0; 48];
        common_policy_traits_94c2::transfer_cb7e(Self::alloc_(this), Self::slot(this), s);
    }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: node_handle_base_aad0_transfer_tag_t,
        a: __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        s: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) {
        (*this).alloc_ = optional_4576::new_c982(a);
        (*this).slot_space_ = [0; 48];
        common_policy_traits_afba::transfer_4c95(Self::alloc_(this), Self::slot(this), s);
    }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: node_handle_base_847a_transfer_tag_t,
        a: __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        s: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) {
        (*this).alloc_ = optional_0e79::new_7232(a);
        (*this).slot_space_ = [0; 48];
        common_policy_traits_8e66::transfer_ad57(Self::alloc_(this), Self::slot(this), s);
    }
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !Self::empty(this) {
            common_policy_traits_94c2::destroy_782f(Self::alloc_(this), Self::slot(this));
            Self::reset(this);
        }
    }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !Self::empty(this) {
            common_policy_traits_afba::destroy_a99e(Self::alloc_(this), Self::slot(this));
            Self::reset(this);
        }
    }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !Self::empty(this) {
            common_policy_traits_8e66::destroy_69a0(Self::alloc_(this), Self::slot(this));
            Self::reset(this);
        }
    }
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { optional_0eab::op_assign(&raw mut (*this).alloc_, nullopt); }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { optional_4576::op_assign(&raw mut (*this).alloc_, nullopt); }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { optional_0e79::op_assign(&raw mut (*this).alloc_, nullopt); }
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn slot(this: *const Self) -> *mut container_internal_map_slot_type_i32_GapMoveTargets_701de {
        &raw mut (*(this as *mut Self)).slot_space_ as *mut container_internal_map_slot_type_i32_GapMoveTargets_701de
    }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn slot(this: *const Self) -> *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b {
        &raw mut (*(this as *mut Self)).slot_space_ as *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b
    }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn slot(this: *const Self) -> *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a {
        &raw mut (*(this as *mut Self)).slot_space_ as *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a
    }
}

impl node_handle_base_b413 {
    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d {
        optional_0eab::op_deref(&raw mut (*this).alloc_)
    }
}

impl node_handle_base_aad0 {
    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2 {
        optional_4576::op_deref(&raw mut (*this).alloc_)
    }
}

impl node_handle_base_847a {
    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b {
        optional_0e79::op_deref(&raw mut (*this).alloc_)
    }
}

// For maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_fd18 {
    pub base: node_handle_base_b413,
}

impl rt::Destroy for node_handle_fd18 {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle_fd18) { node_handle_fd18::dtor(this) }
}

impl node_handle_fd18 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: node_handle_base_b413_transfer_tag_t,
        p2: __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        p3: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) {
        node_handle_base_b413::ctor(this as *mut node_handle_base_b413, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { node_handle_base_b413::dtor(this as *mut node_handle_base_b413); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_67ec {
    pub base: node_handle_base_aad0,
}

impl rt::Destroy for node_handle_67ec {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle_67ec) { node_handle_67ec::dtor(this) }
}

impl node_handle_67ec {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: node_handle_base_aad0_transfer_tag_t,
        p2: __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        p3: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) {
        node_handle_base_aad0::ctor(this as *mut node_handle_base_aad0, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { node_handle_base_aad0::dtor(this as *mut node_handle_base_aad0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_35d7 {
    pub base: node_handle_base_847a,
}

impl rt::Destroy for node_handle_35d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle_35d7) { node_handle_35d7::dtor(this) }
}

impl node_handle_35d7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: node_handle_base_847a_transfer_tag_t,
        p2: __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        p3: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) {
        node_handle_base_847a::ctor(this as *mut node_handle_base_847a, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { node_handle_base_847a::dtor(this as *mut node_handle_base_847a); }
}

impl node_handle_fd18 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: node_handle_base_b413::new() } }
}

impl node_handle_67ec {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: node_handle_base_aad0::new() } }
}

impl node_handle_35d7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: node_handle_base_847a::new() } }
}

impl node_handle_fd18 {
    #[inline]
    pub unsafe fn mapped(this: *const Self) -> *mut ParallelMoveResolver_Register_0_GapMoveTargets {
        hash_policy_traits_cf1d::value_bf51(common_policy_traits_94c2::element_1f6a(node_handle_base_b413::slot(
            this as *const node_handle_base_b413,
        )))
    }
}

impl node_handle_67ec {
    #[inline]
    pub unsafe fn mapped(this: *const Self) -> *mut ParallelMoveResolver_Register_1_GapMoveTargets {
        hash_policy_traits_815f::value_9d37(common_policy_traits_afba::element_c7f6(node_handle_base_aad0::slot(
            this as *const node_handle_base_aad0,
        )))
    }
}

impl node_handle_35d7 {
    #[inline]
    pub unsafe fn mapped(this: *const Self) -> *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets {
        hash_policy_traits_2e33::value_2a02(common_policy_traits_8e66::element_b839(node_handle_base_847a::slot(
            this as *const node_handle_base_847a,
        )))
    }
}

// Provide access to non-public node-handle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonAccess {
    pub _empty: u8,
}

impl CommonAccess {
    #[inline]
    pub unsafe fn Transfer_7811(
        ret: *mut node_handle_fd18,
        args: __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        args_2: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) {
        node_handle_fd18::ctor(ret, node_handle_base_b413_transfer_tag_t { _empty: 0 }, args, args_2);
    }

    #[inline]
    pub unsafe fn Transfer_0987(
        ret: *mut node_handle_67ec,
        args: __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        args_2: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) {
        node_handle_67ec::ctor(ret, node_handle_base_aad0_transfer_tag_t { _empty: 0 }, args, args_2);
    }

    #[inline]
    pub unsafe fn Transfer_ad0e(
        ret: *mut node_handle_35d7,
        args: __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        args_2: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) {
        node_handle_35d7::ctor(ret, node_handle_base_847a_transfer_tag_t { _empty: 0 }, args, args_2);
    }
}
