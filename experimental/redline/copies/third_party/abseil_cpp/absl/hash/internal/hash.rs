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
// File: hash.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/hash/internal/hash.h

use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Binding_ptr_Hash, HashEq_Scope_ptr_Hash, HashEq_const_Binding_ptr_Hash, HashEq_const_Node_ptr_Hash,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    HashStateBase_MixingHashState, HashWithSeed, MixingHashState,
};

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_Hash_const_Binding_ptr(
        self,
        hasher: HashEq_const_Binding_ptr_Hash,
        value: *const Binding,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_const_Binding_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_internal_hash_Hash_Binding_ptr_Hash_ref_Binding_ptr_ref_usize_const_402_9d187(
        self,
        hasher: HashEq_const_Binding_ptr_Hash,
        value: *mut Binding,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Binding_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_const_Node_ptr(
        self,
        hasher: HashEq_const_Node_ptr_Hash,
        value: *const Node,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_const_Node_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Identifier_ptr(
        self,
        hasher: HashEq_const_Node_ptr_Hash,
        value: *mut Identifier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Identifier_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Node_ptr(self, hasher: HashEq_const_Node_ptr_Hash, value: *mut Node, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Node_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_internal_hash_Hash_Binding_ptr_Hash_ref_Binding_ptr_ref_usize_const_402_46b6b(
        self,
        hasher: HashEq_Binding_ptr_Hash,
        value: *mut Binding,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Binding_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_Scope_ptr(self, hasher: HashEq_Scope_ptr_Hash, value: *mut Scope, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Scope_ptr(value, seed)
    }

    #[inline]
    pub unsafe fn hash_4a1d(self, hasher: Hash_const_Binding_ptr, value: *const Binding, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_const_Binding_ptr)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_6f45(self, hasher: Hash_const_Node_ptr, value: *const Node, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_const_Node_ptr)).hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_8b9c(self, hasher: Hash_const_Scope_ptr, value: *const Scope, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(&raw const hasher as *const HashImpl_const_Scope_ptr)).hash_with_seed(value, seed)
    }
}

// AbslHashValue() for hashing pointers
pub unsafe fn AbslHashValue_MixingHashState_1985(hash_state: MixingHashState, ptr: *const Binding) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

pub unsafe fn AbslHashValue_MixingHashState_const_Node_ptr(
    hash_state: MixingHashState,
    ptr: *const Node,
) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

pub unsafe fn AbslHashValue_MixingHashState_const_Scope_ptr(
    hash_state: MixingHashState,
    ptr: *const Scope,
) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase_MixingHashState::combine_usize(hash_state, &raw const v)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSelect_HashValueProbe_const_Scope_ptr {
    pub _empty: u8,
}

impl HashSelect_HashValueProbe_const_Binding_ptr {
    // The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    // be a dependent type.
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const Binding) -> MixingHashState {
        AbslHashValue_MixingHashState_1985(state, value)
    }
}

impl HashSelect_HashValueProbe_const_Node_ptr {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const Node) -> MixingHashState {
        AbslHashValue_MixingHashState_const_Node_ptr(state, value)
    }
}

impl HashSelect_HashValueProbe_const_Scope_ptr {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: *const Scope) -> MixingHashState {
        AbslHashValue_MixingHashState_const_Scope_ptr(state, value)
    }
}

impl MixingHashState {
    #[inline]
    pub unsafe fn hash_with_seed_const_Binding_ptr_0(value: *const Binding, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_const_Binding_ptr(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_const_Node_ptr_0(value: *const Node, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_const_Node_ptr(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_const_Scope_ptr_0(value: *const Scope, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_const_Scope_ptr(Self::new(seed), value).state_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashImpl_const_Scope_ptr {
    pub _empty: u8,
}

impl HashImpl_const_Binding_ptr {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const Binding, seed: usize) -> usize {
        MixingHashState::hash_with_seed_const_Binding_ptr_0(value, seed)
    }
}

impl HashImpl_const_Node_ptr {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const Node, seed: usize) -> usize {
        MixingHashState::hash_with_seed_const_Node_ptr_0(value, seed)
    }
}

impl HashImpl_const_Scope_ptr {
    #[inline]
    pub unsafe fn hash_with_seed(self, value: *const Scope, seed: usize) -> usize {
        MixingHashState::hash_with_seed_const_Scope_ptr_0(value, seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hash_const_Scope_ptr {
    pub _empty: u8,
}

impl HashStateBase_MixingHashState {
    pub unsafe fn combine_const_Binding_ptr(state: MixingHashState, value: *const Binding) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_const_Binding_ptr::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_const_Node_ptr(state: MixingHashState, value: *const Node) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_const_Node_ptr::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_const_Scope_ptr(state: MixingHashState, value: *const Scope) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe_const_Scope_ptr::Invoke_MixingHashState(state, value))
    }
}
