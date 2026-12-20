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

use crate::lib::functional::less;
use crate::lib::memory::allocator;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairU32ConstU8, PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl,
    PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode,
    PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst,
};
use crate::src::base::small_vector::SmallVector;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree, btree_iterator, checked_compare};

/// A common base class for btree_set, btree_map, btree_multiset, and
/// btree_multimap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_container {
    pub tree: btree,
}

impl btree_container {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { btree::destroy(&raw mut (*this).tree); }

    /// Constructors/assignments.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { tree: btree::new(checked_compare::new(rt::zeroed!(less<u32>)), rt::zeroed!(allocator<PairU32ConstU8>)) }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> btree_iterator<*const PairU32ConstU8> {
        btree::begin(&raw const (*this).tree)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> btree_iterator<*const PairU32ConstU8> {
        btree::end_const(&raw const (*this).tree)
    }

    /// Lookup routines.
    #[inline]
    pub unsafe fn count(this: *const Self, key: *const u32) -> usize {
        let equal_range = Self::equal_range_const(this, key);
        equal_range.second.sub(equal_range.first) as usize
    }

    #[inline]
    pub unsafe fn equal_range(
        this: *mut Self,
        key: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode {
        btree::equal_range_mut(&raw mut (*this).tree, key)
    }

    #[inline]
    pub unsafe fn equal_range_const(
        this: *const Self,
        key: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst {
        btree::equal_range(&raw const (*this).tree, key)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, key: *const u32) -> usize {
        let equal_range = Self::equal_range(this, key);
        btree::erase_range(&raw mut (*this).tree, equal_range.first, equal_range.second).first
    }

    /// Size routines.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { btree::size(&raw const (*this).tree) }
}

/// A common base class for btree_set and btree_map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_set_container {
    pub base: btree_container,
}

impl btree_set_container {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { btree_container::destroy(this as *mut btree_container); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_container::new() } }
}

/// Base class for btree_map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_map_container {
    pub base: btree_set_container,
}

impl btree_map_container {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { btree_set_container::destroy(this as *mut btree_set_container); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_set_container::new() } }

    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        k: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl {
        Self::try_emplace_impl_u32(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        k: *mut u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl {
        Self::try_emplace_impl_u32_move(this, k)
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, k: *const u32) -> *mut SmallVector<u8, 8> {
        &raw mut (*Self::try_emplace(this, k).first.arrow()).second
    }

    #[inline]
    pub unsafe fn index_move(this: *mut Self, k: *mut u32) -> *mut SmallVector<u8, 8> {
        &raw mut (*Self::try_emplace_move(this, k).first.arrow()).second
    }

    #[inline]
    pub unsafe fn try_emplace_impl_u32(
        this: *mut Self,
        k: *const u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl {
        // NOLINTNEXTLINE(bugprone-use-after-move)
        btree::insert_unique::<*const u32>(
            &raw mut (*this).base.base.tree,
            k,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const u32>(k),
            &mut forward_as_tuple_2(),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_u32_move(
        this: *mut Self,
        k: *mut u32,
    ) -> PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl {
        // NOLINTNEXTLINE(bugprone-use-after-move)
        btree::insert_unique::<*mut u32>(
            &raw mut (*this).base.base.tree,
            k,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple::<*mut u32>(k),
            &mut forward_as_tuple_2(),
        )
    }
}
