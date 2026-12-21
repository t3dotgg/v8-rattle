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

use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairRawHashSetIteratorBool_3, pair};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetStringView};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, HashKeyBinding, HashKeyNode, HashKeyScope, map_slot_policy, map_slot_type,
    type_erased_apply_to_slot_fn,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{EmplaceDecomposable, raw_hash_set_2};
use rt::{Place as _, Ptr, Text as _};

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value(
    f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>,
    arg: Ptr<Ptr<Binding>>,
) -> PairRawHashSetIteratorBool_3 {
    let key = arg;
    f.call_binding(key, arg)
}

impl map_slot_policy<Ptr<Node>, Ptr<Node>> {
    #[inline]
    pub unsafe fn transfer_node(
        alloc_: Ptr<allocator<pair<Ptr<Node>, Ptr<Node>>>>,
        new_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>,
        old_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder(new_slot.value.p()).raw() as *mut rt::c_void,
                old_slot.value.p().raw() as *const rt::c_void,
                size_of::<pair<Ptr<Node>, Ptr<Node>>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<Ptr<Node>, Ptr<Node>>>>::construct_with_arg::<
                pair<Ptr<Node>, Ptr<Node>>,
                pair<Ptr<Node>, Ptr<Node>>,
                _,
                _,
                0,
                0,
                false,
            >(*alloc_, new_slot.mutable_value(), *old_slot.mutable_value());
        } else {
            allocator_traits::<allocator<pair<Ptr<Node>, Ptr<Node>>>>::construct_with_arg::<
                _,
                pair<Ptr<Node>, Ptr<Node>>,
                _,
                _,
                0,
                0,
                false,
            >(*alloc_, new_slot.value.p(), old_slot.value);
        }
        is_relocatable
    }
}

impl map_slot_policy<Ptr<Scope>, FlatHashSetStringView> {
    #[inline]
    pub unsafe fn transfer_scope(
        alloc_: Ptr<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>>,
        new_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>,
        old_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder(new_slot.value.p()).raw() as *mut rt::c_void,
                old_slot.value.p().raw() as *const rt::c_void,
                size_of::<pair<Ptr<Scope>, FlatHashSetStringView>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>>::construct_with_arg::<
                pair<Ptr<Scope>, FlatHashSetStringView>,
                pair<Ptr<Scope>, FlatHashSetStringView>,
                _,
                Ptr<pair<Ptr<Scope>, FlatHashSetStringView>>,
                0,
                0,
                false,
            >(*alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>>::construct_with_arg::<
                _,
                pair<Ptr<Scope>, FlatHashSetStringView>,
                _,
                _,
                0,
                0,
                false,
            >(*alloc_, new_slot.value.p(), old_slot.value.p());
        }
        Self::destroy::<pair<Ptr<Scope>, FlatHashSetStringView>>(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy<string_view, Ptr<Binding>> {
    #[inline]
    pub unsafe fn transfer_string_view(
        alloc_: Ptr<allocator<pair<string_view, Ptr<Binding>>>>,
        new_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>,
        old_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder(new_slot.value.p()).raw() as *mut rt::c_void,
                old_slot.value.p().raw() as *const rt::c_void,
                size_of::<pair<string_view, Ptr<Binding>>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<string_view, Ptr<Binding>>>>::construct_with_arg::<
                pair<string_view, Ptr<Binding>>,
                pair<string_view, Ptr<Binding>>,
                _,
                Ptr<pair<string_view, Ptr<Binding>>>,
                0,
                0,
                false,
            >(*alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::<allocator<pair<string_view, Ptr<Binding>>>>::construct_with_arg::<
                _,
                pair<string_view, Ptr<Binding>>,
                _,
                _,
                0,
                0,
                false,
            >(*alloc_, new_slot.value.p(), old_slot.value.p());
        }
        is_relocatable
    }
}

impl HashKeyBinding {
    pub unsafe fn get_hash_plain_binding(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }

    pub unsafe fn get_hash_plain_binding_2(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyNode {
    pub unsafe fn get_hash_plain_node(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyScope {
    pub unsafe fn get_hash_plain_scope(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl EqualElement<string, StringEq, Ptr<string>> {
    #[inline]
    pub unsafe fn call_string_view_ref(&self, lhs: string_view, p2: Ptr<string_view>) -> bool {
        return StringEq { _empty: 0 }.call(lhs, self.rhs.to_basic_string_view());
    }
}

impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call_string_view(self, lhs: string_view, p2: Ptr<string_view>, p3: Ptr<Ptr<Binding>>) -> bool {
        return StringEq { _empty: 0 }.call(lhs, self.rhs);
    }

    #[inline]
    pub unsafe fn call_string_view_ref(self, lhs: string_view, p2: Ptr<string_view>) -> bool {
        return StringEq { _empty: 0 }.call(lhs, self.rhs);
    }
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_binding(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Binding>>, Ptr<Binding>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_node(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Node>>, Ptr<Node>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_binding_2(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Binding>>, Ptr<Binding>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_scope(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Scope>>, Ptr<Scope>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_string_view(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<StringHash, string_view, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}
