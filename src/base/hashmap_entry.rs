// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap-entry.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BitField_bool_31_1, BitField_u32_0_31, base_kShift_185f4, base_kShift_b0fcb};
use crate::src::base::flags::Flags;
use crate::src::handles::handles::Handle;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::Union_Map_PropertyCell_1f90;

/// Marker type for hashmaps without a value (i.e. hashsets). These won't
/// allocate space for the value in the entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoHashMapValue {
    pub _empty: u8,
}

/// HashMap entries are (key, value, hash) triplets, with a boolean indicating if
/// they are an empty entry. Some clients may not need to use the value slot
/// (e.g. implementers of sets, where the key is the value), in which case they
/// should use NoHashMapValue.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry<Key, Value> {
    pub key: Key,
    pub value: Value,
    pub hash_and_exists_: u32,
}

impl<Key: Copy, T: Copy> TemplateHashMapEntry<Key, *mut T> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).hash_and_exists_ = (*p1).hash_and_exists_;
        this
    }

    #[inline]
    pub unsafe fn base_hash_const_fe6b5(this: *const Self) -> u32 {
        BitField_u32_0_31::base_decode_u32_f0a0f::<{ BitField_u32_0_31::base_kMask_845df }, { base_kShift_185f4 }>(
            (*this).hash_and_exists_,
        )
    }

    #[inline]
    pub unsafe fn base_exists_const_bc8f1(this: *const Self) -> bool {
        BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>((*this).hash_and_exists_)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).hash_and_exists_ = BitField_bool_31_1::update_u32_bool::<
            { BitField_bool_31_1::base_kMask_689f1 },
            { base_kShift_b0fcb },
        >((*this).hash_and_exists_, false);
    }
}

pub type TemplateHashMapEntry_Handle_Name_i32 = TemplateHashMapEntry<Handle<Name>, i32>;

pub type TemplateHashMapEntry_d008 = TemplateHashMapEntry<Handle<Union_Map_PropertyCell_1f90>, Flags<u32, u32>>;

pub type TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 =
    TemplateHashMapEntry<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>, u32>;

impl<Key: Copy, Value: Copy> TemplateHashMapEntry<Key, Value> {
    #[inline]
    pub unsafe fn new(key: Key, value: Value, hash: u32) -> Self {
        Self {
            key,
            value,
            hash_and_exists_: BitField_u32_0_31::base_encode_u32_83011::<
                { BitField_u32_0_31::base_kMax_03cf6 },
                { base_kShift_185f4 },
            >(hash)
                | BitField_bool_31_1::base_encode_bool_2f93b::<{ base_kShift_b0fcb }>(true),
        }
    }

    #[inline]
    pub unsafe fn base_hash_const_e18a9(self) -> u32 {
        BitField_u32_0_31::base_decode_u32_f0a0f::<{ BitField_u32_0_31::base_kMask_845df }, { base_kShift_185f4 }>(
            self.hash_and_exists_,
        )
    }

    #[inline]
    pub unsafe fn base_exists_const_34f51(self) -> bool {
        BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>(self.hash_and_exists_)
    }
}

pub const kHashValueMask: u32 = BitField_u32_0_31::base_kMax_03cf6;

/// Specialization for no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_5d08 {
    pub key: *const AstRawString,
    pub hash_and_exists_: u32,
}

impl TemplateHashMapEntry_5d08 {
    /// Value in union with key to not take up space.
    #[inline(always)]
    pub unsafe fn value(&self) -> *mut NoHashMapValue { &raw const *self as *mut NoHashMapValue }
}

impl TemplateHashMapEntry_5d08 {
    #[inline]
    pub unsafe fn new(key: *const AstRawString, value: NoHashMapValue, hash: u32) -> Self {
        Self {
            key,
            hash_and_exists_: BitField_u32_0_31::base_encode_u32_83011::<
                { BitField_u32_0_31::base_kMax_03cf6 },
                { base_kShift_185f4 },
            >(hash)
                | BitField_bool_31_1::base_encode_bool_2f93b::<{ base_kShift_b0fcb }>(true),
        }
    }

    pub const kHashValueMask: u32 = BitField_u32_0_31::base_kMax_03cf6;

    #[inline]
    pub unsafe fn hash(self) -> u32 {
        BitField_u32_0_31::base_decode_u32_f0a0f::<{ BitField_u32_0_31::base_kMask_845df }, { base_kShift_185f4 }>(
            self.hash_and_exists_,
        )
    }

    #[inline]
    pub unsafe fn exists(self) -> bool {
        BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>(self.hash_and_exists_)
    }
}
