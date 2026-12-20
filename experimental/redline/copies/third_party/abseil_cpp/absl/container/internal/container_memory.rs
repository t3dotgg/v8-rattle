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
use crate::lib::__memory::allocator::{allocator, allocator_8b30, allocator_pair_const_Node_ptr_Node_ptr};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__new::launder::launder;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair, pair_const_string_view_Binding_ptr};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::value_;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_string_view, flat_hash_set_string_view_8258,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Identifier_ptr_Eq, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    HashElement_StringHash_1_0, HashKey_Hash_Node_ptr_1_0, HashKey_Hash_Scope_ptr_1_0, IsDestructionTrivial,
    PairConstFirst, container_internal_HashElement_Hash_1_0_543a9, container_internal_HashElement_Hash_1_0_638e7,
    container_internal_HashElement_Hash_1_0_87fa2, container_internal_HashElement_Hash_1_0_fd2cf,
    container_internal_HashKey_Hash_Binding_ptr_1_0_28521, container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb,
    map_slot_policy, map_slot_policy_string_view_Binding_ptr, map_slot_type, map_slot_type_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, raw_hash_set_FlatHashSetPolicy_string_view_iterator,
    raw_hash_set_f1e5_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashWithSeed;

/// A helper function for implementing apply() in map policies.
pub unsafe fn DecomposePair_9735(f: *mut EqualElement_Identifier_ptr_Eq, p: *mut pair<*const Node, *mut Node>) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_Identifier_ptr_Eq::call_const_Node_ptr_4fce(
        f,
        *PairConstFirst::<*const Node, *mut Node>(p),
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
        *PairConstFirst::<basic_string_view<i8, char_traits_i8>, *mut Binding>(p),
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
        *PairConstFirst::<basic_string_view<i8, char_traits_i8>, *mut Binding>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn DecomposeValue_46fb(f: *mut EqualElement_Identifier_ptr_Eq, arg: *mut *const Node) -> bool {
    let key = arg as *const *const Node;
    EqualElement_Identifier_ptr_Eq::call_const_Node_ptr_Node_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_95b1(
    f: *mut EqualElement_string_StringEq,
    arg: *mut basic_string_view<i8, char_traits_i8>,
) -> bool {
    let key = arg as *const basic_string_view<i8, char_traits_i8>;
    EqualElement_string_StringEq::container_internal_call_string_view_string_view_ref_string_view_ref_string_view_ref_const_616_8f75f(f, *key, arg)
}

pub unsafe fn DecomposeValue_b818(
    f: EqualElement_string_view_StringEq,
    arg: *mut basic_string_view<i8, char_traits_i8>,
) -> bool {
    let key = arg as *const basic_string_view<i8, char_traits_i8>;
    f.container_internal_call_string_view_string_view_ref_string_view_ref_string_view_ref_const_616_0f1a1(*key, arg)
}

pub unsafe fn DecomposeValue_f05f(
    f: *mut HashElement_StringHash_1_0,
    arg: *mut basic_string_view<i8, char_traits_i8>,
) -> usize {
    let key = arg as *const basic_string_view<i8, char_traits_i8>;
    HashElement_StringHash_1_0::call_string_view_string_view_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_416f(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Binding>>,
    arg: *const *mut Binding,
) -> pair<raw_hash_set_f1e5_iterator, bool> {
    let key = arg;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<*const Binding>>::call_Binding_ptr_Binding_ptr_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_Node_ptr_ref(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Node>>,
    arg: *const *mut Node,
) -> pair<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool> {
    let key = arg;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<*const Node>>::call_Node_ptr_Node_ptr_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_Binding_ptr(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut Binding>>,
    arg: *mut *mut Binding,
) -> pair<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool> {
    let key = arg as *const *mut Binding;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<*mut Binding>>::call_Binding_ptr_Binding_ptr(f, key, arg)
}

pub unsafe fn DecomposeValue_b853(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_string_view>,
    arg: *const basic_string_view<i8, char_traits_i8>,
) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
    let key = arg;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy_string_view>::call_string_view_string_view_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_string_view(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_string_view>,
    arg: *mut basic_string_view<i8, char_traits_i8>,
) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
    let key = arg as *const basic_string_view<i8, char_traits_i8>;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy_string_view>::call_string_view_string_view(f, key, arg)
}

impl map_slot_policy<*const Node, *mut Node> {
    #[inline]
    pub unsafe fn construct_c03c(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        slot: *mut map_slot_type<*const Node, *mut Node>,
        args: *const *mut Node,
        args_4: *mut *mut Node,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator_pair_const_Node_ptr_Node_ptr>::__Cr_construct_T_T_T_T_361_fe031::<Node, Node>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits::<allocator_pair_const_Node_ptr_Node_ptr>::__Cr_construct_T_T_T_T_361_fe031::<Node, Node>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }

    #[inline]
    pub unsafe fn transfer_a1ae(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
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
        if value_ {
            allocator_traits::<allocator_pair_const_Node_ptr_Node_ptr>::__Cr_construct_T_T_T_361_17111::<
                allocator_pair_const_Node_ptr_Node_ptr,
                pair<*const Node, *mut Node>,
            >(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator_pair_const_Node_ptr_Node_ptr>::__Cr_construct_T_T_T_361_17111::<
                allocator_pair_const_Node_ptr_Node_ptr,
                pair<*const Node, *mut Node>,
            >(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

impl map_slot_policy<*mut Scope, flat_hash_set_string_view_8258> {
    #[inline]
    pub unsafe fn construct_69f9(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const *mut Scope>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator_8b30>::construct_allocator_8b30_ref_T_piecewise_construct_t_ref_(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
                *args_5,
            );
        } else {
            allocator_traits::<allocator_8b30>::construct_allocator_8b30_ref_T_piecewise_construct_t_ref_(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
                *args_5,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_2987(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator_8b30>::destroy_allocator_8b30_ref(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator_8b30>::destroy_allocator_8b30_ref(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn transfer_9dfc(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        old_slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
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
                launder::<*mut pair<*mut Scope, flat_hash_set_string_view_8258>>(&raw mut (*new_slot).value)
                    as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*mut Scope, flat_hash_set_string_view_8258>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator_8b30>::construct_allocator_8b30_ref_T_T_361(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator_8b30>::construct_allocator_8b30_ref_T_T_361(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_2987(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn transfer_2377(
        alloc_: *mut allocator<pair_const_string_view_Binding_ptr>,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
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
                launder::<*mut pair_const_string_view_Binding_ptr>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_string_view_Binding_ptr>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<pair_const_string_view_Binding_ptr>>::__Cr_construct_T_T_T_361_5c3b5::<
                allocator<pair_const_string_view_Binding_ptr>,
                pair_const_string_view_Binding_ptr,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair_const_string_view_Binding_ptr>>::__Cr_construct_T_T_T_361_5c3b5::<
                allocator<pair_const_string_view_Binding_ptr>,
                pair_const_string_view_Binding_ptr,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

impl container_internal_HashElement_Hash_1_0_fd2cf {
    #[inline]
    pub unsafe fn call_Identifier_ptr(this: *const Self, key: *mut Identifier) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Identifier_ptr(
            HashEq_Hash::<*const Node> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_StringHash_1_0 {
    #[inline]
    pub unsafe fn call_string_view_969c(
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        p2: *const basic_string_view<i8, char_traits_i8>,
        p3: *mut *mut Binding,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string_view(StringHash { _empty: 0 }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_view_string_view_ref(
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string_view(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl container_internal_HashKey_Hash_Binding_ptr_1_0_28521 {
    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_03636(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_0d767(data as *const Self, seed)
    }
}

impl HashKey_Hash_Node_ptr_1_0 {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_eecc2(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_0d767(data as *const Self, seed)
    }
}

impl container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_eac3d(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_0d767(data as *const Self, seed)
    }
}

impl HashKey_Hash_Scope_ptr_1_0 {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_80d09(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_0d767(data as *const Self, seed)
    }
}

impl EqualElement_Identifier_ptr_Eq {
    #[inline]
    pub unsafe fn call_const_Node_ptr_Node_ptr_ref(this: *const Self, lhs: *const Node, p2: *mut *const Node) -> bool {
        HashEq_Eq::<*const Node> { _empty: 0, _of: std::marker::PhantomData }
            .call_const_Node_ptr_Identifier_ptr(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn call_const_Node_ptr_4fce(
        this: *const Self,
        lhs: *const Node,
        p2: *const *const Node,
        p3: *mut *mut Node,
    ) -> bool {
        HashEq_Eq::<*const Node> { _empty: 0, _of: std::marker::PhantomData }
            .call_const_Node_ptr_Identifier_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_string_StringEq {
    #[inline]
    pub unsafe fn container_internal_call_string_view_string_view_ref_string_view_ref_string_view_ref_const_616_8f75f(
        this: *const Self,
        lhs: basic_string_view<i8, char_traits_i8>,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        StringEq { _empty: 0 }.call(lhs, <basic_string<i8>>::to_string_view((*this).rhs))
    }
}

impl EqualElement_string_view_StringEq {
    #[inline]
    pub unsafe fn call_string_view_c9b3(
        self,
        lhs: basic_string_view<i8, char_traits_i8>,
        p2: *const basic_string_view<i8, char_traits_i8>,
        p3: *mut *mut Binding,
    ) -> bool {
        StringEq { _empty: 0 }.call(lhs, self.rhs)
    }

    #[inline]
    pub unsafe fn container_internal_call_string_view_string_view_ref_string_view_ref_string_view_ref_const_616_0f1a1(
        self,
        lhs: basic_string_view<i8, char_traits_i8>,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        StringEq { _empty: 0 }.call(lhs, self.rhs)
    }
}

/// Type erased function to apply `Fn` to data inside of the `slot`.
/// The data is expected to have type `T`.
pub unsafe fn TypeErasedApplyToSlotFn_Hash_const_Binding_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Hash<*const Binding>;
    container_internal_HashElement_Hash_1_0_87fa2::container_internal_call_T_const_580_00277(
        &container_internal_HashElement_Hash_1_0_87fa2::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const *const Binding),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Hash<*const Node>;
    container_internal_HashElement_Hash_1_0_fd2cf::container_internal_call_T_const_580_00277(
        &container_internal_HashElement_Hash_1_0_fd2cf::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const *const Node),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_Binding_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Hash<*mut Binding>;
    container_internal_HashElement_Hash_1_0_543a9::container_internal_call_T_const_580_1f193::<Binding>(
        &container_internal_HashElement_Hash_1_0_543a9::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const *mut Binding),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_Scope_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Hash<*mut Scope>;
    container_internal_HashElement_Hash_1_0_638e7::container_internal_call_T_const_580_1f193::<Scope>(
        &container_internal_HashElement_Hash_1_0_638e7::container_internal_new_T_usize_0268f(*f, seed),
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
        &HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const basic_string_view<i8, char_traits_i8>),
    )
}
