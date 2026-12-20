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
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h

use crate::src::torque::copies::lib::__utility::pair::{__Cr_pair_iterator_bool_9a942, pair_61bd};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_9964, EqualElement_Item_equal_to_Item, HashElement_hash_Item_0_8,
    HashElement_hash_pair_usize_Symbol_ptr_0_8,
};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable;
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy_Item;

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_a6eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_NodeHashSetPolicy_Item {
    pub _empty: u8,
}

impl hash_policy_traits_a6eb {
    // Provides generalized access to the key for elements, both for elements in
    // the table and for elements that have not yet been inserted (or even
    // constructed).  We would like an API that allows us to say: `key(args...)`
    // but we cannot do that for all cases, so we use this more general API that
    // can be used for many things, including the following:
    //
    //   - Given an element in a table, get its key.
    //   - Given an element initializer, get its key.
    //   - Given `emplace()` arguments, get the element key.
    //
    // Implementations of this must adhere to a very strict technical
    // specification around aliasing and consuming arguments:
    //
    // Let `value_type` be the result type of `element()` without ref- and
    // cv-qualifiers. The first argument is a functor, the rest are constructor
    // arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    // `k` is the element key, and `xs...` are the new constructor arguments for
    // `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    // `ts...`. The key won't be touched once `xs...` are used to construct an
    // element; `ts...` won't be touched at all, which allows `apply()` to consume
    // any rvalues among them.
    //
    // If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    // trigger a hard compile error unless it originates from `f`. In other words,
    // `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    // constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    //
    // If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    // `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply_e642(f: *mut EqualElement_9964, ts: *mut pair_61bd) -> bool {
        NodeHashMapPolicy_5927::apply_b59d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6b06(f: *mut HashElement_hash_pair_usize_Symbol_ptr_0_8, ts: *mut pair_61bd) -> usize {
        NodeHashMapPolicy_5927::apply_5ec1(f, ts)
    }
}

impl hash_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn apply_c46a(f: *mut EqualElement_Item_equal_to_Item, ts: *mut Item) -> bool {
        NodeHashSetPolicy_Item::apply_eeea(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fda0(f: *mut HashElement_hash_Item_0_8, ts: *mut Item) -> usize {
        NodeHashSetPolicy_Item::apply_4b81(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7f2d(
        f: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
        ts: *const Item,
    ) -> __Cr_pair_iterator_bool_9a942 {
        NodeHashSetPolicy_Item::apply_EmplaceDecomposable_const_Item(f, ts)
    }
}
