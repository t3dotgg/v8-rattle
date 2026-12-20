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
use crate::lib::utility::pair;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, HashElement, HashKeyBinding, HashKeyBinding_2, HashKeyNode, HashKeyScope, map_slot_policy,
    map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringEq, StringHash};

impl map_slot_policy<*const Node, *mut Node> {
    #[inline]
    pub unsafe fn transfer_node(
        alloc_: *mut allocator<pair<*const Node, *mut Node>>,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*const Node, *mut Node>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<*const Node, *mut Node>>>::construct_with_arg_ref(
                *alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<*const Node, *mut Node>>>::construct_with_arg_ref(
                *alloc_,
                &raw mut (*new_slot).value,
                (*old_slot).value,
            );
        }
        is_relocatable
    }
}

impl map_slot_policy<*mut Scope, FlatHashSetStringView> {
    #[inline]
    pub unsafe fn transfer_scope(
        alloc_: *mut allocator<pair<*mut Scope, FlatHashSetStringView>>,
        new_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        old_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*mut Scope, FlatHashSetStringView>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::construct_with_arg::<
                pair<*mut Scope, FlatHashSetStringView>,
                *mut pair<*mut Scope, FlatHashSetStringView>,
                string_view,
                true,
                StringHash,
                StringEq,
                false,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::construct_with_arg::<_, _, string_view, true, StringHash, StringEq, false>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy::<16>(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy<string_view, *mut Binding> {
    #[inline]
    pub unsafe fn transfer_string_view(
        alloc_: *mut allocator<pair<string_view, *mut Binding>>,
        new_slot: *mut map_slot_type<string_view, *mut Binding>,
        old_slot: *mut map_slot_type<string_view, *mut Binding>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<string_view, *mut Binding>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<string_view, *mut Binding>>>::construct_with_arg_ref_2::<
                pair<string_view, *mut Binding>,
                _,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<string_view, *mut Binding>>>::construct_with_arg_ref_2(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        is_relocatable
    }
}

impl HashKeyBinding {
    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyNode {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyBinding_2 {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKeyScope {
    #[inline]
    pub unsafe fn get_hash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl EqualElement<string, StringEq, *const string> {
    #[inline]
    pub unsafe fn call_string_view_ref(this: *const Self, lhs: string_view, p2: *mut string_view) -> bool {
        return StringEq { _empty: 0 }.call(lhs, string::to_basic_string_view((*this).rhs));
    }
}

impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call_string_view(self, lhs: string_view, p2: *const string_view, p3: *mut *mut Binding) -> bool {
        return StringEq { _empty: 0 }.call(lhs, self.rhs);
    }

    #[inline]
    pub unsafe fn call_string_view_ref(self, lhs: string_view, p2: *mut string_view) -> bool {
        return StringEq { _empty: 0 }.call(lhs, self.rhs);
    }
}

/// Type erased function to apply `Fn` to data inside of the `slot`.
/// The data is expected to have type `T`.
pub unsafe fn type_erased_apply_to_slot_fn_binding(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*const Binding>;
    HashElement::<HashEqHash<*const Binding>, true, 0>::call::<*const Binding, _>(
        &HashElement::<HashEqHash<*const Binding>, true, 0>::new(*f, seed),
        *(slot as *const *const Binding),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_node(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*const Node>;
    HashElement::<HashEqHash<*const Node>, true, 0>::call::<*const Node, _>(
        &HashElement::<HashEqHash<*const Node>, true, 0>::new(*f, seed),
        *(slot as *const *const Node),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_binding_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut Binding>;
    HashElement::<HashEqHash<*mut Binding>, true, 0>::call::<*mut Binding, _>(
        &HashElement::<HashEqHash<*mut Binding>, true, 0>::new(*f, seed),
        *(slot as *const *mut Binding),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_scope(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*mut Scope>;
    HashElement::<HashEqHash<*mut Scope>, true, 0>::call::<*mut Scope, _>(
        &HashElement::<HashEqHash<*mut Scope>, true, 0>::new(*f, seed),
        *(slot as *const *mut Scope),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_string_view(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const StringHash;
    HashElement::<StringHash, true, 0>::call(
        &HashElement::<StringHash, true, 0>::new(*f, seed),
        *(slot as *const string_view),
    )
}
