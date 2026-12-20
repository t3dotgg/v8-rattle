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
// Define the default Hash and Eq functions for SwissTable containers.
//
// std::hash<T> and std::equal_to<T> are not appropriate hash and equal
// functions for SwissTable containers. There are two reasons for this.
//
// SwissTable containers are power of 2 sized containers:
//
// This means they use the lower bits of the hash value to find the slot for
// each entry. The typical hash function for integral types is the identity.
// This is a very weak hash function for SwissTable and any power of 2 sized
// hashtable implementation which will lead to excessive collisions. For
// SwissTable we use murmur3 style mixing to reduce collisions to a minimum.
//
// SwissTable containers support heterogeneous lookup:
//
// In order to make heterogeneous lookup work, hash and equal functions must be
// polymorphic. At the same time they have to satisfy the same requirements the
// C++ standard imposes on hash functions and equality operators. That is:
//
//   if hash_default_eq<T>(a, b) returns true for any a and b of type T, then
//   hash_default_hash<T>(a) must equal hash_default_hash<T>(b)
//
// For SwissTable containers this requirement is relaxed to allow a and b of
// any and possibly different types. Note that like the standard the hash and
// equal functions are still bound to T. This is important because some type U
// can be hashed by/tested for equality differently depending on T. A notable
// example is `const char*`. `const char*` is treated as a c-style string when
// the hash function is hash<std::string> but as a pointer when the hash
// function is hash<void*>.
//
// From third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h

use crate::experimental::redline::copies::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash_const_Binding_ptr, Hash_const_Node_ptr, Hash_const_Scope_ptr,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashWithSeed;

// Supports heterogeneous lookup for pointers and smart pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_const_Binding_ptr_Hash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_const_Node_ptr_Hash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Binding_ptr_Hash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Scope_ptr_Hash {
    pub _empty: u8,
}

impl HashEq_const_Binding_ptr_Hash {
    #[inline]
    pub unsafe fn hash_with_seed_const_Binding_ptr(self, ptr: *const Binding, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_4a1d(
            Hash_const_Binding_ptr { _empty: 0 },
            HashEq_const_Binding_ptr::ToPtr(ptr),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Binding_ptr(self, ptr: *mut Binding, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_4a1d(
            Hash_const_Binding_ptr { _empty: 0 },
            HashEq_const_Binding_ptr::ToPtr(ptr),
            seed,
        )
    }
}

impl HashEq_const_Node_ptr_Hash {
    #[inline]
    pub unsafe fn hash_with_seed_const_Node_ptr(self, ptr: *const Node, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_6f45(Hash_const_Node_ptr { _empty: 0 }, HashEq_const_Node_ptr::ToPtr(ptr), seed)
    }

    #[inline]
    pub unsafe fn hash_with_seed_Identifier_ptr(self, ptr: *mut Identifier, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_6f45(
            Hash_const_Node_ptr { _empty: 0 },
            HashEq_const_Node_ptr::ToPtr(&raw const (*ptr).base.base),
            seed,
        )
    }

    #[inline]
    pub unsafe fn hash_with_seed_Node_ptr(self, ptr: *mut Node, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_6f45(Hash_const_Node_ptr { _empty: 0 }, HashEq_const_Node_ptr::ToPtr(ptr), seed)
    }
}

impl HashEq_Binding_ptr_Hash {
    #[inline]
    pub unsafe fn hash_with_seed_Binding_ptr(self, ptr: *mut Binding, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_4a1d(Hash_const_Binding_ptr { _empty: 0 }, HashEq_Binding_ptr::ToPtr(ptr), seed)
    }
}

impl HashEq_Scope_ptr_Hash {
    #[inline]
    pub unsafe fn hash_with_seed_Scope_ptr(self, ptr: *mut Scope, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_8b9c(Hash_const_Scope_ptr { _empty: 0 }, HashEq_Scope_ptr::ToPtr(ptr), seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_const_Binding_ptr_Eq {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_const_Node_ptr_Eq {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Binding_ptr_Eq {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Scope_ptr_Eq {
    pub _empty: u8,
}

impl HashEq_const_Binding_ptr_Eq {
    #[inline]
    pub unsafe fn call_const_Binding_ptr_Binding_ptr(self, a: *const Binding, b: *mut Binding) -> bool {
        HashEq_const_Binding_ptr::ToPtr(a) == HashEq_const_Binding_ptr::ToPtr(b)
    }
}

impl HashEq_const_Node_ptr_Eq {
    #[inline]
    pub unsafe fn call_const_Node_ptr_Identifier_ptr(self, a: *const Node, b: *mut Identifier) -> bool {
        HashEq_const_Node_ptr::ToPtr(a) == HashEq_const_Node_ptr::ToPtr(&raw const (*b).base.base)
    }

    #[inline]
    pub unsafe fn call_const_Node_ptr_Node_ptr(self, a: *const Node, b: *mut Node) -> bool {
        HashEq_const_Node_ptr::ToPtr(a) == HashEq_const_Node_ptr::ToPtr(b)
    }
}

impl HashEq_Binding_ptr_Eq {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr(self, a: *mut Binding, b: *mut Binding) -> bool {
        HashEq_Binding_ptr::ToPtr(a) == HashEq_Binding_ptr::ToPtr(b)
    }
}

impl HashEq_Scope_ptr_Eq {
    #[inline]
    pub unsafe fn call_Scope_ptr_Scope_ptr(self, a: *mut Scope, b: *mut Scope) -> bool {
        HashEq_Scope_ptr::ToPtr(a) == HashEq_Scope_ptr::ToPtr(b)
    }
}

impl HashEq_const_Binding_ptr {
    #[inline]
    pub unsafe fn ToPtr(ptr: *const Binding) -> *const Binding { ptr }
}

impl HashEq_const_Node_ptr {
    #[inline]
    pub unsafe fn ToPtr(ptr: *const Node) -> *const Node { ptr }
}

impl HashEq_Binding_ptr {
    #[inline]
    pub unsafe fn ToPtr(ptr: *const Binding) -> *const Binding { ptr }
}

impl HashEq_Scope_ptr {
    #[inline]
    pub unsafe fn ToPtr(ptr: *const Scope) -> *const Scope { ptr }
}
