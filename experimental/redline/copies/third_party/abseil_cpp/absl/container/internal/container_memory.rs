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

use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::memory::{AllocatorNodePtrPair, AllocatorScopeStringView, allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{PairStringViewBasicStringViewConstBinding, pair};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementIdentifier, EqualElementStringBasicString, EqualElementStringView, HashElementHashEqHash_13,
    HashElementHashEqHash_14, HashElementHashEqHash_2, HashElementHashEqHash_3, HashElementStringHash, HashKeyBinding,
    HashKeyBinding_2, HashKeyNode, HashKeyScope, MapSlotPolicyBinding, MapSlotTypeBinding, map_slot_policy,
    map_slot_type, pair_const_first,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashWithSeed;

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair(f: EqualElementStringView, p: *mut PairStringViewBasicStringViewConstBinding) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_string_view(
        *pair_const_first::<basic_string_view<i8, CharTraitsI8>, *mut Binding>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_identifier(f: *mut EqualElementIdentifier, arg: *mut *const Node) -> bool {
    let key = arg as *const *const Node;
    EqualElementIdentifier::call_hash_eq_eq(f, *key, arg)
}

pub unsafe fn decompose_value_string_view(
    f: EqualElementStringView,
    arg: *mut basic_string_view<i8, CharTraitsI8>,
) -> bool {
    let key = arg as *const basic_string_view<i8, CharTraitsI8>;
    f.call_string_eq_string_view(*key, arg)
}

impl map_slot_policy<*const Node, *mut Node> {
    #[inline]
    pub unsafe fn transfer_node(
        alloc_: *mut AllocatorNodePtrPair,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder::<*mut pair<*const Node, *mut Node>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*const Node, *mut Node>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorNodePtrPair>::construct_ref_3::<
                AllocatorNodePtrPair,
                pair<*const Node, *mut Node>,
            >(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits::<AllocatorNodePtrPair>::construct_ref_3::<
                AllocatorNodePtrPair,
                pair<*const Node, *mut Node>,
            >(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

impl map_slot_policy<*mut Scope, FlatHashSetStringView> {
    #[inline]
    pub unsafe fn transfer_scope(
        alloc_: *mut AllocatorScopeStringView,
        new_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        old_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder::<*mut pair<*mut Scope, FlatHashSetStringView>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*mut Scope, FlatHashSetStringView>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorScopeStringView>::construct_allocator_ref_6::<
                pair<*mut Scope, FlatHashSetStringView>,
                *mut pair<*mut Scope, FlatHashSetStringView>,
                false,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<AllocatorScopeStringView>::construct_allocator_ref_6::<
                pair<*mut Scope, FlatHashSetStringView>,
                *mut pair<*mut Scope, FlatHashSetStringView>,
                false,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy::<16>(alloc_, old_slot);
        is_relocatable
    }
}

impl MapSlotPolicyBinding {
    #[inline]
    pub unsafe fn transfer_string_view(
        alloc_: *mut allocator<PairStringViewBasicStringViewConstBinding>,
        new_slot: *mut MapSlotTypeBinding,
        old_slot: *mut MapSlotTypeBinding,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder::<*mut PairStringViewBasicStringViewConstBinding>(&raw mut (*new_slot).value)
                    as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<PairStringViewBasicStringViewConstBinding>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<PairStringViewBasicStringViewConstBinding>>::construct_ref_5::<
                allocator<PairStringViewBasicStringViewConstBinding>,
                PairStringViewBasicStringViewConstBinding,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<PairStringViewBasicStringViewConstBinding>>::construct_ref_5::<
                allocator<PairStringViewBasicStringViewConstBinding>,
                PairStringViewBasicStringViewConstBinding,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

impl HashElementHashEqHash_3 {
    #[inline]
    pub unsafe fn call_identifier(this: *const Self, key: *mut Identifier) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_identifier(
            HashEqHash::<*const Node> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElementStringHash {
    #[inline]
    pub unsafe fn call_string_view_string_view(
        this: *const Self,
        key: basic_string_view<i8, CharTraitsI8>,
        p2: *const basic_string_view<i8, CharTraitsI8>,
        p3: *mut *mut Binding,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_view(StringHash { _empty: 0 }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_view_string_view_ref(
        this: *const Self,
        key: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string_view(StringHash { _empty: 0 }, key, (*this).seed)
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

impl EqualElementIdentifier {
    #[inline]
    pub unsafe fn call_hash_eq_eq(this: *const Self, lhs: *const Node, p2: *mut *const Node) -> bool {
        return HashEqEq::<*const Node> { _empty: 0, _of: std::marker::PhantomData }.call_identifier(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call_identifier(
        this: *const Self,
        lhs: *const Node,
        p2: *const *const Node,
        p3: *mut *mut Node,
    ) -> bool {
        return HashEqEq::<*const Node> { _empty: 0, _of: std::marker::PhantomData }.call_identifier(lhs, (*this).rhs);
    }
}

impl EqualElementStringBasicString {
    #[inline]
    pub unsafe fn call_string_eq_i8_string_view(
        this: *const Self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        return StringEq { _empty: 0 }.call(lhs, <basic_string<i8>>::to_string_view((*this).rhs));
    }
}

impl EqualElementStringView {
    #[inline]
    pub unsafe fn call_string_view(
        self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        p2: *const basic_string_view<i8, CharTraitsI8>,
        p3: *mut *mut Binding,
    ) -> bool {
        return StringEq { _empty: 0 }.call(lhs, self.rhs);
    }

    #[inline]
    pub unsafe fn call_string_eq_string_view(
        self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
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
    HashElementHashEqHash_2::call_ptr(&HashElementHashEqHash_2::new(*f, seed), *(slot as *const *const Binding))
}

pub unsafe fn type_erased_apply_to_slot_fn_node(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*const Node>;
    HashElementHashEqHash_3::call_ptr(&HashElementHashEqHash_3::new(*f, seed), *(slot as *const *const Node))
}

pub unsafe fn type_erased_apply_to_slot_fn_binding_2(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEqHash<*mut Binding>;
    HashElementHashEqHash_13::call_ptr_2::<Binding>(
        &HashElementHashEqHash_13::new(*f, seed),
        *(slot as *const *mut Binding),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_scope(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const HashEqHash<*mut Scope>;
    HashElementHashEqHash_14::call_ptr_2::<Scope>(
        &HashElementHashEqHash_14::new(*f, seed),
        *(slot as *const *mut Scope),
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_string_view(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const StringHash;
    HashElementStringHash::call_string_view_string_hash(
        &HashElementStringHash::new(*f, seed),
        *(slot as *const basic_string_view<i8, CharTraitsI8>),
    )
}
