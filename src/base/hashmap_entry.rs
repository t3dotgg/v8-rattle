// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap-entry.h

use crate::src::ast::ast::Literal;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BitField_bool_31_1, BitField_u32_0_31};
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::handles::handles::{Handle_7125, Handle_Name};
use crate::src::objects::tagged::Tagged_SharedFunctionInfo;

// Marker type for hashmaps without a value (i.e. hashsets). These won't
// allocate space for the value in the entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoHashMapValue {
    pub _empty: u8,
}

// HashMap entries are (key, value, hash) triplets, with a boolean indicating if
// they are an empty entry. Some clients may not need to use the value slot
// (e.g. implementers of sets, where the key is the value), in which case they
// should use NoHashMapValue.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_isize_u32 {
    pub key: isize,
    pub value: u32,
    pub hash_and_exists_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_usize_u32 {
    pub key: usize,
    pub value: u32,
    pub hash_and_exists_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_usize_ObjectData_ptr {
    pub key: usize,
    pub value: *mut ObjectData,
    pub hash_and_exists_: u32,
}

impl TemplateHashMapEntry_usize_ObjectData_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).hash_and_exists_ = (*p1).hash_and_exists_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_Handle_Name_i32 {
    pub key: Handle_Name,
    pub value: i32,
    pub hash_and_exists_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_d008 {
    pub key: Handle_7125,
    pub value: Flags_DependencyGroup_u32,
    pub hash_and_exists_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_Literal_ptr_i32 {
    pub key: *mut Literal,
    pub value: i32,
    pub hash_and_exists_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
    pub key: Tagged_SharedFunctionInfo,
    pub value: u32,
    pub hash_and_exists_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_void_ptr_void_ptr {
    pub key: *mut rt::c_void,
    pub value: *mut rt::c_void,
    pub hash_and_exists_: u32,
}

impl TemplateHashMapEntry_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).hash_and_exists_ = (*p1).hash_and_exists_;
        this
    }
}

impl TemplateHashMapEntry_isize_u32 {
    #[inline]
    pub unsafe fn new(key: isize, value: u32, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_usize_u32 {
    #[inline]
    pub unsafe fn new(key: usize, value: u32, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_usize_ObjectData_ptr {
    #[inline]
    pub unsafe fn new(key: usize, value: *mut ObjectData, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_Handle_Name_i32 {
    #[inline]
    pub unsafe fn new(key: Handle_Name, value: i32, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_d008 {
    #[inline]
    pub unsafe fn new(key: Handle_7125, value: Flags_DependencyGroup_u32, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_Literal_ptr_i32 {
    #[inline]
    pub unsafe fn new(key: *mut Literal, value: i32, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
    #[inline]
    pub unsafe fn new(key: Tagged_SharedFunctionInfo, value: u32, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(key: *mut rt::c_void, value: *mut rt::c_void, hash: u32) -> Self {
        Self { key, value, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }
}

impl TemplateHashMapEntry_isize_u32 {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_usize_u32 {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_usize_ObjectData_ptr {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_Handle_Name_i32 {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_d008 {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_Literal_ptr_i32 {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_void_ptr_void_ptr {
    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;
}

impl TemplateHashMapEntry_isize_u32 {
    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_usize_u32 {
    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_usize_ObjectData_ptr {
    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 { BitField_u32_0_31::decode((*this).hash_and_exists_) }
}

impl TemplateHashMapEntry_Handle_Name_i32 {
    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_d008 {
    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_Literal_ptr_i32 {
    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 { BitField_u32_0_31::decode((*this).hash_and_exists_) }
}

impl TemplateHashMapEntry_isize_u32 {
    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_usize_u32 {
    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_usize_ObjectData_ptr {
    #[inline]
    pub unsafe fn exists(this: *const Self) -> bool { BitField_bool_31_1::decode((*this).hash_and_exists_) }
}

impl TemplateHashMapEntry_Handle_Name_i32 {
    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_d008 {
    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_Literal_ptr_i32 {
    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}

impl TemplateHashMapEntry_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn exists(this: *const Self) -> bool { BitField_bool_31_1::decode((*this).hash_and_exists_) }
}

impl TemplateHashMapEntry_usize_ObjectData_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).hash_and_exists_ = BitField_bool_31_1::update((*this).hash_and_exists_, false);
    }
}

impl TemplateHashMapEntry_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).hash_and_exists_ = BitField_bool_31_1::update((*this).hash_and_exists_, false);
    }
}

// Specialization for no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapEntry_5d08 {
    pub key: *const AstRawString,
    pub hash_and_exists_: u32,
}

impl TemplateHashMapEntry_5d08 {
    #[inline(always)]
    pub unsafe fn value(&self) -> *mut NoHashMapValue { &raw const *self as *mut NoHashMapValue }
}

impl TemplateHashMapEntry_5d08 {
    #[inline]
    pub unsafe fn new(key: *const AstRawString, value: NoHashMapValue, hash: u32) -> Self {
        Self { key, hash_and_exists_: BitField_u32_0_31::encode(hash) | BitField_bool_31_1::encode(true) }
    }

    pub const kHashValueMask: u32 = BitField_u32_0_31::kMax;

    #[inline]
    pub unsafe fn hash(self) -> u32 { BitField_u32_0_31::decode(self.hash_and_exists_) }

    #[inline]
    pub unsafe fn exists(self) -> bool { BitField_bool_31_1::decode(self.hash_and_exists_) }
}
