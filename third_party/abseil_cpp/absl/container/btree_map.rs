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
// -----------------------------------------------------------------------------
// File: btree_map.h
// -----------------------------------------------------------------------------
//
// This header file defines B-tree maps: sorted associative containers mapping
// keys to values.
//
//     * `absl::btree_map<>`
//     * `absl::btree_multimap<>`
//
// These B-tree types are similar to the corresponding types in the STL
// (`std::map` and `std::multimap`) and generally conform to the STL interfaces
// of those types. However, because they are implemented using B-trees, they
// are more efficient in most situations.
//
// Unlike `std::map` and `std::multimap`, which are commonly implemented using
// red-black tree nodes, B-tree maps use more generic B-tree nodes able to hold
// multiple values per node. Holding multiple values per node often makes
// B-tree maps perform better than their `std::map` counterparts, because
// multiple entries can be checked within the same cache hit.
//
// However, these types should not be considered drop-in replacements for
// `std::map` and `std::multimap` as there are some API differences, which are
// noted in this header file. The most consequential differences with respect to
// migrating to b-tree from the STL types are listed in the next paragraph.
// Other API differences are minor.
//
// Importantly, insertions and deletions may invalidate outstanding iterators,
// pointers, and references to elements. Such invalidations are typically only
// an issue if insertion and deletion operations are interleaved with the use of
// more than one iterator, pointer, or reference simultaneously.  For this
// reason, `insert()`, `erase()`, and `extract_and_get_next()` return a valid
// iterator at the current position. Another important difference is that
// key-types must be copy-constructible.
//
// There are other API differences: first, btree iterators can be subtracted,
// and this is faster than using `std::distance`. Additionally, btree
// iterators can be advanced via `operator+=` and `operator-=`, which is faster
// than using `std::advance`.
//
// B-tree maps are not exception-safe.
//
// From third_party/abseil-cpp/absl/container/btree_map.h

use crate::src::base::small_vector::SmallVector_u8_8;
use crate::third_party::abseil_cpp::absl::container::internal::btree_container::btree_map_container_2152;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{map_slot_policy, map_slot_type};

/// absl::btree_map<>
///
/// An `absl::btree_map<K, V>` is an ordered associative container of
/// unique keys and associated values designed to be a more efficient replacement
/// for `std::map` (in most cases).
///
/// Keys are sorted using an (optional) comparison function, which defaults to
/// `std::less<K>`.
///
/// An `absl::btree_map<K, V>` uses a default allocator of
/// `std::allocator<std::pair<const K, V>>` to allocate (and deallocate)
/// nodes, and construct and destruct values within those nodes. You may
/// instead specify a custom allocator `A` (which in turn requires specifying a
/// custom comparator `C`) as in `absl::btree_map<K, V, C, A>`.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct btree_map_u32_SmallVector_u8_8 {
    pub base: btree_map_container_2152,
}

impl btree_map_u32_SmallVector_u8_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { btree_map_container_2152::dtor(this as *mut btree_map_container_2152); }

    /// Constructors and Assignment Operators
    ///
    /// A `btree_map` supports the same overload set as `std::map`
    /// for construction and assignment:
    ///
    /// * Default constructor
    ///
    ///   absl::btree_map<int, std::string> map1;
    ///
    /// * Initializer List constructor
    ///
    ///   absl::btree_map<int, std::string> map2 =
    ///       {{1, "huey"}, {2, "dewey"}, {3, "louie"},};
    ///
    /// * Copy constructor
    ///
    ///   absl::btree_map<int, std::string> map3(map2);
    ///
    /// * Copy assignment operator
    ///
    ///   absl::btree_map<int, std::string> map4;
    ///   map4 = map3;
    ///
    /// * Move constructor
    ///
    ///   // Move is guaranteed efficient
    ///   absl::btree_map<int, std::string> map5(std::move(map4));
    ///
    /// * Move assignment operator
    ///
    ///   // May be efficient if allocators are compatible
    ///   absl::btree_map<int, std::string> map6;
    ///   map6 = std::move(map5);
    ///
    /// * Range constructor
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::btree_map<int, std::string> map7(v.begin(), v.end());
    #[inline]
    pub unsafe fn new() -> Self { Self { base: btree_map_container_2152::new() } }
}

/// A parameters structure for holding the type parameters for a btree_map.
/// Compare and Alloc should be nothrow copy-constructible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_params_impl_u32_SmallVector_u8_8 {
    pub _empty: u8,
}

impl map_params_impl_u32_SmallVector_u8_8 {
    #[inline]
    pub unsafe fn key(s: *const map_slot_type<u32, SmallVector_u8_8>) -> *const u32 {
        map_slot_policy::<u32, SmallVector_u8_8>::key(s)
    }
}
