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

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_8b30, allocator_f0e1, allocator_pair_const_Node_ptr_Node_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_1e53, allocator_traits_ac9c, allocator_traits_d7cb,
};
use crate::experimental::redline::copies::lib::__new::launder::{
    launder_9259, launder_cbaf, launder_pair_const_Node_ptr_Node_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, __Cr_pair_const_Node_ptr_Node_ptr_d12f7, __Cr_pair_iterator_bool_417eb,
    __Cr_pair_iterator_bool_4edbe, __Cr_pair_iterator_bool_941b1, __Cr_pair_iterator_bool_c777e, pair_Scope_ptr_2fdb,
    pair_const_Scope_ptr_e19f, pair_const_string_view_Binding_ptr, pair_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::lib::tuple::tuple_Scope_ptr_ref;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Binding_ptr_Eq, HashEq_Binding_ptr_Hash, HashEq_Scope_ptr_Eq, HashEq_Scope_ptr_Hash,
    HashEq_const_Binding_ptr_Eq, HashEq_const_Binding_ptr_Hash, HashEq_const_Node_ptr_Eq, HashEq_const_Node_ptr_Hash,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable, raw_hash_set_f1e5_EmplaceDecomposable,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashWithSeed;

// Returns true if the destruction of the value with given Allocator will be
// trivial.
#[inline]
pub unsafe fn IsDestructionTrivial_9c46() -> false_type { rt::zeroed!(false_type) }

// Ensures the argument is a std::pair, and returns std::pair::first as const&.
// Necessary for proper handling of public subclasses of std::pair.
pub unsafe fn PairConstFirst_const_Node_ptr_Node_ptr(
    p: *const __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> *const *const Node {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_string_view_Binding_ptr(
    p: *const pair_const_string_view_Binding_ptr,
) -> *const string_view {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_Scope_ptr_9592(p: *const pair_const_Scope_ptr_e19f) -> *const *mut Scope {
    &raw const (*p).first
}

// A helper function for implementing apply() in map policies.
pub unsafe fn DecomposePair_9735(
    f: *mut EqualElement_Identifier_ptr_Eq,
    p: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_Identifier_ptr_Eq::call_const_Node_ptr_4fce(
        f,
        *PairConstFirst_const_Node_ptr_Node_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_8e1b(
    f: *mut EqualElement_Node_ptr_Eq,
    p: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_Node_ptr_Eq::call_const_Node_ptr_b4f5(
        f,
        *PairConstFirst_const_Node_ptr_Node_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_4d98(f: *mut EqualElement_Scope_ptr_Eq, p: *mut pair_const_Scope_ptr_e19f) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_Scope_ptr_Eq::call_Scope_ptr_21f4(
        f,
        *PairConstFirst_const_Scope_ptr_9592(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_2be0(
    f: EqualElement_string_view_StringEq,
    p: *mut pair_const_string_view_Binding_ptr,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_string_view_c9b3(
        *PairConstFirst_const_string_view_Binding_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_fa82(
    f: *mut container_internal_HashElement_Hash_1_0_fd2cf,
    p: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    container_internal_HashElement_Hash_1_0_fd2cf::call_const_Node_ptr_7b54(
        f,
        *PairConstFirst_const_Node_ptr_Node_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_714d(
    f: *mut container_internal_HashElement_Hash_1_0_638e7,
    p: *mut pair_const_Scope_ptr_e19f,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    container_internal_HashElement_Hash_1_0_638e7::call_Scope_ptr_f4a8(
        f,
        *PairConstFirst_const_Scope_ptr_9592(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_b83d(
    f: *mut HashElement_StringHash_1_0,
    p: *mut pair_const_string_view_Binding_ptr,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_StringHash_1_0::call_string_view_969c(
        f,
        *PairConstFirst_const_string_view_Binding_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

// A helper function for implementing apply() in set policies.
pub unsafe fn DecomposeValue_5be1(
    f: *mut container_internal_EqualElement_Binding_ptr_Eq_12aac,
    arg: *mut *const Binding,
) -> bool {
    let key: *const *const Binding = arg;
    container_internal_EqualElement_Binding_ptr_Eq_12aac::call_fa2b(f, *key, arg)
}

pub unsafe fn DecomposeValue_0fd1(
    f: *mut container_internal_EqualElement_Binding_ptr_Eq_ead08,
    arg: *mut *mut Binding,
) -> bool {
    let key: *const *mut Binding = arg;
    container_internal_EqualElement_Binding_ptr_Eq_ead08::call_Binding_ptr_Binding_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_46fb(f: *mut EqualElement_Identifier_ptr_Eq, arg: *mut *const Node) -> bool {
    let key: *const *const Node = arg;
    EqualElement_Identifier_ptr_Eq::call_const_Node_ptr_Node_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_e8ce(f: *mut EqualElement_Node_ptr_Eq, arg: *mut *const Node) -> bool {
    let key: *const *const Node = arg;
    EqualElement_Node_ptr_Eq::call_const_Node_ptr_Node_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_95b1(f: *mut EqualElement_string_StringEq, arg: *mut string_view) -> bool {
    let key: *const string_view = arg;
    EqualElement_string_StringEq::call_string_view_string_view_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_b818(f: EqualElement_string_view_StringEq, arg: *mut string_view) -> bool {
    let key: *const string_view = arg;
    f.call_string_view_string_view_ref(*key, arg)
}

pub unsafe fn DecomposeValue_b8bb(
    f: *mut container_internal_HashElement_Hash_1_0_87fa2,
    arg: *mut *const Binding,
) -> usize {
    let key: *const *const Binding = arg;
    container_internal_HashElement_Hash_1_0_87fa2::call_d794(f, *key, arg)
}

pub unsafe fn DecomposeValue_5ade(
    f: *mut container_internal_HashElement_Hash_1_0_fd2cf,
    arg: *mut *const Node,
) -> usize {
    let key: *const *const Node = arg;
    container_internal_HashElement_Hash_1_0_fd2cf::call_const_Node_ptr_Node_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_b5bf(
    f: *mut container_internal_HashElement_Hash_1_0_543a9,
    arg: *mut *mut Binding,
) -> usize {
    let key: *const *mut Binding = arg;
    container_internal_HashElement_Hash_1_0_543a9::call_Binding_ptr_Binding_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_f05f(f: *mut HashElement_StringHash_1_0, arg: *mut string_view) -> usize {
    let key: *const string_view = arg;
    HashElement_StringHash_1_0::call_string_view_string_view_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_416f(
    f: *mut raw_hash_set_f1e5_EmplaceDecomposable,
    arg: *const *mut Binding,
) -> __Cr_pair_iterator_bool_417eb {
    let key: *const *mut Binding = arg;
    raw_hash_set_f1e5_EmplaceDecomposable::call_Binding_ptr_Binding_ptr_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_Node_ptr_ref(
    f: *mut raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable,
    arg: *const *mut Node,
) -> __Cr_pair_iterator_bool_4edbe {
    let key: *const *mut Node = arg;
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable::call_Node_ptr_Node_ptr_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_Binding_ptr(
    f: *mut raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable,
    arg: *mut *mut Binding,
) -> __Cr_pair_iterator_bool_c777e {
    let key: *const *mut Binding = arg;
    raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable::call_Binding_ptr_Binding_ptr(f, key, arg)
}

pub unsafe fn DecomposeValue_b853(
    f: *mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
    arg: *const string_view,
) -> __Cr_pair_iterator_bool_941b1 {
    let key: *const string_view = arg;
    raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable::call_string_view_string_view_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_string_view(
    f: *mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
    arg: *mut string_view,
) -> __Cr_pair_iterator_bool_941b1 {
    let key: *const string_view = arg;
    raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable::call_string_view_string_view(f, key, arg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_const_Node_ptr_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_Scope_ptr_59e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_string_view_Binding_ptr {
    pub _empty: u8,
}

impl IsLayoutCompatible_const_Node_ptr_Node_ptr {
    // Whether pair<const K, V> and pair<K, V> are layout-compatible. If they are,
    // then it is safe to store them in a union and read from either.
    pub const value: bool = true;
}

impl IsLayoutCompatible_Scope_ptr_59e8 {
    pub const value: bool = true;
}

impl IsLayoutCompatible_string_view_Binding_ptr {
    pub const value: bool = true;
}

// The internal storage type for key-value containers like flat_hash_map.
//
// It is convenient for the value_type of a flat_hash_map<K, V> to be
// pair<const K, V>; the "const K" prevents accidental modification of the key
// when dealing with the reference returned from find() and similar methods.
// However, this creates other problems; we want to be able to emplace(K, V)
// efficiently with move operations, and similarly be able to move a
// pair<K, V> in insert().
//
// The solution is this union, which aliases the const and non-const versions
// of the pair. This also allows flat_hash_map<const K, V> to work, even though
// that has the same efficiency issues with move in emplace() and insert() -
// but people do it anyway.
//
// If kMutableKeys is false, only the value member can be accessed.
//
// If kMutableKeys is true, key can be accessed through all slots while value
// and mutable_value must be accessed only via INITIALIZED slots. Slots are
// created and destroyed via mutable_value so that the key can be moved later.
//
// Accessing one of the union fields while the other is active is safe as
// long as they are layout-compatible, which is guaranteed by the definition of
// kMutableKeys. For C++11, the relevant section of the standard is
// https://timsong-cpp.github.io/cppwp/n3337/class.mem#19 (9.2.19)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_const_Node_ptr_Node_ptr {
    pub value: __Cr_pair_const_Node_ptr_Node_ptr_7c215,
}

impl map_slot_type_const_Node_ptr_Node_ptr {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
        &raw const *self as *mut __Cr_pair_const_Node_ptr_Node_ptr_d12f7
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut *const Node { &raw const *self as *mut *const Node }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_Scope_ptr_c694 {
    pub value: pair_const_Scope_ptr_e19f,
}

impl map_slot_type_Scope_ptr_c694 {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_Scope_ptr_2fdb { &raw const *self as *mut pair_Scope_ptr_2fdb }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut *mut Scope { &raw const *self as *mut *mut Scope }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_string_view_Binding_ptr {
    pub value: pair_const_string_view_Binding_ptr,
}

impl map_slot_type_string_view_Binding_ptr {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_string_view_Binding_ptr {
        &raw const *self as *mut pair_string_view_Binding_ptr
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut string_view { &raw const *self as *mut string_view }
}

impl map_slot_type_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(__Cr_pair_const_Node_ptr_Node_ptr_7c215) } }
}

impl map_slot_type_Scope_ptr_c694 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_Scope_ptr_e19f) } }
}

impl map_slot_type_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_string_view_Binding_ptr) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_const_Node_ptr_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_Scope_ptr_17e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_string_view_Binding_ptr {
    pub _empty: u8,
}

impl map_slot_policy_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_const_Node_ptr_Node_ptr) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_const_Node_ptr_Node_ptr::new());
    }
}

impl map_slot_policy_Scope_ptr_17e0 {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_Scope_ptr_c694) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_Scope_ptr_c694::new());
    }
}

impl map_slot_policy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_string_view_Binding_ptr) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_string_view_Binding_ptr::new());
    }
}

impl map_slot_policy_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn construct_c03c(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        args: *const *mut Node,
        args_4: *mut *mut Node,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_const_Node_ptr_Node_ptr::value {
            allocator_traits_1e53::construct_0cee(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_1e53::construct_fb93(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl map_slot_policy_Scope_ptr_17e0 {
    #[inline]
    pub unsafe fn construct_69f9(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type_Scope_ptr_c694,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_Scope_ptr_ref,
        args_5: *mut tuple,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_Scope_ptr_59e8::value {
            allocator_traits_d7cb::construct_d963(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits_d7cb::construct_a498(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl map_slot_policy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn construct_353b(
        alloc_: *mut allocator_f0e1,
        slot: *mut map_slot_type_string_view_Binding_ptr,
        args: *const string_view,
        args_4: *mut *mut Binding,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_string_view_Binding_ptr::value {
            allocator_traits_ac9c::construct_a425(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_ac9c::construct_16d4(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl map_slot_policy_Scope_ptr_17e0 {
    #[inline]
    pub unsafe fn destroy_2987(alloc_: *mut allocator_8b30, slot: *mut map_slot_type_Scope_ptr_c694) -> false_type {
        if IsLayoutCompatible_Scope_ptr_59e8::value {
            allocator_traits_d7cb::destroy_f68f(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits_d7cb::destroy_766b(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial_9c46()
    }
}

impl map_slot_policy_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn transfer_a1ae(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        new_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        old_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder_pair_const_Node_ptr_Node_ptr(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<__Cr_pair_const_Node_ptr_Node_ptr_7c215>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_const_Node_ptr_Node_ptr::value {
            allocator_traits_1e53::construct_269f(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits_1e53::construct_41ed(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

impl map_slot_policy_Scope_ptr_17e0 {
    #[inline]
    pub unsafe fn transfer_9dfc(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type_Scope_ptr_c694,
        old_slot: *mut map_slot_type_Scope_ptr_c694,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_97821() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder_cbaf(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_Scope_ptr_e19f>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_Scope_ptr_59e8::value {
            allocator_traits_d7cb::construct_aa08(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits_d7cb::construct_b493(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_2987(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn transfer_2377(
        alloc_: *mut allocator_f0e1,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            memcpy(
                launder_9259(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_string_view_Binding_ptr>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_string_view_Binding_ptr::value {
            allocator_traits_ac9c::construct_f9a2(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits_ac9c::construct_c811(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

// Variadic arguments hash function that ignore the rest of the arguments.
// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashElement_Hash_1_0_87fa2 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashElement_Hash_1_0_fd2cf {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashElement_Hash_1_0_543a9 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashElement_Hash_1_0_638e7 {
    pub seed: usize,
}

impl container_internal_HashElement_Hash_1_0_87fa2 {
    #[inline]
    pub unsafe fn new(h: HashEq_const_Binding_ptr_Hash, s: usize) -> Self { Self { seed: s } }
}

impl container_internal_HashElement_Hash_1_0_fd2cf {
    #[inline]
    pub unsafe fn new(h: HashEq_const_Node_ptr_Hash, s: usize) -> Self { Self { seed: s } }
}

impl container_internal_HashElement_Hash_1_0_543a9 {
    #[inline]
    pub unsafe fn new(h: HashEq_Binding_ptr_Hash, s: usize) -> Self { Self { seed: s } }
}

impl container_internal_HashElement_Hash_1_0_638e7 {
    #[inline]
    pub unsafe fn new(h: HashEq_Scope_ptr_Hash, s: usize) -> Self { Self { seed: s } }
}

impl container_internal_HashElement_Hash_1_0_87fa2 {
    #[inline]
    pub unsafe fn call_d794(this: *const Self, key: *const Binding, p2: *mut *const Binding) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_const_Binding_ptr(
            *(this as *const HashEq_const_Binding_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_const_Binding_ptr(this: *const Self, key: *const Binding) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_const_Binding_ptr(
            *(this as *const HashEq_const_Binding_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_Binding_ptr(this: *const Self, key: *mut Binding) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_Binding_ptr_Hash_ref_Binding_ptr_ref_usize_const_402_9d187(
            *(this as *const HashEq_const_Binding_ptr_Hash),
            key,
            (*this).seed,
        )
    }
}

impl container_internal_HashElement_Hash_1_0_fd2cf {
    #[inline]
    pub unsafe fn call_const_Node_ptr_Node_ptr_ref(this: *const Self, key: *const Node, p2: *mut *const Node) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_const_Node_ptr(
            *(this as *const HashEq_const_Node_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_const_Node_ptr_7b54(
        this: *const Self,
        key: *const Node,
        p2: *const *const Node,
        p3: *mut *mut Node,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_const_Node_ptr(
            *(this as *const HashEq_const_Node_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_const_Node_ptr(this: *const Self, key: *const Node) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_const_Node_ptr(
            *(this as *const HashEq_const_Node_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_Identifier_ptr(this: *const Self, key: *mut Identifier) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Identifier_ptr(
            *(this as *const HashEq_const_Node_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_Node_ptr(this: *const Self, key: *mut Node) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Node_ptr(*(this as *const HashEq_const_Node_ptr_Hash), key, (*this).seed)
    }
}

impl container_internal_HashElement_Hash_1_0_543a9 {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr_ref(
        this: *const Self,
        key: *mut Binding,
        p2: *mut *mut Binding,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_Binding_ptr_Hash_ref_Binding_ptr_ref_usize_const_402_46b6b(
            *(this as *const HashEq_Binding_ptr_Hash),
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_Binding_ptr(this: *const Self, key: *mut Binding) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_Binding_ptr_Hash_ref_Binding_ptr_ref_usize_const_402_46b6b(
            *(this as *const HashEq_Binding_ptr_Hash),
            key,
            (*this).seed,
        )
    }
}

impl container_internal_HashElement_Hash_1_0_638e7 {
    #[inline]
    pub unsafe fn call_Scope_ptr_f4a8(
        this: *const Self,
        key: *mut Scope,
        p2: *const *mut Scope,
        p3: *mut flat_hash_set_string_view_8258,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Scope_ptr(*(this as *const HashEq_Scope_ptr_Hash), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_Scope_ptr(this: *const Self, key: *mut Scope) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Scope_ptr(*(this as *const HashEq_Scope_ptr_Hash), key, (*this).seed)
    }
}

impl HashElement_StringHash_1_0 {
    #[inline]
    pub unsafe fn call_string_view_969c(
        this: *const Self,
        key: string_view,
        p2: *const string_view,
        p3: *mut *mut Binding,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string_view(*(this as *const StringHash), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_view_string_view_ref(this: *const Self, key: string_view, p2: *mut string_view) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string_view(*(this as *const StringHash), key, (*this).seed)
    }
}

// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashKey_Hash_Binding_ptr_1_0_28521 {
    pub key: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_Node_ptr_1_0 {
    pub key: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb {
    pub key: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_Scope_ptr_1_0 {
    pub key: *mut Scope,
}

impl container_internal_HashKey_Hash_Binding_ptr_1_0_28521 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        container_internal_HashElement_Hash_1_0_87fa2::call_Binding_ptr(
            &container_internal_HashElement_Hash_1_0_87fa2::new(*(this as *const HashEq_const_Binding_ptr_Hash), seed),
            (*this).key,
        )
    }
}

impl HashKey_Hash_Node_ptr_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        container_internal_HashElement_Hash_1_0_fd2cf::call_Node_ptr(
            &container_internal_HashElement_Hash_1_0_fd2cf::new(*(this as *const HashEq_const_Node_ptr_Hash), seed),
            (*this).key,
        )
    }
}

impl container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        container_internal_HashElement_Hash_1_0_543a9::call_Binding_ptr(
            &container_internal_HashElement_Hash_1_0_543a9::new(*(this as *const HashEq_Binding_ptr_Hash), seed),
            (*this).key,
        )
    }
}

impl HashKey_Hash_Scope_ptr_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        container_internal_HashElement_Hash_1_0_638e7::call_Scope_ptr(
            &container_internal_HashElement_Hash_1_0_638e7::new(*(this as *const HashEq_Scope_ptr_Hash), seed),
            (*this).key,
        )
    }
}

impl container_internal_HashKey_Hash_Binding_ptr_1_0_28521 {
    // Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_Node_ptr_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_Scope_ptr_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

// Variadic arguments equality function that ignore the rest of the arguments.
// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_EqualElement_Binding_ptr_Eq_12aac {
    pub rhs: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_EqualElement_Binding_ptr_Eq_ead08 {
    pub rhs: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_Identifier_ptr_Eq {
    pub rhs: *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_Node_ptr_Eq {
    pub rhs: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_Scope_ptr_Eq {
    pub rhs: *mut Scope,
}

impl container_internal_EqualElement_Binding_ptr_Eq_12aac {
    #[inline]
    pub unsafe fn call_fa2b(this: *const Self, lhs: *const Binding, p2: *mut *const Binding) -> bool {
        (*(this as *const HashEq_const_Binding_ptr_Eq)).call_const_Binding_ptr_Binding_ptr(lhs, (*this).rhs)
    }
}

impl container_internal_EqualElement_Binding_ptr_Eq_ead08 {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr_ref(
        this: *const Self,
        lhs: *mut Binding,
        p2: *mut *mut Binding,
    ) -> bool {
        (*(this as *const HashEq_Binding_ptr_Eq)).call_Binding_ptr_Binding_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_Identifier_ptr_Eq {
    #[inline]
    pub unsafe fn call_const_Node_ptr_Node_ptr_ref(this: *const Self, lhs: *const Node, p2: *mut *const Node) -> bool {
        (*(this as *const HashEq_const_Node_ptr_Eq)).call_const_Node_ptr_Identifier_ptr(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn call_const_Node_ptr_4fce(
        this: *const Self,
        lhs: *const Node,
        p2: *const *const Node,
        p3: *mut *mut Node,
    ) -> bool {
        (*(this as *const HashEq_const_Node_ptr_Eq)).call_const_Node_ptr_Identifier_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_Node_ptr_Eq {
    #[inline]
    pub unsafe fn call_const_Node_ptr_Node_ptr_ref(this: *const Self, lhs: *const Node, p2: *mut *const Node) -> bool {
        (*(this as *const HashEq_const_Node_ptr_Eq)).call_const_Node_ptr_Node_ptr(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn call_const_Node_ptr_b4f5(
        this: *const Self,
        lhs: *const Node,
        p2: *const *const Node,
        p3: *mut *mut Node,
    ) -> bool {
        (*(this as *const HashEq_const_Node_ptr_Eq)).call_const_Node_ptr_Node_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_Scope_ptr_Eq {
    #[inline]
    pub unsafe fn call_Scope_ptr_21f4(
        this: *const Self,
        lhs: *mut Scope,
        p2: *const *mut Scope,
        p3: *mut flat_hash_set_string_view_8258,
    ) -> bool {
        (*(this as *const HashEq_Scope_ptr_Eq)).call_Scope_ptr_Scope_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_string_StringEq {
    #[inline]
    pub unsafe fn call_string_view_string_view_ref(this: *const Self, lhs: string_view, p2: *mut string_view) -> bool {
        let a_2 = string::to_string_view((*this).rhs);
        (*(this as *const StringEq)).call(lhs, a_2)
    }
}

impl EqualElement_string_view_StringEq {
    #[inline]
    pub unsafe fn call_string_view_c9b3(
        mut self,
        lhs: string_view,
        p2: *const string_view,
        p3: *mut *mut Binding,
    ) -> bool {
        (*(&raw mut self as *const StringEq)).call(lhs, self.rhs)
    }

    #[inline]
    pub unsafe fn call_string_view_string_view_ref(mut self, lhs: string_view, p2: *mut string_view) -> bool {
        (*(&raw mut self as *const StringEq)).call(lhs, self.rhs)
    }
}

// Type erased function to apply `Fn` to data inside of the `slot`.
// The data is expected to have type `T`.
pub unsafe fn TypeErasedApplyToSlotFn_Hash_const_Binding_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_const_Binding_ptr_Hash;
    container_internal_HashElement_Hash_1_0_87fa2::call_const_Binding_ptr(
        &container_internal_HashElement_Hash_1_0_87fa2::new(*f, seed),
        *(slot as *const *const Binding),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_const_Node_ptr_Hash;
    container_internal_HashElement_Hash_1_0_fd2cf::call_const_Node_ptr(
        &container_internal_HashElement_Hash_1_0_fd2cf::new(*f, seed),
        *(slot as *const *const Node),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_Binding_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Binding_ptr_Hash;
    container_internal_HashElement_Hash_1_0_543a9::call_Binding_ptr(
        &container_internal_HashElement_Hash_1_0_543a9::new(*f, seed),
        *(slot as *const *mut Binding),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_Scope_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Scope_ptr_Hash;
    container_internal_HashElement_Hash_1_0_638e7::call_Scope_ptr(
        &container_internal_HashElement_Hash_1_0_638e7::new(*f, seed),
        *(slot as *const *mut Scope),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_StringHash_string_view_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const StringHash;
    HashElement_StringHash_1_0::call_string_view(
        &HashElement_StringHash_1_0::new(*f, seed),
        *(slot as *const string_view),
    )
}
