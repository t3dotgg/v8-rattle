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

use crate::test_::unittests::copies::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash_const_Regexp_ptr, Hash_const_State_ptr,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashWithSeed;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::regexp::Regexp;

// Supports heterogeneous lookup for pointers and smart pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_State_ptr_Hash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Regexp_ptr_Hash {
    pub _empty: u8,
}

impl HashEq_State_ptr_Hash {
    #[inline]
    pub unsafe fn hash_with_seed_State_ptr(self, ptr: *mut DFA_State, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_cf59(Hash_const_State_ptr { _empty: 0 }, HashEq_State_ptr::ToPtr(ptr), seed)
    }
}

impl HashEq_Regexp_ptr_Hash {
    #[inline]
    pub unsafe fn hash_with_seed_Regexp_ptr(self, ptr: *mut Regexp, seed: usize) -> usize {
        rt::zeroed!(HashWithSeed).hash_7bf7(Hash_const_Regexp_ptr { _empty: 0 }, HashEq_Regexp_ptr::ToPtr(ptr), seed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_State_ptr_Eq {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEq_Regexp_ptr_Eq {
    pub _empty: u8,
}

impl HashEq_State_ptr_Eq {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr(self, a: *mut DFA_State, b: *mut DFA_State) -> bool {
        HashEq_State_ptr::ToPtr(a) == HashEq_State_ptr::ToPtr(b)
    }
}

impl HashEq_Regexp_ptr_Eq {
    #[inline]
    pub unsafe fn call_Regexp_ptr_Regexp_ptr(self, a: *mut Regexp, b: *mut Regexp) -> bool {
        HashEq_Regexp_ptr::ToPtr(a) == HashEq_Regexp_ptr::ToPtr(b)
    }
}

impl HashEq_State_ptr {
    #[inline]
    pub unsafe fn ToPtr(ptr: *const DFA_State) -> *const DFA_State { ptr }
}

impl HashEq_Regexp_ptr {
    #[inline]
    pub unsafe fn ToPtr(ptr: *const Regexp) -> *const Regexp { ptr }
}
