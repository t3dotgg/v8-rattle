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
// From third_party/abseil-cpp/absl/container/internal/btree_container.h

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator_pair_const_u32_SmallVector_u8_8;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::src::base::small_vector::SmallVector_u8_8;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{
    btree_9e70, btree_iterator_d441, btree_iterator_d9da, key_compare_adapter_less_u32_u32_checked_compare,
};

/// A common base class for btree_set, btree_map, btree_multiset, and
/// btree_multimap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_container_e68d {
    pub tree_: btree_9e70,
}

impl btree_container_e68d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { btree_9e70::dtor(&raw mut (*this).tree_); }

    /// Constructors/assignments.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            tree_: btree_9e70::new(
                key_compare_adapter_less_u32_u32_checked_compare::new(rt::zeroed!(__Cr_less_755af<u32>)),
                rt::zeroed!(allocator_pair_const_u32_SmallVector_u8_8),
            ),
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> btree_iterator_d441 { btree_9e70::begin(&raw const (*this).tree_) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> btree_iterator_d441 { btree_9e70::end_const(&raw const (*this).tree_) }

    /// Lookup routines.
    #[inline]
    pub unsafe fn count_u32(this: *const Self, key: *const u32) -> usize {
        let equal_range = Self::equal_range_u32_const(this, key);
        equal_range.second.container_internal_op_sub_btree_iterator_d441_const_af95d(equal_range.first) as usize
    }

    #[inline]
    pub unsafe fn equal_range_u32(this: *mut Self, key: *const u32) -> pair<btree_iterator_d9da, btree_iterator_d9da> {
        btree_9e70::equal_range_u32(&raw mut (*this).tree_, key)
    }

    #[inline]
    pub unsafe fn equal_range_u32_const(
        this: *const Self,
        key: *const u32,
    ) -> pair<btree_iterator_d441, btree_iterator_d441> {
        btree_9e70::equal_range_u32_const(&raw const (*this).tree_, key)
    }

    #[inline]
    pub unsafe fn erase_u32(this: *mut Self, key: *const u32) -> usize {
        let equal_range = Self::equal_range_u32(this, key);
        btree_9e70::erase_range(&raw mut (*this).tree_, equal_range.first, equal_range.second).first
    }

    /// Size routines.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { btree_9e70::size(&raw const (*this).tree_) }
}

/// A common base class for btree_set and btree_map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_set_container_06a6 {
    pub base: btree_container_e68d,
}

impl btree_set_container_06a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { btree_container_e68d::dtor(this as *mut btree_container_e68d); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_container_e68d::new() } }
}

/// Base class for btree_map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_map_container_2152 {
    pub base: btree_set_container_06a6,
}

impl btree_map_container_2152 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { btree_set_container_06a6::dtor(this as *mut btree_set_container_06a6); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_set_container_06a6::new() } }

    #[inline]
    pub unsafe fn try_emplace_u32_0_0(this: *mut Self, k: *const u32) -> pair<btree_iterator_d9da, bool> {
        Self::try_emplace_impl_u32_ref(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_u32_0_0_618(this: *mut Self, k: *mut u32) -> pair<btree_iterator_d9da, bool> {
        Self::try_emplace_impl_u32(this, k)
    }

    #[inline]
    pub unsafe fn op_index_u32_0(this: *mut Self, k: *const u32) -> *mut SmallVector_u8_8 {
        &raw mut (*Self::try_emplace_u32_0_0(this, k).first.op_arrow()).second
    }

    #[inline]
    pub unsafe fn op_index_u32_0_641(this: *mut Self, k: *mut u32) -> *mut SmallVector_u8_8 {
        &raw mut (*Self::try_emplace_u32_0_0_618(this, k).first.op_arrow()).second
    }

    #[inline]
    pub unsafe fn try_emplace_impl_u32_ref(this: *mut Self, k: *const u32) -> pair<btree_iterator_d9da, bool> {
        // NOLINTNEXTLINE(bugprone-use-after-move)
        btree_9e70::insert_unique_u32_f88a(
            &raw mut (*this).base.base.tree_,
            k,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(k),
            &mut forward_as_tuple(),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_u32(this: *mut Self, k: *mut u32) -> pair<btree_iterator_d9da, bool> {
        // NOLINTNEXTLINE(bugprone-use-after-move)
        btree_9e70::insert_unique_u32_2bf9(
            &raw mut (*this).base.base.tree_,
            k,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(k),
            &mut forward_as_tuple(),
        )
    }
}
