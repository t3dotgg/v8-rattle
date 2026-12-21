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
use crate::lib::memory::AllocatorU32;
use crate::lib::tuple::forward_as_tuple_2;
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::src::base::small_vector::SmallVector;
use crate::src::maglev::maglev_kna_map::ForwardAsTuple;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree, btree_iterator, checked_compare};
use rt::{Place as _, Ptr, Text as _};

/// A common base class for btree_set, btree_map, btree_multiset, and
/// btree_multimap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_container {
    pub tree: btree,
}

impl btree_container {
    #[inline]
    pub unsafe fn destroy(&self) { self.tree.destroy(); }

    /// Constructors/assignments.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { tree: btree::new(checked_compare::new(rt::zeroed!(less<u32>)), rt::zeroed!(AllocatorU32)) }
    }

    #[inline]
    pub unsafe fn begin(&self) -> btree_iterator { self.tree.begin() }

    #[inline]
    pub unsafe fn end(&self) -> btree_iterator { self.tree.end() }

    /// Lookup routines.
    #[inline]
    pub unsafe fn count(&self, key: Ptr<u32>) -> usize {
        let equal_range = self.equal_range(key);
        equal_range.second.sub_const(equal_range.first) as usize
    }

    #[inline]
    pub unsafe fn equal_range_mut(&self, key: Ptr<u32>) -> pair<btree_iterator, btree_iterator> {
        self.tree.equal_range_mut(key)
    }

    #[inline]
    pub unsafe fn equal_range(&self, key: Ptr<u32>) -> pair<btree_iterator, btree_iterator> {
        self.tree.equal_range(key)
    }

    #[inline]
    pub unsafe fn erase(&self, key: Ptr<u32>) -> usize {
        let equal_range = self.equal_range_mut(key);
        self.tree.erase_range(equal_range.first, equal_range.second).first
    }

    /// Size routines.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.tree.size() }
}

/// A common base class for btree_set and btree_map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_set_container {
    pub base: btree_container,
}

rt::derives!(btree_set_container, base: btree_container);

impl btree_set_container {
    #[inline]
    pub unsafe fn destroy(&self) { btree_container::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_container::new() } }
}

/// Base class for btree_map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_map_container {
    pub base: btree_set_container,
}

rt::derives!(btree_map_container, base: btree_set_container);

impl btree_map_container {
    #[inline]
    pub unsafe fn destroy(&self) { btree_set_container::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_set_container::new() } }

    #[inline]
    pub unsafe fn try_emplace_copy(&self, k: Ptr<u32>) -> pair<btree_iterator, bool> {
        self.try_emplace_impl::<Ptr<u32>>(k)
    }

    #[inline]
    pub unsafe fn try_emplace(&self, k: Ptr<u32>) -> pair<btree_iterator, bool> { self.try_emplace_impl::<u32>(k) }

    #[inline]
    pub unsafe fn index_copy(&self, k: Ptr<u32>) -> Ptr<SmallVector<u8, 8>> {
        self.try_emplace_copy(k).first.second.p()
    }

    #[inline]
    pub unsafe fn index(&self, k: Ptr<u32>) -> Ptr<SmallVector<u8, 8>> { self.try_emplace(k).first.second.p() }

    #[inline]
    pub unsafe fn try_emplace_impl<K: Copy>(&self, k: Ptr<u32>) -> pair<btree_iterator, bool>
    where
        Ptr<u32>: ForwardAsTuple<K>,
    {
        // NOLINTNEXTLINE(bugprone-use-after-move)
        self.tree.insert_unique(
            k,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            Ptr::to(&mut <Ptr<u32> as ForwardAsTuple<K>>::forward_as_tuple(k)),
            Ptr::to(&mut forward_as_tuple_2()),
        )
    }
}
