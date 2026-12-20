// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::src::base::hashing::{Hasher, hash_value_usize};
use crate::src::torque::copies::lib::__utility::pair::pair_usize_Symbol_ptr;
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::earley_parser::{Item, Rule, Symbol, hash_value};
use crate::src::torque::types::{
    BuiltinPointerType, Type, UnionType, hash_value_BuiltinPointerType_ref, hash_value_vector_const_Type_ptr_ref,
};

impl Hasher {
    // Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn Add_const_Rule_ptr(this: *mut Self, t: *const Rule) -> *mut Self {
        Self::AddHash(this, hash_const_Rule_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_Type_ptr(this: *mut Self, t: *const Type) -> *mut Self {
        Self::AddHash(this, hash_const_Type_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_Symbol_ptr(this: *mut Self, t: *mut Symbol) -> *mut Self {
        Self::AddHash(this, hash_Symbol_ptr { _empty: 0 }.call(t))
    }

    // Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn Combine_const_Rule_ptr_usize_usize_usize(
        ts: *const Rule,
        ts_2: *const usize,
        ts_3: *const usize,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_const_Rule_ptr(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_const_Type_ptr(ts: usize, ts_2: *const *const Type) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_const_Type_ptr(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_Symbol_ptr(ts: usize, ts_2: *const *mut Symbol) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_Symbol_ptr(&raw mut hasher, *ts_2);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_const_Rule(v: *const Rule) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_const_Type(v: *const Type) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_Symbol(v: *mut Symbol) -> usize { hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_usize_Symbol_ptr(v: *const pair_usize_Symbol_ptr) -> usize {
    Hasher::Combine_usize_Symbol_ptr((*v).first, &raw const (*v).second)
}

// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Rule_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Type_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_pair_usize_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_vector_const_Type_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BuiltinPointerType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Item {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_UnionType {
    pub _empty: u8,
}

impl hash_const_Rule_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Rule) -> usize { hash_value_const_Rule(v) }
}

impl hash_const_Type_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Type) -> usize { hash_value_const_Type(v) }
}

impl hash_pair_usize_Symbol_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const pair_usize_Symbol_ptr) -> usize { hash_value_usize_Symbol_ptr(v) }
}

impl hash_vector_const_Type_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const vector_const_Type_ptr) -> usize { hash_value_vector_const_Type_ptr_ref(v) }
}

impl hash_BuiltinPointerType {
    #[inline(always)]
    pub unsafe fn call(self, v: *const BuiltinPointerType) -> usize { hash_value_BuiltinPointerType_ref(v) }
}

impl hash_Item {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Item) -> usize { hash_value(v) }
}

impl hash_Symbol_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut Symbol) -> usize { hash_value_Symbol(v) }
}

impl hash_UnionType {
    #[inline(always)]
    pub unsafe fn call(self, v: *const UnionType) -> usize { crate::src::torque::types::hash_value(v) }
}

// TODO(clemensb): Depending on the types in this template the compiler might
// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_const_Rule_ptr_usize_usize_usize(
    vs: *const Rule,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
) -> usize {
    Hasher::Combine_const_Rule_ptr_usize_usize_usize(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_const_Type_ptr(vs: usize, vs_2: *const *const Type) -> usize {
    Hasher::Combine_usize_const_Type_ptr(vs, vs_2)
}
