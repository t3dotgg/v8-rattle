// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap-entry.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_31, BitFieldBool31, BitFieldU32_0_31};
use crate::src::base::flags::FlagsFooEnum;
use crate::src::handles::handles::Handle;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::UnionPropertyCell;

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
    pub hash_and_exists: u32,
}

impl<Key: Copy, T: Copy> TemplateHashMapEntry<Key, *mut T> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).hash_and_exists = (*p1).hash_and_exists;
        this
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 {
        BitFieldU32_0_31::decode_u32_3::<{ BitFieldU32_0_31::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>((*this).hash_and_exists)
    }

    #[inline]
    pub unsafe fn exists(this: *const Self) -> bool {
        BitFieldBool31::decode::<{ BitFieldBool31::MASK_BOOL }>((*this).hash_and_exists)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).hash_and_exists = BitFieldBool31::update::<{ BitFieldBool31::MASK_BOOL }, { BIT_FIELD_SHIFT_31 }, 0>(
            (*this).hash_and_exists,
            false,
        );
    }
}

pub type TemplateHashMapEntryName = TemplateHashMapEntry<Handle<Name>, i32>;

pub type TemplateHashMapEntryMap = TemplateHashMapEntry<Handle<UnionPropertyCell>, FlagsFooEnum>;

pub type TemplateHashMapEntrySharedFunctionInfo = TemplateHashMapEntry<Tagged<SharedFunctionInfo>, u32>;

impl<Key: Copy, Value: Copy> TemplateHashMapEntry<Key, Value> {
    #[inline]
    pub unsafe fn new(key: Key, value: Value, hash: u32) -> Self {
        Self {
            key,
            value,
            hash_and_exists: BitFieldU32_0_31::encode_u32::<{ BitFieldU32_0_31::MAX }, { BIT_FIELD_SHIFT_0 }>(hash)
                | BitFieldBool31::encode_bool::<{ BIT_FIELD_SHIFT_31 }>(true),
        }
    }

    #[inline]
    pub unsafe fn hash_2(self) -> u32 {
        BitFieldU32_0_31::decode_u32_3::<{ BitFieldU32_0_31::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(self.hash_and_exists)
    }

    #[inline]
    pub unsafe fn exists_2(self) -> bool {
        BitFieldBool31::decode::<{ BitFieldBool31::MASK_BOOL }>(self.hash_and_exists)
    }
}

pub const HASH_VALUE_MASK: u32 = BitFieldU32_0_31::MAX;

pub trait New<Key, Value>: Sized {
    unsafe fn new(key: Key, value: Value, hash: u32) -> Self;
}

impl<Key: Copy, Value: Copy> New<Key, Value> for TemplateHashMapEntry<Key, Value> {
    #[inline(always)]
    unsafe fn new(key: Key, value: Value, hash: u32) -> Self {
        TemplateHashMapEntry::<Key, Value>::new(key, value, hash)
    }
}

/// Specialization for no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntryAstRawString {
    pub key: *const AstRawString,
    pub hash_and_exists: u32,
}

impl TemplateHashMapEntryAstRawString {
    /// Value in union with key to not take up space.
    #[inline(always)]
    pub unsafe fn value(&self) -> *mut NoHashMapValue { &raw const self.key as *mut NoHashMapValue }
}

impl TemplateHashMapEntryAstRawString {
    #[inline]
    pub unsafe fn new(key: *const AstRawString, value: NoHashMapValue, hash: u32) -> Self {
        Self {
            key,
            hash_and_exists: BitFieldU32_0_31::encode_u32::<{ BitFieldU32_0_31::MAX }, { BIT_FIELD_SHIFT_0 }>(hash)
                | BitFieldBool31::encode_bool::<{ BIT_FIELD_SHIFT_31 }>(true),
        }
    }

    pub const HASH_VALUE_MASK: u32 = BitFieldU32_0_31::MAX;

    #[inline]
    pub unsafe fn hash(self) -> u32 {
        BitFieldU32_0_31::decode_u32_3::<{ BitFieldU32_0_31::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(self.hash_and_exists)
    }

    #[inline]
    pub unsafe fn exists(self) -> bool { BitFieldBool31::decode::<{ BitFieldBool31::MASK_BOOL }>(self.hash_and_exists) }
}

impl New<*const AstRawString, NoHashMapValue> for TemplateHashMapEntryAstRawString {
    #[inline(always)]
    unsafe fn new(key: *const AstRawString, value: NoHashMapValue, hash: u32) -> Self {
        TemplateHashMapEntryAstRawString::new(key, value, hash)
    }
}
