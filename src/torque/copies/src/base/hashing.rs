// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::base::hashing::{Hasher, hash, hash_pair_usize_Symbol_ptr};
use crate::src::torque::earley_parser::{Item, Rule, Symbol, hash_value};
use crate::src::torque::types::{
    BuiltinPointerType, Type, UnionType, hash_value_BuiltinPointerType_ref, hash_value_vector_const_Type_ptr_ref,
};

impl Hasher {
    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn Combine_const_Rule_ptr_usize_usize_usize(
        ts: *const Rule,
        ts_2: *const usize,
        ts_3: *const usize,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher: Self = Self::new();
        Self::base_Add_T_128_02531::<Rule>(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_const_Type_ptr(ts: usize, ts_2: *const *const Type) -> usize {
        let mut hasher: Self = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::base_Add_T_128_02531::<Type>(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_Symbol_ptr(ts: usize, ts_2: *const *mut Symbol) -> usize {
        let mut hasher: Self = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::base_Add_T_128_32fbd::<Symbol>(&raw mut hasher, *ts_2);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_usize_Symbol_ptr(v: *const pair<usize, *mut Symbol>) -> usize {
    Hasher::Combine_usize_Symbol_ptr((*v).first, &raw const (*v).second)
}

impl hash_pair_usize_Symbol_ptr {
    #[inline(always)]
    pub unsafe fn call_pair_usize_Symbol_ptr_ref(self, v: *const pair<usize, *mut Symbol>) -> usize {
        hash_value_usize_Symbol_ptr(v)
    }
}

impl hash<vector_const_Type_ptr> {
    #[inline(always)]
    pub unsafe fn call_vector_const_Type_ptr_ref(self, v: *const vector_const_Type_ptr) -> usize {
        hash_value_vector_const_Type_ptr_ref(v)
    }
}

impl hash<BuiltinPointerType> {
    #[inline(always)]
    pub unsafe fn call_BuiltinPointerType_ref(self, v: *const BuiltinPointerType) -> usize {
        hash_value_BuiltinPointerType_ref(v)
    }
}

impl hash<Item> {
    #[inline(always)]
    pub unsafe fn call_Item_ref(self, v: *const Item) -> usize { hash_value(v) }
}

impl hash<UnionType> {
    #[inline(always)]
    pub unsafe fn call_UnionType_ref(self, v: *const UnionType) -> usize { crate::src::torque::types::hash_value(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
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
