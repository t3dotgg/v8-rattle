// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::node::Node;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::copies::base::hashing::{hash_Node_ptr, hash_Variable, hash_i32, hash_pair_Node_ptr_usize, hash_u32};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_Node_ptr_FieldInfo_86a3e, op_eq_Node_ptr_usize_Node_ptr_usize, pair_3ce2,
    pair_Node_ptr_FieldOrElementValue, pair_Node_ptr_b17a, pair_Node_ptr_d203, pair_Node_ptr_usize,
    pair_Variable_Node_ptr, pair_i32_d3b6, pair_pair_Node_ptr_usize_NodeWithType, pair_u32_8cfc,
};
use crate::src::copies::lib::array::{
    __Cr_array_const_FocusedTree_ptr_32_19063, __Cr_array_const_FocusedTree_ptr_32_30b83,
    __Cr_array_const_FocusedTree_ptr_32_49f08, __Cr_array_const_FocusedTree_ptr_32_59fc2,
    __Cr_array_const_FocusedTree_ptr_32_60ed0, __Cr_array_const_FocusedTree_ptr_32_736e0,
    __Cr_array_const_FocusedTree_ptr_32_8b457, __Cr_array_const_FocusedTree_ptr_32_bf513,
    __Cr_array_const_FocusedTree_ptr_32_f6107,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_09a6, __map_const_iterator_34de, __map_const_iterator_4167, __map_const_iterator_75f7,
    __map_const_iterator_8281, __map_const_iterator_94d5, __map_const_iterator_bd98, __map_const_iterator_ed8c,
    __map_const_iterator_f273, map_Node_ptr_33f9, map_Node_ptr_529c, map_Node_ptr_63ab, map_Node_ptr_f90f,
    map_Variable_1886, map_b2f2, map_f200, map_i32_2cce, map_u32_2fd9, op_eq___map_const_iterator_09a6_ref,
    op_eq___map_const_iterator_34de_ref, op_eq___map_const_iterator_4167_ref, op_eq___map_const_iterator_75f7_ref,
    op_eq___map_const_iterator_8281_ref, op_eq___map_const_iterator_94d5_ref, op_eq___map_const_iterator_bd98_ref,
    op_eq___map_const_iterator_ed8c_ref, op_ne___map_const_iterator_09a6_ref, op_ne___map_const_iterator_34de_ref,
    op_ne___map_const_iterator_75f7_ref, op_ne___map_const_iterator_8281_ref, op_ne___map_const_iterator_94d5_ref,
    op_ne___map_const_iterator_bd98_ref, op_ne___map_const_iterator_f273_ref,
};
use crate::src::copies::lib::tuple::{
    get_1_Node_ptr_2c1c, get_1_Node_ptr_6826, get_1_Node_ptr_FieldInfo_FieldInfo, get_1_Node_ptr_bc9e,
    get_1_Variable_Node_ptr_Node_ptr, get_1_i32_ddc6, get_1_u32_7273, get_2_Node_ptr_9049,
    get_2_Node_ptr_FieldInfo_FieldInfo, get_2_Node_ptr_ea02, get_2_Node_ptr_ef8c, get_2_Variable_Node_ptr_Node_ptr,
    get_2_i32_7d4b, get_2_u32_1853, make_tuple_Node_ptr_ref_435b, make_tuple_Node_ptr_ref_455b,
    make_tuple_Node_ptr_ref_4b1d, make_tuple_Node_ptr_ref_58c1, make_tuple_Node_ptr_ref_6eca,
    make_tuple_Node_ptr_ref_980f, make_tuple_Node_ptr_ref_c97d, make_tuple_Node_ptr_ref_ecb3,
    make_tuple_Variable_ref_70ca, make_tuple_Variable_ref_b5f3, make_tuple_i32_ref_3519, make_tuple_i32_ref_c48c,
    make_tuple_u32_ref_520e, make_tuple_u32_ref_55d8, tuple_Node_ptr_2b52, tuple_Node_ptr_FieldInfo_FieldInfo,
    tuple_Node_ptr_ba64, tuple_Node_ptr_e3db, tuple_Variable_Node_ptr_Node_ptr, tuple_i32_1706, tuple_u32_93d2,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_Node_ptr_862a, ZoneMap_Node_ptr_FieldOrElementValue, ZoneMap_Node_ptr_f31d, ZoneMap_Variable_Node_ptr,
    ZoneMap_cee4, ZoneMap_i32_9ed1, ZoneMap_pair_Node_ptr_usize_NodeWithType, ZoneMap_u32_00e1,
    internal_ZoneMap_Node_ptr_FieldInfo_f41a2,
};
use std::mem::offset_of;

// A fast and possibly incomplete equality check. If it returns false, the
// values are certainly not equal, otherwise we do not know. The template is
// intended to be specialized for types with expensive equality checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_BranchCondition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_FieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_NodeWithType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_FieldOrElementValue {
    pub _empty: u8,
}

impl may_be_unequal_BranchCondition {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: *const BranchCondition, b: *const BranchCondition) -> bool {
        BranchCondition::op_ne(a, b)
    }
}

impl may_be_unequal_FieldInfo {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: CsaLoadElimination_FieldInfo, b: CsaLoadElimination_FieldInfo) -> bool {
        a.op_ne(b)
    }
}

impl may_be_unequal_Node_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: *mut Node, b: *mut Node) -> bool { a != b }
}

impl may_be_unequal_NodeWithType {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: *const NodeWithType, b: *const NodeWithType) -> bool {
        NodeWithType::op_ne(a, b)
    }
}

impl may_be_unequal_FieldOrElementValue {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        a: WasmLoadElimination_FieldOrElementValue,
        b: WasmLoadElimination_FieldOrElementValue,
    ) -> bool {
        a.op_ne(b)
    }
}

// PersistentMap is a persistent map datastructure based on hash trees (a binary
// tree using the bits of a hash value as addresses). The map is a conceptually
// infinite: All keys are initially mapped to a default value, values are
// deleted by overwriting them with the default value. The iterators produce
// exactly the keys that are not the default value. The hash values should have
// high variance in their high bits, so dense integers are a bad choice.
// Complexity:
// - Copy and assignment: O(1)
// - access: O(log n)
// - update: O(log n) time and space
// - iteration: amortized O(1) per step
// - Zip: O(n)
// - equality check: O(n)
// TODO(turbofan): Cache map transitions to avoid re-allocation of the same map.
// TODO(turbofan): Implement an O(1) equality check based on hash consing or
//              something similar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd {
    pub tree_: *const PersistentMap_i32_5ccd_FocusedTree,
    pub def_value_: PersistentMap_Node_ptr_FieldOrElementValue,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_71cd {
    pub tree_: *const PersistentMap_71cd_FocusedTree,
    pub def_value_: BranchCondition,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub tree_: *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree,
    pub def_value_: NodeWithType,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a {
    pub tree_: *const PersistentMap_u32_289a_FocusedTree,
    pub def_value_: PersistentMap_Node_ptr_FieldInfo,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo {
    pub tree_: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
    pub def_value_: CsaLoadElimination_FieldInfo,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8 {
    pub tree_: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
    pub def_value_: PersistentMap_Node_ptr_FieldInfo,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d {
    pub tree_: *const PersistentMap_Node_ptr_b61d_FocusedTree,
    pub def_value_: PersistentMap_Node_ptr_FieldOrElementValue,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue {
    pub tree_: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
    pub def_value_: WasmLoadElimination_FieldOrElementValue,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr {
    pub tree_: *const PersistentMap_Variable_Node_ptr_FocusedTree,
    pub def_value_: *mut Node,
    pub zone_: *mut Zone,
}

impl PersistentMap_i32_5ccd {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_71cd {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_u32_289a {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_Node_ptr_aaa8 {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_Node_ptr_b61d {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_Variable_Node_ptr {
    pub const kHashBits: usize = 32;
}

pub type PersistentMap_i32_5ccd_Bit = i32;
impl PersistentMap_i32_5ccd {
    pub const kLeft: PersistentMap_i32_5ccd_Bit = 0;
    pub const kRight: PersistentMap_i32_5ccd_Bit = 1;
}

pub type PersistentMap_71cd_Bit = i32;
impl PersistentMap_71cd {
    pub const kLeft: PersistentMap_71cd_Bit = 0;
    pub const kRight: PersistentMap_71cd_Bit = 1;
}

pub type PersistentMap_pair_Node_ptr_usize_NodeWithType_Bit = i32;
impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub const kLeft: PersistentMap_pair_Node_ptr_usize_NodeWithType_Bit = 0;
    pub const kRight: PersistentMap_pair_Node_ptr_usize_NodeWithType_Bit = 1;
}

pub type PersistentMap_u32_289a_Bit = i32;
impl PersistentMap_u32_289a {
    pub const kLeft: PersistentMap_u32_289a_Bit = 0;
    pub const kRight: PersistentMap_u32_289a_Bit = 1;
}

pub type PersistentMap_Node_ptr_FieldInfo_Bit = i32;
impl PersistentMap_Node_ptr_FieldInfo {
    pub const kLeft: PersistentMap_Node_ptr_FieldInfo_Bit = 0;
    pub const kRight: PersistentMap_Node_ptr_FieldInfo_Bit = 1;
}

pub type PersistentMap_Node_ptr_aaa8_Bit = i32;
impl PersistentMap_Node_ptr_aaa8 {
    pub const kLeft: PersistentMap_Node_ptr_aaa8_Bit = 0;
    pub const kRight: PersistentMap_Node_ptr_aaa8_Bit = 1;
}

pub type PersistentMap_Node_ptr_b61d_Bit = i32;
impl PersistentMap_Node_ptr_b61d {
    pub const kLeft: PersistentMap_Node_ptr_b61d_Bit = 0;
    pub const kRight: PersistentMap_Node_ptr_b61d_Bit = 1;
}

pub type PersistentMap_Node_ptr_FieldOrElementValue_Bit = i32;
impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub const kLeft: PersistentMap_Node_ptr_FieldOrElementValue_Bit = 0;
    pub const kRight: PersistentMap_Node_ptr_FieldOrElementValue_Bit = 1;
}

pub type PersistentMap_Variable_Node_ptr_Bit = i32;
impl PersistentMap_Variable_Node_ptr {
    pub const kLeft: PersistentMap_Variable_Node_ptr_Bit = 0;
    pub const kRight: PersistentMap_Variable_Node_ptr_Bit = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_KeyValue {
    pub base: pair_i32_d3b6,
}

impl PersistentMap_i32_5ccd_KeyValue {
    #[inline]
    pub unsafe fn new(p1: i32, p2: *mut PersistentMap_Node_ptr_FieldOrElementValue) -> Self {
        Self { base: pair_i32_d3b6::new_i32_7866(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_71cd_KeyValue {
    pub base: pair_3ce2,
}

impl PersistentMap_71cd_KeyValue {
    #[inline]
    pub unsafe fn new(p1: pair_Node_ptr_usize, p2: *mut BranchCondition) -> Self {
        Self { base: pair_3ce2::new_b315(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue {
    pub base: pair_pair_Node_ptr_usize_NodeWithType,
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue {
    #[inline]
    pub unsafe fn new(p1: pair_Node_ptr_usize, p2: *mut NodeWithType) -> Self {
        Self { base: pair_pair_Node_ptr_usize_NodeWithType::new_56ee(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_KeyValue {
    pub base: pair_u32_8cfc,
}

impl PersistentMap_u32_289a_KeyValue {
    #[inline]
    pub unsafe fn new(p1: u32, p2: *mut PersistentMap_Node_ptr_FieldInfo) -> Self {
        Self { base: pair_u32_8cfc::new_u32_eb2c(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_KeyValue {
    pub base: __Cr_pair_Node_ptr_FieldInfo_86a3e,
}

impl PersistentMap_Node_ptr_FieldInfo_KeyValue {
    #[inline]
    pub unsafe fn new(p1: *mut Node, p2: CsaLoadElimination_FieldInfo) -> Self {
        Self { base: __Cr_pair_Node_ptr_FieldInfo_86a3e::new_Node_ptr_FieldInfo_0(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_KeyValue {
    pub base: pair_Node_ptr_b17a,
}

impl PersistentMap_Node_ptr_aaa8_KeyValue {
    #[inline]
    pub unsafe fn new(p1: *mut Node, p2: *mut PersistentMap_Node_ptr_FieldInfo) -> Self {
        Self { base: pair_Node_ptr_b17a::new_Node_ptr_6964(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d_KeyValue {
    pub base: pair_Node_ptr_d203,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_KeyValue {
    pub base: pair_Node_ptr_FieldOrElementValue,
}

impl PersistentMap_Node_ptr_FieldOrElementValue_KeyValue {
    #[inline]
    pub unsafe fn new(p1: *mut Node, p2: WasmLoadElimination_FieldOrElementValue) -> Self {
        Self { base: pair_Node_ptr_FieldOrElementValue::new_Node_ptr_FieldOrElementValue_0(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_KeyValue {
    pub base: pair_Variable_Node_ptr,
}

impl PersistentMap_Variable_Node_ptr_KeyValue {
    #[inline]
    pub unsafe fn new(p1: Variable, p2: *mut Node) -> Self {
        Self { base: pair_Variable_Node_ptr::new_Variable_Node_ptr_0(p1, p2) }
    }
}

impl PersistentMap_i32_5ccd_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const i32 { &raw const (*this).base.first }
}

impl PersistentMap_71cd_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const pair_Node_ptr_usize { &raw const (*this).base.first }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const pair_Node_ptr_usize { &raw const (*this).base.first }
}

impl PersistentMap_u32_289a_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const u32 { &raw const (*this).base.first }
}

impl PersistentMap_Node_ptr_FieldInfo_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const *mut Node { &raw const (*this).base.first }
}

impl PersistentMap_Node_ptr_aaa8_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const *mut Node { &raw const (*this).base.first }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const *mut Node { &raw const (*this).base.first }
}

impl PersistentMap_Variable_Node_ptr_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const Variable { &raw const (*this).base.first }
}

impl PersistentMap_i32_5ccd_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const PersistentMap_Node_ptr_FieldOrElementValue {
        &raw const (*this).base.second
    }
}

impl PersistentMap_71cd_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const BranchCondition { &raw const (*this).base.second }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const NodeWithType { &raw const (*this).base.second }
}

impl PersistentMap_u32_289a_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const PersistentMap_Node_ptr_FieldInfo { &raw const (*this).base.second }
}

impl PersistentMap_Node_ptr_FieldInfo_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const CsaLoadElimination_FieldInfo { &raw const (*this).base.second }
}

impl PersistentMap_Node_ptr_aaa8_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const PersistentMap_Node_ptr_FieldInfo { &raw const (*this).base.second }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const WasmLoadElimination_FieldOrElementValue {
        &raw const (*this).base.second
    }
}

impl PersistentMap_Variable_Node_ptr_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const *mut Node { &raw const (*this).base.second }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const i32) -> *const PersistentMap_Node_ptr_FieldOrElementValue {
        let key_hash = PersistentMap_i32_5ccd_HashValue::new(rt::zeroed!(hash_i32).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_71cd {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const pair_Node_ptr_usize) -> *const BranchCondition {
        let key_hash = PersistentMap_71cd_HashValue::new(rt::zeroed!(hash_pair_Node_ptr_usize).call(key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const pair_Node_ptr_usize) -> *const NodeWithType {
        let key_hash = PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue::new(
            rt::zeroed!(hash_pair_Node_ptr_usize).call(key),
        );
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const u32) -> *const PersistentMap_Node_ptr_FieldInfo {
        let key_hash = PersistentMap_u32_289a_HashValue::new(rt::zeroed!(hash_u32).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const *mut Node) -> *const CsaLoadElimination_FieldInfo {
        let key_hash = PersistentMap_Node_ptr_FieldInfo_HashValue::new(rt::zeroed!(hash_Node_ptr).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const *mut Node) -> *const PersistentMap_Node_ptr_FieldInfo {
        let key_hash = PersistentMap_Node_ptr_aaa8_HashValue::new(rt::zeroed!(hash_Node_ptr).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const *mut Node) -> *const WasmLoadElimination_FieldOrElementValue {
        let key_hash = PersistentMap_Node_ptr_FieldOrElementValue_HashValue::new(rt::zeroed!(hash_Node_ptr).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const Variable) -> *const *mut Node {
        let key_hash = PersistentMap_Variable_Node_ptr_HashValue::new(rt::zeroed!(hash_Variable).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if PersistentMap_Node_ptr_FieldOrElementValue::op_ne(
            &raw const (*this).def_value_,
            &raw const (*other).def_value_,
        ) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_i32_5ccd_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_i32_5ccd_ZipIterable::end(&raw mut range_1);
        while PersistentMap_i32_5ccd_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_i32_5ccd_double_iterator::op_deref(&raw mut begin_1);
            if PersistentMap_Node_ptr_FieldOrElementValue::op_ne(
                get_1_i32_ddc6(&raw mut triple),
                get_2_i32_7d4b(&raw mut triple),
            ) {
                return false;
            }
            PersistentMap_i32_5ccd_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if PersistentMap_Node_ptr_FieldInfo::op_ne(&raw const (*this).def_value_, &raw const (*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_u32_289a_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_u32_289a_ZipIterable::end(&raw mut range_1);
        while PersistentMap_u32_289a_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_u32_289a_double_iterator::op_deref(&raw mut begin_1);
            if PersistentMap_Node_ptr_FieldInfo::op_ne(get_1_u32_7273(&raw mut triple), get_2_u32_1853(&raw mut triple))
            {
                return false;
            }
            PersistentMap_u32_289a_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if (*this).def_value_.op_ne((*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_FieldInfo_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_FieldInfo_ZipIterable::end(&raw mut range_1);
        while PersistentMap_Node_ptr_FieldInfo_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_Node_ptr_FieldInfo_double_iterator::op_deref(&raw mut begin_1);
            if (*get_1_Node_ptr_FieldInfo_FieldInfo(&raw mut triple))
                .op_ne(*get_2_Node_ptr_FieldInfo_FieldInfo(&raw mut triple))
            {
                return false;
            }
            PersistentMap_Node_ptr_FieldInfo_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if PersistentMap_Node_ptr_FieldInfo::op_ne(&raw const (*this).def_value_, &raw const (*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_aaa8_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_aaa8_ZipIterable::end(&raw mut range_1);
        while PersistentMap_Node_ptr_aaa8_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_Node_ptr_aaa8_double_iterator::op_deref(&raw mut begin_1);
            if PersistentMap_Node_ptr_FieldInfo::op_ne(
                get_1_Node_ptr_bc9e(&raw mut triple),
                get_2_Node_ptr_ef8c(&raw mut triple),
            ) {
                return false;
            }
            PersistentMap_Node_ptr_aaa8_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if PersistentMap_Node_ptr_FieldOrElementValue::op_ne(
            &raw const (*this).def_value_,
            &raw const (*other).def_value_,
        ) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_b61d_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_b61d_ZipIterable::end(&raw mut range_1);
        while PersistentMap_Node_ptr_b61d_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_Node_ptr_b61d_double_iterator::op_deref(&raw mut begin_1);
            if PersistentMap_Node_ptr_FieldOrElementValue::op_ne(
                get_1_Node_ptr_6826(&raw mut triple),
                get_2_Node_ptr_9049(&raw mut triple),
            ) {
                return false;
            }
            PersistentMap_Node_ptr_b61d_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if (*this).def_value_.op_ne((*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable::end(&raw mut range_1);
        while PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::op_deref(&raw mut begin_1);
            if (*get_1_Node_ptr_2c1c(&raw mut triple)).op_ne(*get_2_Node_ptr_ea02(&raw mut triple)) {
                return false;
            }
            PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if (*this).def_value_ != (*other).def_value_ {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Variable_Node_ptr_ZipIterable::begin(&raw mut range_1);
        let end_1 = PersistentMap_Variable_Node_ptr_ZipIterable::end(&raw mut range_1);
        while PersistentMap_Variable_Node_ptr_double_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let mut triple = PersistentMap_Variable_Node_ptr_double_iterator::op_deref(&raw mut begin_1);
            if *get_1_Variable_Node_ptr_Node_ptr(&raw mut triple) != *get_2_Variable_Node_ptr_Node_ptr(&raw mut triple)
            {
                return false;
            }
            PersistentMap_Variable_Node_ptr_double_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_i32_5ccd_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_i32_5ccd_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_u32_289a_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_u32_289a_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Node_ptr_FieldInfo_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_FieldInfo_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Node_ptr_aaa8_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_aaa8_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Node_ptr_b61d_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_b61d_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Node_ptr_FieldOrElementValue_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_FieldOrElementValue_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Variable_Node_ptr_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Variable_Node_ptr_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_i32_5ccd_iterator {
        PersistentMap_i32_5ccd_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_u32_289a_iterator {
        PersistentMap_u32_289a_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Node_ptr_FieldInfo_iterator {
        PersistentMap_Node_ptr_FieldInfo_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Node_ptr_aaa8_iterator {
        PersistentMap_Node_ptr_aaa8_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Node_ptr_b61d_iterator {
        PersistentMap_Node_ptr_b61d_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Node_ptr_FieldOrElementValue_iterator {
        PersistentMap_Node_ptr_FieldOrElementValue_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Variable_Node_ptr_iterator {
        PersistentMap_Variable_Node_ptr_iterator::end((*this).def_value_)
    }
}

// An iterable to iterate over the two maps in lockstep.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_ZipIterable {
    pub a: PersistentMap_i32_5ccd,
    pub b: PersistentMap_i32_5ccd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_ZipIterable {
    pub a: PersistentMap_u32_289a,
    pub b: PersistentMap_u32_289a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_ZipIterable {
    pub a: PersistentMap_Node_ptr_FieldInfo,
    pub b: PersistentMap_Node_ptr_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_ZipIterable {
    pub a: PersistentMap_Node_ptr_aaa8,
    pub b: PersistentMap_Node_ptr_aaa8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d_ZipIterable {
    pub a: PersistentMap_Node_ptr_b61d,
    pub b: PersistentMap_Node_ptr_b61d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable {
    pub a: PersistentMap_Node_ptr_FieldOrElementValue,
    pub b: PersistentMap_Node_ptr_FieldOrElementValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_ZipIterable {
    pub a: PersistentMap_Variable_Node_ptr,
    pub b: PersistentMap_Variable_Node_ptr,
}

impl PersistentMap_i32_5ccd_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_i32_5ccd_double_iterator {
        rt::large!(v_1, PersistentMap_i32_5ccd_double_iterator);
        PersistentMap_i32_5ccd_double_iterator::ctor(
            v_1,
            PersistentMap_i32_5ccd::begin(&raw const (*this).a),
            PersistentMap_i32_5ccd::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_u32_289a_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_u32_289a_double_iterator {
        rt::large!(v_1, PersistentMap_u32_289a_double_iterator);
        PersistentMap_u32_289a_double_iterator::ctor(
            v_1,
            PersistentMap_u32_289a::begin(&raw const (*this).a),
            PersistentMap_u32_289a::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldInfo_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_Node_ptr_FieldInfo_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_FieldInfo_double_iterator);
        PersistentMap_Node_ptr_FieldInfo_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_FieldInfo::begin(&raw const (*this).a),
            PersistentMap_Node_ptr_FieldInfo::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_aaa8_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_Node_ptr_aaa8_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_aaa8_double_iterator);
        PersistentMap_Node_ptr_aaa8_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_aaa8::begin(&raw const (*this).a),
            PersistentMap_Node_ptr_aaa8::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_b61d_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_Node_ptr_b61d_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_b61d_double_iterator);
        PersistentMap_Node_ptr_b61d_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_b61d::begin(&raw const (*this).a),
            PersistentMap_Node_ptr_b61d::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_FieldOrElementValue_double_iterator);
        PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_FieldOrElementValue::begin(&raw const (*this).a),
            PersistentMap_Node_ptr_FieldOrElementValue::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Variable_Node_ptr_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_Variable_Node_ptr_double_iterator {
        rt::large!(v_1, PersistentMap_Variable_Node_ptr_double_iterator);
        PersistentMap_Variable_Node_ptr_double_iterator::ctor(
            v_1,
            PersistentMap_Variable_Node_ptr::begin(&raw const (*this).a),
            PersistentMap_Variable_Node_ptr::begin(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_i32_5ccd_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_i32_5ccd_double_iterator {
        rt::large!(v_1, PersistentMap_i32_5ccd_double_iterator);
        PersistentMap_i32_5ccd_double_iterator::ctor(
            v_1,
            PersistentMap_i32_5ccd::end(&raw const (*this).a),
            PersistentMap_i32_5ccd::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_u32_289a_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_u32_289a_double_iterator {
        rt::large!(v_1, PersistentMap_u32_289a_double_iterator);
        PersistentMap_u32_289a_double_iterator::ctor(
            v_1,
            PersistentMap_u32_289a::end(&raw const (*this).a),
            PersistentMap_u32_289a::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldInfo_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_Node_ptr_FieldInfo_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_FieldInfo_double_iterator);
        PersistentMap_Node_ptr_FieldInfo_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_FieldInfo::end(&raw const (*this).a),
            PersistentMap_Node_ptr_FieldInfo::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_aaa8_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_Node_ptr_aaa8_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_aaa8_double_iterator);
        PersistentMap_Node_ptr_aaa8_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_aaa8::end(&raw const (*this).a),
            PersistentMap_Node_ptr_aaa8::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_b61d_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_Node_ptr_b61d_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_b61d_double_iterator);
        PersistentMap_Node_ptr_b61d_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_b61d::end(&raw const (*this).a),
            PersistentMap_Node_ptr_b61d::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
        rt::large!(v_1, PersistentMap_Node_ptr_FieldOrElementValue_double_iterator);
        PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::ctor(
            v_1,
            PersistentMap_Node_ptr_FieldOrElementValue::end(&raw const (*this).a),
            PersistentMap_Node_ptr_FieldOrElementValue::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Variable_Node_ptr_ZipIterable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_Variable_Node_ptr_double_iterator {
        rt::large!(v_1, PersistentMap_Variable_Node_ptr_double_iterator);
        PersistentMap_Variable_Node_ptr_double_iterator::ctor(
            v_1,
            PersistentMap_Variable_Node_ptr::end(&raw const (*this).a),
            PersistentMap_Variable_Node_ptr::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_i32_5ccd_ZipIterable {
        PersistentMap_i32_5ccd_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_u32_289a_ZipIterable {
        PersistentMap_u32_289a_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_Node_ptr_FieldInfo_ZipIterable {
        PersistentMap_Node_ptr_FieldInfo_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_Node_ptr_aaa8_ZipIterable {
        PersistentMap_Node_ptr_aaa8_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_Node_ptr_b61d_ZipIterable {
        PersistentMap_Node_ptr_b61d_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable {
        PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_Variable_Node_ptr_ZipIterable {
        PersistentMap_Variable_Node_ptr_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: PersistentMap_Node_ptr_FieldOrElementValue) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_71cd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: BranchCondition) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_71cd_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: NodeWithType) -> Self {
        Self::new_FocusedTree_ptr(
            std::ptr::null::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>(),
            zone,
            def_value,
        )
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: PersistentMap_Node_ptr_FieldInfo) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_u32_289a_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: CsaLoadElimination_FieldInfo) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: PersistentMap_Node_ptr_FieldInfo) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: PersistentMap_Node_ptr_FieldOrElementValue) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_Node_ptr_b61d_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: WasmLoadElimination_FieldOrElementValue) -> Self {
        Self::new_FocusedTree_ptr(
            std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>(),
            zone,
            def_value,
        )
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: *mut Node) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_i32_5ccd_FocusedTree,
        zone: *mut Zone,
        def_value: PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_71cd {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_71cd_FocusedTree,
        zone: *mut Zone,
        def_value: BranchCondition,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree,
        zone: *mut Zone,
        def_value: NodeWithType,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_u32_289a_FocusedTree,
        zone: *mut Zone,
        def_value: PersistentMap_Node_ptr_FieldInfo,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
        zone: *mut Zone,
        def_value: CsaLoadElimination_FieldInfo,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
        zone: *mut Zone,
        def_value: PersistentMap_Node_ptr_FieldInfo,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        zone: *mut Zone,
        def_value: PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
        zone: *mut Zone,
        def_value: WasmLoadElimination_FieldOrElementValue,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_Variable_Node_ptr {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_Variable_Node_ptr_FocusedTree,
        zone: *mut Zone,
        def_value: *mut Node,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_PersistentMap_Node_ptr_FieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_4aea {
    pub _empty: u8,
}

impl may_be_unequal_PersistentMap_Node_ptr_FieldInfo {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        a: *const PersistentMap_Node_ptr_FieldInfo,
        b: *const PersistentMap_Node_ptr_FieldInfo,
    ) -> bool {
        (*a).tree_ != (*b).tree_
    }
}

impl may_be_unequal_4aea {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        a: *const PersistentMap_Node_ptr_FieldOrElementValue,
        b: *const PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> bool {
        (*a).tree_ != (*b).tree_
    }
}

// This structure represents a hash tree with one focused path to a specific
// leaf. For the focused leaf, it stores key, value and key hash. The path is
// defined by the hash bits of the focused leaf. In a traditional tree
// datastructure, the nodes of a path form a linked list with the values being
// the pointers outside of this path. Instead of storing all of these nodes,
// we store an array of the pointers pointing outside of the path. This is
// similar to the stack used when doing DFS traversal of a tree. The hash of
// the leaf is used to know if the pointers point to the left or the
// right of the path. As there is no explicit representation of a tree node,
// this structure also represents all the nodes on its path. The intended node
// depends on the tree depth, which is always clear from the referencing
// context. So the pointer to a {FocusedTree} stored in the
// {PersistentMap.tree_} always references the root, while a pointer from a
// focused node of another {FocusedTree} always references to one tree level
// lower than before.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_FocusedTree {
    pub key_value: PersistentMap_i32_5ccd_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_i32_5ccd_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_i32_9ed1,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_i32_5ccd_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_71cd_FocusedTree {
    pub key_value: PersistentMap_71cd_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_71cd_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_cee4,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_71cd_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
    pub key_value: PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_pair_Node_ptr_usize_NodeWithType,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_FocusedTree {
    pub key_value: PersistentMap_u32_289a_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_u32_289a_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_u32_00e1,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_u32_289a_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_FocusedTree {
    pub key_value: PersistentMap_Node_ptr_FieldInfo_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_Node_ptr_FieldInfo_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const internal_ZoneMap_Node_ptr_FieldInfo_f41a2,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_Node_ptr_FieldInfo_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_FocusedTree {
    pub key_value: PersistentMap_Node_ptr_aaa8_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_Node_ptr_aaa8_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_Node_ptr_862a,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_Node_ptr_aaa8_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d_FocusedTree {
    pub key_value: PersistentMap_Node_ptr_b61d_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_Node_ptr_b61d_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_Node_ptr_f31d,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_Node_ptr_b61d_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
    pub key_value: PersistentMap_Node_ptr_FieldOrElementValue_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_Node_ptr_FieldOrElementValue_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_Node_ptr_FieldOrElementValue,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_FocusedTree {
    pub key_value: PersistentMap_Variable_Node_ptr_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_Variable_Node_ptr_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_Variable_Node_ptr,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_Variable_Node_ptr_FocusedTree; 1],
}

impl PersistentMap_i32_5ccd_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_71cd_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_u32_289a_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_FieldInfo_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_aaa8_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_Variable_Node_ptr_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_i32_5ccd_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_71cd_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_u32_289a_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_FieldInfo_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_aaa8_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_b61d_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_Variable_Node_ptr_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_71cd_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_HashValue {
    pub bits_: u32,
}

impl PersistentMap_i32_5ccd_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_71cd_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_u32_289a_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_Node_ptr_FieldInfo_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_Node_ptr_aaa8_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_Variable_Node_ptr_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_i32_5ccd_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_i32_5ccd_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(PersistentMap_i32_5ccd::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32))
            != 0
        {
            PersistentMap_i32_5ccd::kRight
        } else {
            PersistentMap_i32_5ccd::kLeft
        }
    }
}

impl PersistentMap_71cd_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_71cd_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(PersistentMap_71cd::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32))
            != 0
        {
            PersistentMap_71cd::kRight
        } else {
            PersistentMap_71cd::kLeft
        }
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_pair_Node_ptr_usize_NodeWithType_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(
                PersistentMap_pair_Node_ptr_usize_NodeWithType::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1)
                    as u32,
            ))
            != 0
        {
            PersistentMap_pair_Node_ptr_usize_NodeWithType::kRight
        } else {
            PersistentMap_pair_Node_ptr_usize_NodeWithType::kLeft
        }
    }
}

impl PersistentMap_u32_289a_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_u32_289a_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(PersistentMap_u32_289a::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32))
            != 0
        {
            PersistentMap_u32_289a::kRight
        } else {
            PersistentMap_u32_289a::kLeft
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_Node_ptr_FieldInfo_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(
                PersistentMap_Node_ptr_FieldInfo::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32
            ))
            != 0
        {
            PersistentMap_Node_ptr_FieldInfo::kRight
        } else {
            PersistentMap_Node_ptr_FieldInfo::kLeft
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_Node_ptr_aaa8_Bit {
        if (self.bits_
            & 1u32
                .wrapping_shl(PersistentMap_Node_ptr_aaa8::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32))
            != 0
        {
            PersistentMap_Node_ptr_aaa8::kRight
        } else {
            PersistentMap_Node_ptr_aaa8::kLeft
        }
    }
}

impl PersistentMap_Node_ptr_b61d_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_Node_ptr_b61d_Bit {
        if (self.bits_
            & 1u32
                .wrapping_shl(PersistentMap_Node_ptr_b61d::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32))
            != 0
        {
            PersistentMap_Node_ptr_b61d::kRight
        } else {
            PersistentMap_Node_ptr_b61d::kLeft
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_Node_ptr_FieldOrElementValue_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(
                PersistentMap_Node_ptr_FieldOrElementValue::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32,
            ))
            != 0
        {
            PersistentMap_Node_ptr_FieldOrElementValue::kRight
        } else {
            PersistentMap_Node_ptr_FieldOrElementValue::kLeft
        }
    }
}

impl PersistentMap_Variable_Node_ptr_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_Variable_Node_ptr_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(
                PersistentMap_Variable_Node_ptr::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32
            ))
            != 0
        {
            PersistentMap_Variable_Node_ptr::kRight
        } else {
            PersistentMap_Variable_Node_ptr::kLeft
        }
    }
}

impl PersistentMap_i32_5ccd_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_u32_289a_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_Node_ptr_FieldInfo_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_Node_ptr_aaa8_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_Node_ptr_b61d_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_Variable_Node_ptr_HashValue {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }
}

impl PersistentMap_i32_5ccd_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_u32_289a_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_Node_ptr_FieldInfo_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_Node_ptr_aaa8_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_Node_ptr_b61d_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_Variable_Node_ptr_HashValue {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_i32_5ccd_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_71cd_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_u32_289a_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_Node_ptr_FieldInfo_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_Node_ptr_aaa8_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_Node_ptr_b61d_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_Variable_Node_ptr_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_i32_5ccd_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_71cd_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_u32_289a_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_Node_ptr_FieldInfo_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_Node_ptr_aaa8_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_Variable_Node_ptr_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_09a6,
    pub current_: *const PersistentMap_i32_5ccd_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_19063,
    pub def_value_: PersistentMap_Node_ptr_FieldOrElementValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_8281,
    pub current_: *const PersistentMap_u32_289a_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_59fc2,
    pub def_value_: PersistentMap_Node_ptr_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_75f7,
    pub current_: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_30b83,
    pub def_value_: CsaLoadElimination_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_34de,
    pub current_: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_736e0,
    pub def_value_: PersistentMap_Node_ptr_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_f273,
    pub current_: *const PersistentMap_Node_ptr_b61d_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_bf513,
    pub def_value_: PersistentMap_Node_ptr_FieldOrElementValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_94d5,
    pub current_: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_f6107,
    pub def_value_: WasmLoadElimination_FieldOrElementValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_bd98,
    pub current_: *const PersistentMap_Variable_Node_ptr_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_60ed0,
    pub def_value_: *mut Node,
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_i32_d3b6 {
        if !(*(*this).current_).more.is_null() {
            pair_i32_d3b6::new_const_i32_2cf3(__map_const_iterator_09a6::op_deref(&raw const (*this).more_iter_))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_u32_8cfc {
        if !(*(*this).current_).more.is_null() {
            pair_u32_8cfc::new_const_u32_6d63(__map_const_iterator_8281::op_deref(&raw const (*this).more_iter_))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> __Cr_pair_Node_ptr_FieldInfo_86a3e {
        if !(*(*this).current_).more.is_null() {
            __Cr_pair_Node_ptr_FieldInfo_86a3e::new_const_Node_ptr_FieldInfo_0(__map_const_iterator_75f7::op_deref(
                &raw const (*this).more_iter_,
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_Node_ptr_b17a {
        if !(*(*this).current_).more.is_null() {
            pair_Node_ptr_b17a::new_const_Node_ptr_4588(__map_const_iterator_34de::op_deref(
                &raw const (*this).more_iter_,
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_Node_ptr_d203 {
        if !(*(*this).current_).more.is_null() {
            pair_Node_ptr_d203::new_const_Node_ptr_5a86(__map_const_iterator_f273::op_deref(
                &raw const (*this).more_iter_,
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_Node_ptr_FieldOrElementValue {
        if !(*(*this).current_).more.is_null() {
            pair_Node_ptr_FieldOrElementValue::new_const_Node_ptr_5e81(*__map_const_iterator_94d5::op_deref(
                &raw const (*this).more_iter_,
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_Variable_Node_ptr {
        if !(*(*this).current_).more.is_null() {
            pair_Variable_Node_ptr::new_const_Variable_Node_ptr_0(*__map_const_iterator_bd98::op_deref(
                &raw const (*this).more_iter_,
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_09a6::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_09a6_ref(
                    (*this).more_iter_,
                    map_i32_2cce::end((*(*this).current_).more as *const map_i32_2cce),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_i32_5ccd::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_19063::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_i32_5ccd::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_i32_2cce::begin((*(*this).current_).more as *const map_i32_2cce);
            }
            if PersistentMap_Node_ptr_FieldOrElementValue::op_ne(&Self::op_deref(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_8281::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_8281_ref(
                    (*this).more_iter_,
                    map_u32_2fd9::end((*(*this).current_).more as *const map_u32_2fd9),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_u32_289a::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_u32_289a::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_u32_2fd9::begin((*(*this).current_).more as *const map_u32_2fd9);
            }
            if PersistentMap_Node_ptr_FieldInfo::op_ne(&Self::op_deref(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_75f7::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_75f7_ref(
                    (*this).more_iter_,
                    map_Node_ptr_529c::end((*(*this).current_).more as *const map_Node_ptr_529c),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_Node_ptr_FieldInfo::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_Node_ptr_FieldInfo::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_Node_ptr_529c::begin((*(*this).current_).more as *const map_Node_ptr_529c);
            }
            if Self::op_deref(this).second.op_ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_34de::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_34de_ref(
                    (*this).more_iter_,
                    map_Node_ptr_63ab::end((*(*this).current_).more as *const map_Node_ptr_63ab),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_Node_ptr_aaa8::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_Node_ptr_aaa8::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_Node_ptr_63ab::begin((*(*this).current_).more as *const map_Node_ptr_63ab);
            }
            if PersistentMap_Node_ptr_FieldInfo::op_ne(&Self::op_deref(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_f273::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_f273_ref(
                    (*this).more_iter_,
                    map_Node_ptr_33f9::end((*(*this).current_).more as *const map_Node_ptr_33f9),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_Node_ptr_b61d::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_bf513::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_bf513::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_Node_ptr_b61d::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_Node_ptr_33f9::begin((*(*this).current_).more as *const map_Node_ptr_33f9);
            }
            if PersistentMap_Node_ptr_FieldOrElementValue::op_ne(&Self::op_deref(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_94d5::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_94d5_ref(
                    (*this).more_iter_,
                    map_Node_ptr_f90f::end((*(*this).current_).more as *const map_Node_ptr_f90f),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_)
                == PersistentMap_Node_ptr_FieldOrElementValue::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_Node_ptr_FieldOrElementValue::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_Node_ptr_f90f::begin((*(*this).current_).more as *const map_Node_ptr_f90f);
            }
            if Self::op_deref(this).second.op_ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_bd98::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_bd98_ref(
                    (*this).more_iter_,
                    map_Variable_1886::end((*(*this).current_).more as *const map_Variable_1886),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_Variable_Node_ptr::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_Variable_Node_ptr::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_Variable_1886::begin((*(*this).current_).more as *const map_Variable_1886);
            }
            if Self::op_deref(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first == Self::op_deref(other).first
        }
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first == Self::op_deref(other).first
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first == Self::op_deref(other).first
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first == Self::op_deref(other).first
        }
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first == Self::op_deref(other).first
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first == Self::op_deref(other).first
        }
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::op_deref(this).first.op_eq(Self::op_deref(other).first)
        }
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first < Self::op_deref(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first < Self::op_deref(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first < Self::op_deref(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first < Self::op_deref(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first < Self::op_deref(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first < Self::op_deref(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::op_deref(this).first.op_lt(Self::op_deref(other).first)
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const PersistentMap_Node_ptr_FieldOrElementValue {
        &raw const (*this).def_value_
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const PersistentMap_Node_ptr_FieldInfo {
        &raw const (*this).def_value_
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const CsaLoadElimination_FieldInfo { &raw const (*this).def_value_ }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const PersistentMap_Node_ptr_FieldInfo {
        &raw const (*this).def_value_
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const PersistentMap_Node_ptr_FieldOrElementValue {
        &raw const (*this).def_value_
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const WasmLoadElimination_FieldOrElementValue {
        &raw const (*this).def_value_
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const *mut Node { &raw const (*this).def_value_ }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn begin(
        tree: *const PersistentMap_i32_5ccd_FocusedTree,
        def_value: PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_i32_5ccd::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_i32_2cce::begin((*(*i).current_).more as *const map_i32_2cce);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i)
            && !PersistentMap_Node_ptr_FieldOrElementValue::op_ne(&Self::op_deref(i).second, &raw const def_value)
        {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn begin(
        tree: *const PersistentMap_u32_289a_FocusedTree,
        def_value: PersistentMap_Node_ptr_FieldInfo,
    ) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_u32_289a::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_u32_2fd9::begin((*(*i).current_).more as *const map_u32_2fd9);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i)
            && !PersistentMap_Node_ptr_FieldInfo::op_ne(&Self::op_deref(i).second, &raw const def_value)
        {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn begin(
        tree: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
        def_value: CsaLoadElimination_FieldInfo,
    ) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_Node_ptr_FieldInfo::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_529c::begin((*(*i).current_).more as *const map_Node_ptr_529c);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::op_deref(i).second.op_ne(def_value) {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn begin(
        tree: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
        def_value: PersistentMap_Node_ptr_FieldInfo,
    ) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_Node_ptr_aaa8::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_63ab::begin((*(*i).current_).more as *const map_Node_ptr_63ab);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i)
            && !PersistentMap_Node_ptr_FieldInfo::op_ne(&Self::op_deref(i).second, &raw const def_value)
        {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn begin(
        tree: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        def_value: PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_Node_ptr_b61d::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_33f9::begin((*(*i).current_).more as *const map_Node_ptr_33f9);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i)
            && !PersistentMap_Node_ptr_FieldOrElementValue::op_ne(&Self::op_deref(i).second, &raw const def_value)
        {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn begin(
        tree: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
        def_value: WasmLoadElimination_FieldOrElementValue,
    ) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ =
            PersistentMap_Node_ptr_FieldOrElementValue::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_f90f::begin((*(*i).current_).more as *const map_Node_ptr_f90f);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::op_deref(i).second.op_ne(def_value) {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn begin(tree: *const PersistentMap_Variable_Node_ptr_FocusedTree, def_value: *mut Node) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_Variable_Node_ptr::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Variable_1886::begin((*(*i).current_).more as *const map_Variable_1886);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::op_deref(i).second == def_value {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn end(def_value: PersistentMap_Node_ptr_FieldOrElementValue) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn end(def_value: PersistentMap_Node_ptr_FieldInfo) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn end(def_value: CsaLoadElimination_FieldInfo) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn end(def_value: PersistentMap_Node_ptr_FieldInfo) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn end(def_value: PersistentMap_Node_ptr_FieldOrElementValue) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn end(def_value: WasmLoadElimination_FieldOrElementValue) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn end(def_value: *mut Node) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: PersistentMap_Node_ptr_FieldOrElementValue) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_09a6::new();
        (*this).current_ = std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: PersistentMap_Node_ptr_FieldInfo) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_8281::new();
        (*this).current_ = std::ptr::null::<PersistentMap_u32_289a_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: CsaLoadElimination_FieldInfo) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_75f7::new();
        (*this).current_ = std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_Node_ptr_aaa8_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: PersistentMap_Node_ptr_FieldInfo) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_34de::new();
        (*this).current_ = std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: PersistentMap_Node_ptr_FieldOrElementValue) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_f273::new();
        (*this).current_ = std::ptr::null::<PersistentMap_Node_ptr_b61d_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: WasmLoadElimination_FieldOrElementValue) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_94d5::new();
        (*this).current_ = std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: *mut Node) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_bd98::new();
        (*this).current_ = std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_double_iterator {
    pub first_: PersistentMap_i32_5ccd_iterator,
    pub second_: PersistentMap_i32_5ccd_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_i32_5ccd_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_double_iterator {
    pub first_: PersistentMap_u32_289a_iterator,
    pub second_: PersistentMap_u32_289a_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_u32_289a_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_double_iterator {
    pub first_: PersistentMap_Node_ptr_FieldInfo_iterator,
    pub second_: PersistentMap_Node_ptr_FieldInfo_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_Node_ptr_FieldInfo_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_double_iterator {
    pub first_: PersistentMap_Node_ptr_aaa8_iterator,
    pub second_: PersistentMap_Node_ptr_aaa8_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_Node_ptr_aaa8_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d_double_iterator {
    pub first_: PersistentMap_Node_ptr_b61d_iterator,
    pub second_: PersistentMap_Node_ptr_b61d_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_Node_ptr_b61d_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    pub first_: PersistentMap_Node_ptr_FieldOrElementValue_iterator,
    pub second_: PersistentMap_Node_ptr_FieldOrElementValue_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_double_iterator {
    pub first_: PersistentMap_Variable_Node_ptr_iterator,
    pub second_: PersistentMap_Variable_Node_ptr_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_Variable_Node_ptr_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

impl PersistentMap_i32_5ccd_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_i32_1706 {
        if (*this).first_current_ {
            let mut pair = PersistentMap_i32_5ccd_iterator::op_deref(&raw const (*this).first_);
            make_tuple_i32_ref_c48c(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_i32_5ccd_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_i32_5ccd_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair = PersistentMap_i32_5ccd_iterator::op_deref(&raw const (*this).second_);
            make_tuple_i32_ref_3519(
                pair.first,
                PersistentMap_i32_5ccd_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }
}

impl PersistentMap_u32_289a_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_u32_93d2 {
        if (*this).first_current_ {
            let mut pair = PersistentMap_u32_289a_iterator::op_deref(&raw const (*this).first_);
            make_tuple_u32_ref_520e(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_u32_289a_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_u32_289a_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair = PersistentMap_u32_289a_iterator::op_deref(&raw const (*this).second_);
            make_tuple_u32_ref_55d8(
                pair.first,
                PersistentMap_u32_289a_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_Node_ptr_FieldInfo_FieldInfo {
        if (*this).first_current_ {
            let pair = PersistentMap_Node_ptr_FieldInfo_iterator::op_deref(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_ecb3(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_Node_ptr_FieldInfo_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_Node_ptr_FieldInfo_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair = PersistentMap_Node_ptr_FieldInfo_iterator::op_deref(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_6eca(
                pair.first,
                *PersistentMap_Node_ptr_FieldInfo_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_Node_ptr_2b52 {
        if (*this).first_current_ {
            let mut pair = PersistentMap_Node_ptr_aaa8_iterator::op_deref(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_4b1d(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_Node_ptr_aaa8_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_Node_ptr_aaa8_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair = PersistentMap_Node_ptr_aaa8_iterator::op_deref(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_980f(
                pair.first,
                PersistentMap_Node_ptr_aaa8_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }
}

impl PersistentMap_Node_ptr_b61d_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_Node_ptr_e3db {
        if (*this).first_current_ {
            let mut pair = PersistentMap_Node_ptr_b61d_iterator::op_deref(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_435b(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_Node_ptr_b61d_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_Node_ptr_b61d_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair = PersistentMap_Node_ptr_b61d_iterator::op_deref(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_c97d(
                pair.first,
                PersistentMap_Node_ptr_b61d_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_Node_ptr_ba64 {
        if (*this).first_current_ {
            let pair = PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_deref(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_455b(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_Node_ptr_FieldOrElementValue_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair = PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_deref(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_58c1(
                pair.first,
                *PersistentMap_Node_ptr_FieldOrElementValue_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }
}

impl PersistentMap_Variable_Node_ptr_double_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_Variable_Node_ptr_Node_ptr {
        if (*this).first_current_ {
            let pair = PersistentMap_Variable_Node_ptr_iterator::op_deref(&raw const (*this).first_);
            make_tuple_Variable_ref_70ca(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_Variable_Node_ptr_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_Variable_Node_ptr_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair = PersistentMap_Variable_Node_ptr_iterator::op_deref(&raw const (*this).second_);
            make_tuple_Variable_ref_b5f3(
                pair.first,
                *PersistentMap_Variable_Node_ptr_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }
}

impl PersistentMap_i32_5ccd_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_i32_5ccd_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_i32_5ccd_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_u32_289a_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_u32_289a_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_u32_289a_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_FieldInfo_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_FieldInfo_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_aaa8_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_aaa8_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_b61d_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_b61d_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_b61d_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Variable_Node_ptr_double_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Variable_Node_ptr_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Variable_Node_ptr_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_i32_5ccd_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_i32_5ccd_iterator,
        second: PersistentMap_i32_5ccd_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_i32_5ccd_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_i32_5ccd_iterator::op_lt(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_u32_289a_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_u32_289a_iterator,
        second: PersistentMap_u32_289a_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_u32_289a_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_u32_289a_iterator::op_lt(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_Node_ptr_FieldInfo_iterator,
        second: PersistentMap_Node_ptr_FieldInfo_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Node_ptr_FieldInfo_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Node_ptr_FieldInfo_iterator::op_lt(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_Node_ptr_aaa8_iterator,
        second: PersistentMap_Node_ptr_aaa8_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Node_ptr_aaa8_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Node_ptr_aaa8_iterator::op_lt(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_Node_ptr_b61d_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_Node_ptr_b61d_iterator,
        second: PersistentMap_Node_ptr_b61d_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Node_ptr_b61d_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Node_ptr_b61d_iterator::op_lt(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_Node_ptr_FieldOrElementValue_iterator,
        second: PersistentMap_Node_ptr_FieldOrElementValue_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_eq(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_lt(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_Variable_Node_ptr_double_iterator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_Variable_Node_ptr_iterator,
        second: PersistentMap_Variable_Node_ptr_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Variable_Node_ptr_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Variable_Node_ptr_iterator::op_lt(&raw const (*this).first_, &raw const (*this).second_)
        {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }
}

impl PersistentMap_i32_5ccd_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_i32_5ccd_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_i32_5ccd_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_u32_289a_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_u32_289a_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_u32_289a_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_Node_ptr_FieldInfo_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Node_ptr_FieldInfo_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_Node_ptr_FieldInfo_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_Node_ptr_aaa8_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Node_ptr_aaa8_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_Node_ptr_aaa8_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_Node_ptr_b61d_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Node_ptr_b61d_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_Node_ptr_b61d_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_ne(
            &raw const (*this).first_,
            &raw const (*other).first_,
        ) || PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_ne(
            &raw const (*this).second_,
            &raw const (*other).second_,
        )
    }
}

impl PersistentMap_Variable_Node_ptr_double_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Variable_Node_ptr_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_Variable_Node_ptr_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn Set(this: *mut Self, key: i32, mut new_value: PersistentMap_Node_ptr_FieldOrElementValue) {
        Self::Modify_Lambda(this, key, PersistentMap_i32_5ccd_Set_Lambda { new_value: &raw mut new_value });
    }
}

impl PersistentMap_71cd {
    pub unsafe fn Set(this: *mut Self, key: pair_Node_ptr_usize, mut new_value: BranchCondition) {
        Self::Modify_Lambda(this, key, PersistentMap_71cd_Set_Lambda { new_value: &raw mut new_value });
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub unsafe fn Set(this: *mut Self, key: pair_Node_ptr_usize, mut new_value: NodeWithType) {
        Self::Modify_Lambda(
            this,
            key,
            PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda { new_value: &raw mut new_value },
        );
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn Set(this: *mut Self, key: u32, mut new_value: PersistentMap_Node_ptr_FieldInfo) {
        Self::Modify_Lambda(this, key, PersistentMap_u32_289a_Set_Lambda { new_value: &raw mut new_value });
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn Set(this: *mut Self, key: *mut Node, mut new_value: CsaLoadElimination_FieldInfo) {
        Self::Modify_Lambda(this, key, PersistentMap_Node_ptr_FieldInfo_Set_Lambda { new_value: &raw mut new_value });
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn Set(this: *mut Self, key: *mut Node, mut new_value: PersistentMap_Node_ptr_FieldInfo) {
        Self::Modify_Lambda(this, key, PersistentMap_Node_ptr_aaa8_Set_Lambda { new_value: &raw mut new_value });
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn Set(this: *mut Self, key: *mut Node, mut new_value: WasmLoadElimination_FieldOrElementValue) {
        Self::Modify_Lambda(
            this,
            key,
            PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda { new_value: &raw mut new_value },
        );
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn Set(this: *mut Self, key: Variable, mut new_value: *mut Node) {
        Self::Modify_Lambda(this, key, PersistentMap_Variable_Node_ptr_Set_Lambda { new_value: &raw mut new_value });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_aaa8_Set_Lambda {
    pub new_value: *mut PersistentMap_Node_ptr_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_u32_289a_Set_Lambda {
    pub new_value: *mut PersistentMap_Node_ptr_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldInfo_Set_Lambda {
    pub new_value: *mut CsaLoadElimination_FieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_71cd_Set_Lambda {
    pub new_value: *mut BranchCondition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_5ccd_Set_Lambda {
    pub new_value: *mut PersistentMap_Node_ptr_FieldOrElementValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda {
    pub new_value: *mut WasmLoadElimination_FieldOrElementValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda {
    pub new_value: *mut NodeWithType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Variable_Node_ptr_Set_Lambda {
    pub new_value: *mut *mut Node,
}

impl PersistentMap_i32_5ccd_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut PersistentMap_Node_ptr_FieldOrElementValue) {
        *value = *(*this).new_value;
    }
}

impl PersistentMap_71cd_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut BranchCondition) {
        BranchCondition::op_assign(value, (*this).new_value);
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut NodeWithType) { *value = *(*this).new_value; }
}

impl PersistentMap_u32_289a_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut PersistentMap_Node_ptr_FieldInfo) { *value = *(*this).new_value; }
}

impl PersistentMap_Node_ptr_FieldInfo_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut CsaLoadElimination_FieldInfo) {
        CsaLoadElimination_FieldInfo::op_assign(value, (*this).new_value);
    }
}

impl PersistentMap_Node_ptr_aaa8_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut PersistentMap_Node_ptr_FieldInfo) { *value = *(*this).new_value; }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut WasmLoadElimination_FieldOrElementValue) {
        *value = *(*this).new_value;
    }
}

impl PersistentMap_Variable_Node_ptr_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut *mut Node) { *value = *(*this).new_value; }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: i32, f: PersistentMap_i32_5ccd_Set_Lambda) {
        let key_hash = PersistentMap_i32_5ccd_HashValue::new(rt::zeroed!(hash_i32).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_19063);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_i32_9ed1 = std::ptr::null_mut::<ZoneMap_i32_9ed1>();
        let old_value: *const PersistentMap_Node_ptr_FieldOrElementValue =
            Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_i32_5ccd_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_4aea::call(&mut rt::zeroed!(may_be_unequal_4aea), old_value, &raw const new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMap_i32_5ccd_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_274a((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_i32_9ed1::op_assign(more, (*old).more);
            } else {
                map_i32_2cce::erase(
                    more as *mut map_i32_2cce,
                    PersistentMap_i32_5ccd_KeyValue::key(&raw const (*old).key_value),
                );
                map_i32_2cce::emplace_i32_ref_51c8(
                    more as *mut map_i32_2cce,
                    PersistentMap_i32_5ccd_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_i32_5ccd_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_i32_2cce::erase(more as *mut map_i32_2cce, &raw const key);
            map_i32_2cce::emplace_i32_ref_7dbf(more as *mut map_i32_2cce, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMap_i32_5ccd_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_i32_5ccd_FocusedTree>()),
        );
        let tree: *mut PersistentMap_i32_5ccd_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_fe068((*this).zone_, size)
                as *mut PersistentMap_i32_5ccd_FocusedTree,
            PersistentMap_i32_5ccd_FocusedTree {
                key_value: PersistentMap_i32_5ccd_KeyValue::new(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_i32_5ccd_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_71cd {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: pair_Node_ptr_usize, f: PersistentMap_71cd_Set_Lambda) {
        let key_hash = PersistentMap_71cd_HashValue::new(rt::zeroed!(hash_pair_Node_ptr_usize).call(&raw const key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_49f08);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_cee4 = std::ptr::null_mut::<ZoneMap_cee4>();
        let old_value: *const BranchCondition = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_71cd_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_BranchCondition::call(
            &mut rt::zeroed!(may_be_unequal_BranchCondition),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && op_eq_Node_ptr_usize_Node_ptr_usize(
                    *PersistentMap_71cd_KeyValue::key(&raw const (*old).key_value),
                    key,
                ))
        {
            more = Zone::New_a027((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_cee4::op_assign(more, (*old).more);
            } else {
                map_b2f2::erase(more as *mut map_b2f2, PersistentMap_71cd_KeyValue::key(&raw const (*old).key_value));
                map_b2f2::emplace_fe7e(
                    more as *mut map_b2f2,
                    PersistentMap_71cd_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_71cd_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_b2f2::erase(more as *mut map_b2f2, &raw const key);
            map_b2f2::emplace_970b(more as *mut map_b2f2, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMap_71cd_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const PersistentMap_71cd_FocusedTree>()),
        );
        let tree: *mut PersistentMap_71cd_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_74fef((*this).zone_, size)
                as *mut PersistentMap_71cd_FocusedTree,
            PersistentMap_71cd_FocusedTree {
                key_value: PersistentMap_71cd_KeyValue::new(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_71cd_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_71cd_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_49f08::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub unsafe fn Modify_Lambda(
        this: *mut Self,
        mut key: pair_Node_ptr_usize,
        f: PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda,
    ) {
        let key_hash = PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue::new(
            rt::zeroed!(hash_pair_Node_ptr_usize).call(&raw const key),
        );
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_8b457);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_pair_Node_ptr_usize_NodeWithType =
            std::ptr::null_mut::<ZoneMap_pair_Node_ptr_usize_NodeWithType>();
        let old_value: *const NodeWithType = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_NodeWithType::call(
            &mut rt::zeroed!(may_be_unequal_NodeWithType),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && op_eq_Node_ptr_usize_Node_ptr_usize(
                    *PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::key(&raw const (*old).key_value),
                    key,
                ))
        {
            more = Zone::New_b4cd((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_pair_Node_ptr_usize_NodeWithType::op_assign(more, (*old).more);
            } else {
                map_f200::erase(
                    more as *mut map_f200,
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::key(&raw const (*old).key_value),
                );
                map_f200::emplace_2a10(
                    more as *mut map_f200,
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_f200::erase(more as *mut map_f200, &raw const key);
            map_f200::emplace_65c2(more as *mut map_f200, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>()),
        );
        let tree: *mut PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_56b53((*this).zone_, size)
                as *mut PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree,
            PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
                key_value: PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::new(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_8b457::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: u32, f: PersistentMap_u32_289a_Set_Lambda) {
        let key_hash = PersistentMap_u32_289a_HashValue::new(rt::zeroed!(hash_u32).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_59fc2);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_u32_00e1 = std::ptr::null_mut::<ZoneMap_u32_00e1>();
        let old_value: *const PersistentMap_Node_ptr_FieldInfo = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_u32_289a_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_PersistentMap_Node_ptr_FieldInfo::call(
            &mut rt::zeroed!(may_be_unequal_PersistentMap_Node_ptr_FieldInfo),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMap_u32_289a_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_433d((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_u32_00e1::op_assign(more, (*old).more);
            } else {
                map_u32_2fd9::erase(
                    more as *mut map_u32_2fd9,
                    PersistentMap_u32_289a_KeyValue::key(&raw const (*old).key_value),
                );
                map_u32_2fd9::emplace_u32_ref_d064(
                    more as *mut map_u32_2fd9,
                    PersistentMap_u32_289a_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_u32_289a_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_u32_2fd9::erase(more as *mut map_u32_2fd9, &raw const key);
            map_u32_2fd9::emplace_u32_ref_4518(more as *mut map_u32_2fd9, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMap_u32_289a_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_u32_289a_FocusedTree>()),
        );
        let tree: *mut PersistentMap_u32_289a_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_ed43a((*this).zone_, size)
                as *mut PersistentMap_u32_289a_FocusedTree,
            PersistentMap_u32_289a_FocusedTree {
                key_value: PersistentMap_u32_289a_KeyValue::new(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_u32_289a_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_u32_289a_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: *mut Node, f: PersistentMap_Node_ptr_FieldInfo_Set_Lambda) {
        let key_hash = PersistentMap_Node_ptr_FieldInfo_HashValue::new(rt::zeroed!(hash_Node_ptr).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_30b83);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut internal_ZoneMap_Node_ptr_FieldInfo_f41a2 =
            std::ptr::null_mut::<internal_ZoneMap_Node_ptr_FieldInfo_f41a2>();
        let old_value: *const CsaLoadElimination_FieldInfo = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Node_ptr_FieldInfo_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_FieldInfo::call(&mut rt::zeroed!(may_be_unequal_FieldInfo), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_a6fa((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                internal_ZoneMap_Node_ptr_FieldInfo_f41a2::op_assign(more, (*old).more);
            } else {
                map_Node_ptr_529c::erase(
                    more as *mut map_Node_ptr_529c,
                    PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*old).key_value),
                );
                map_Node_ptr_529c::__Cr_emplace_Node_ptr_ref_FieldInfo_ref_Node_ptr_ref_FieldInfo_ref_1185_1b823(
                    more as *mut map_Node_ptr_529c,
                    PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Node_ptr_FieldInfo_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Node_ptr_529c::erase(more as *mut map_Node_ptr_529c, &raw const key);
            map_Node_ptr_529c::__Cr_emplace_Node_ptr_ref_FieldInfo_ref_Node_ptr_ref_FieldInfo_ref_1185_c5ce8(
                more as *mut map_Node_ptr_529c,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_Node_ptr_FieldInfo_FocusedTree>()),
        );
        let tree: *mut PersistentMap_Node_ptr_FieldInfo_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_a3420((*this).zone_, size)
                as *mut PersistentMap_Node_ptr_FieldInfo_FocusedTree,
            PersistentMap_Node_ptr_FieldInfo_FocusedTree {
                key_value: PersistentMap_Node_ptr_FieldInfo_KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Node_ptr_FieldInfo_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: *mut Node, f: PersistentMap_Node_ptr_aaa8_Set_Lambda) {
        let key_hash = PersistentMap_Node_ptr_aaa8_HashValue::new(rt::zeroed!(hash_Node_ptr).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_736e0);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_Node_ptr_862a = std::ptr::null_mut::<ZoneMap_Node_ptr_862a>();
        let old_value: *const PersistentMap_Node_ptr_FieldInfo = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Node_ptr_aaa8_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_PersistentMap_Node_ptr_FieldInfo::call(
            &mut rt::zeroed!(may_be_unequal_PersistentMap_Node_ptr_FieldInfo),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_Node_ptr_aaa8_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_b4e7((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_Node_ptr_862a::op_assign(more, (*old).more);
            } else {
                map_Node_ptr_63ab::erase(
                    more as *mut map_Node_ptr_63ab,
                    PersistentMap_Node_ptr_aaa8_KeyValue::key(&raw const (*old).key_value),
                );
                map_Node_ptr_63ab::emplace_Node_ptr_ref_4376(
                    more as *mut map_Node_ptr_63ab,
                    PersistentMap_Node_ptr_aaa8_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Node_ptr_aaa8_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Node_ptr_63ab::erase(more as *mut map_Node_ptr_63ab, &raw const key);
            map_Node_ptr_63ab::emplace_Node_ptr_ref_4f0b(
                more as *mut map_Node_ptr_63ab,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_Node_ptr_aaa8_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_Node_ptr_aaa8_FocusedTree>()),
        );
        let tree: *mut PersistentMap_Node_ptr_aaa8_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_cd04b((*this).zone_, size)
                as *mut PersistentMap_Node_ptr_aaa8_FocusedTree,
            PersistentMap_Node_ptr_aaa8_FocusedTree {
                key_value: PersistentMap_Node_ptr_aaa8_KeyValue::new(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Node_ptr_aaa8_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn Modify_Lambda(
        this: *mut Self,
        mut key: *mut Node,
        f: PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda,
    ) {
        let key_hash = PersistentMap_Node_ptr_FieldOrElementValue_HashValue::new(rt::zeroed!(hash_Node_ptr).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_f6107);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_Node_ptr_FieldOrElementValue =
            std::ptr::null_mut::<ZoneMap_Node_ptr_FieldOrElementValue>();
        let old_value: *const WasmLoadElimination_FieldOrElementValue =
            Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_FieldOrElementValue::call(
            &mut rt::zeroed!(may_be_unequal_FieldOrElementValue),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_b262((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_Node_ptr_FieldOrElementValue::op_assign(more, (*old).more);
            } else {
                map_Node_ptr_f90f::erase(
                    more as *mut map_Node_ptr_f90f,
                    PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*old).key_value),
                );
                map_Node_ptr_f90f::emplace_Node_ptr_ref_df20(
                    more as *mut map_Node_ptr_f90f,
                    PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Node_ptr_f90f::erase(more as *mut map_Node_ptr_f90f, &raw const key);
            map_Node_ptr_f90f::emplace_Node_ptr_ref_4eaf(
                more as *mut map_Node_ptr_f90f,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>()),
        );
        let tree: *mut PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_5a21d((*this).zone_, size)
                as *mut PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
            PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
                key_value: PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: Variable, f: PersistentMap_Variable_Node_ptr_Set_Lambda) {
        let key_hash = PersistentMap_Variable_Node_ptr_HashValue::new(rt::zeroed!(hash_Variable).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_60ed0);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_Variable_Node_ptr = std::ptr::null_mut::<ZoneMap_Variable_Node_ptr>();
        let old_value: *const *mut Node = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Variable_Node_ptr_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_Node_ptr::call(&mut rt::zeroed!(may_be_unequal_Node_ptr), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && (*PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*old).key_value)).op_eq(key))
        {
            more = Zone::New_5488((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_Variable_Node_ptr::op_assign(more, (*old).more);
            } else {
                map_Variable_1886::erase(
                    more as *mut map_Variable_1886,
                    PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*old).key_value),
                );
                map_Variable_1886::__Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_b12f2(
                    more as *mut map_Variable_1886,
                    PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Variable_Node_ptr_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Variable_1886::erase(more as *mut map_Variable_1886, &raw const key);
            map_Variable_1886::__Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_d7adb(
                more as *mut map_Variable_1886,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_Variable_Node_ptr_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_Variable_Node_ptr_FocusedTree>()),
        );
        let tree: *mut PersistentMap_Variable_Node_ptr_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_90c68((*this).zone_, size)
                as *mut PersistentMap_Variable_Node_ptr_FocusedTree,
            PersistentMap_Variable_Node_ptr_FocusedTree {
                key_value: PersistentMap_Variable_Node_ptr_KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Variable_Node_ptr_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_i32_5ccd_HashValue,
    ) -> *const PersistentMap_i32_5ccd_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_i32_5ccd_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_71cd {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_71cd_HashValue,
    ) -> *const PersistentMap_71cd_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_71cd_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_71cd_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue,
    ) -> *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_u32_289a_HashValue,
    ) -> *const PersistentMap_u32_289a_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_u32_289a_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_u32_289a_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_Node_ptr_FieldInfo_HashValue,
    ) -> *const PersistentMap_Node_ptr_FieldInfo_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Node_ptr_FieldInfo_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_Node_ptr_aaa8_HashValue,
    ) -> *const PersistentMap_Node_ptr_aaa8_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Node_ptr_aaa8_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_Node_ptr_FieldOrElementValue_HashValue,
    ) -> *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_Variable_Node_ptr_HashValue,
    ) -> *const PersistentMap_Variable_Node_ptr_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Variable_Node_ptr_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_i32_5ccd_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_19063,
        length: *mut i32,
    ) -> *const PersistentMap_i32_5ccd_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_i32_5ccd_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_i32_5ccd_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(path, level_ as usize) =
                    PersistentMap_i32_5ccd_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_71cd {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_71cd_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_49f08,
        length: *mut i32,
    ) -> *const PersistentMap_71cd_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_49f08::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_71cd_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_71cd_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_49f08::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_71cd_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_71cd_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_49f08::op_index(path, level_ as usize) =
                    PersistentMap_71cd_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_8b457,
        length: *mut i32,
    ) -> *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_8b457::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_8b457::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_8b457::op_index(path, level_ as usize) =
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_u32_289a_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_59fc2,
        length: *mut i32,
    ) -> *const PersistentMap_u32_289a_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_u32_289a_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_u32_289a_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_u32_289a_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_u32_289a_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(path, level_ as usize) =
                    PersistentMap_u32_289a_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_Node_ptr_FieldInfo_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_30b83,
        length: *mut i32,
    ) -> *const PersistentMap_Node_ptr_FieldInfo_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_Node_ptr_FieldInfo_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Node_ptr_FieldInfo_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(path, level_ as usize) =
                    PersistentMap_Node_ptr_FieldInfo_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_Node_ptr_aaa8_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_736e0,
        length: *mut i32,
    ) -> *const PersistentMap_Node_ptr_aaa8_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_Node_ptr_aaa8_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Node_ptr_aaa8_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(path, level_ as usize) =
                    PersistentMap_Node_ptr_aaa8_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_Node_ptr_FieldOrElementValue_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_f6107,
        length: *mut i32,
    ) -> *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(path, level_ as usize) =
                    PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_Variable_Node_ptr_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_60ed0,
        length: *mut i32,
    ) -> *const PersistentMap_Variable_Node_ptr_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_Variable_Node_ptr_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_Variable_Node_ptr_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(path, level_ as usize) =
                    PersistentMap_Variable_Node_ptr_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_i32_5ccd_FocusedTree,
        key: *const i32,
    ) -> *const PersistentMap_Node_ptr_FieldOrElementValue {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_i32_2cce::find((*tree).more as *const map_i32_2cce, key);
            if op_eq___map_const_iterator_09a6_ref(it, map_i32_2cce::end((*tree).more as *const map_i32_2cce)) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_09a6::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_i32_5ccd_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_i32_5ccd_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_71cd {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_71cd_FocusedTree,
        key: *const pair_Node_ptr_usize,
    ) -> *const BranchCondition {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_b2f2::find((*tree).more as *const map_b2f2, key);
            if op_eq___map_const_iterator_ed8c_ref(it, map_b2f2::end((*tree).more as *const map_b2f2)) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_ed8c::op_arrow(&raw const it)).second
            }
        } else if op_eq_Node_ptr_usize_Node_ptr_usize(
            *key,
            *PersistentMap_71cd_KeyValue::key(&raw const (*tree).key_value),
        ) {
            PersistentMap_71cd_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree,
        key: *const pair_Node_ptr_usize,
    ) -> *const NodeWithType {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_f200::find((*tree).more as *const map_f200, key);
            if op_eq___map_const_iterator_4167_ref(it, map_f200::end((*tree).more as *const map_f200)) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_4167::op_arrow(&raw const it)).second
            }
        } else if op_eq_Node_ptr_usize_Node_ptr_usize(
            *key,
            *PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::key(&raw const (*tree).key_value),
        ) {
            PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_u32_289a_FocusedTree,
        key: *const u32,
    ) -> *const PersistentMap_Node_ptr_FieldInfo {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_u32_2fd9::find((*tree).more as *const map_u32_2fd9, key);
            if op_eq___map_const_iterator_8281_ref(it, map_u32_2fd9::end((*tree).more as *const map_u32_2fd9)) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_8281::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_u32_289a_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_u32_289a_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
        key: *const *mut Node,
    ) -> *const CsaLoadElimination_FieldInfo {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_Node_ptr_529c::find((*tree).more as *const map_Node_ptr_529c, key);
            if op_eq___map_const_iterator_75f7_ref(it, map_Node_ptr_529c::end((*tree).more as *const map_Node_ptr_529c))
            {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_75f7::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_Node_ptr_FieldInfo_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
        key: *const *mut Node,
    ) -> *const PersistentMap_Node_ptr_FieldInfo {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_Node_ptr_63ab::find((*tree).more as *const map_Node_ptr_63ab, key);
            if op_eq___map_const_iterator_34de_ref(it, map_Node_ptr_63ab::end((*tree).more as *const map_Node_ptr_63ab))
            {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_34de::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_Node_ptr_aaa8_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_Node_ptr_aaa8_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
        key: *const *mut Node,
    ) -> *const WasmLoadElimination_FieldOrElementValue {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_Node_ptr_f90f::find((*tree).more as *const map_Node_ptr_f90f, key);
            if op_eq___map_const_iterator_94d5_ref(it, map_Node_ptr_f90f::end((*tree).more as *const map_Node_ptr_f90f))
            {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_94d5::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_Variable_Node_ptr_FocusedTree,
        key: *const Variable,
    ) -> *const *mut Node {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_Variable_1886::find((*tree).more as *const map_Variable_1886, key);
            if op_eq___map_const_iterator_bd98_ref(it, map_Variable_1886::end((*tree).more as *const map_Variable_1886))
            {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_bd98::op_arrow(&raw const it)).second
            }
        } else if (*key).op_eq(*PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*tree).key_value)) {
            PersistentMap_Variable_Node_ptr_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_i32_5ccd_FocusedTree,
        level_: i32,
        bit: PersistentMap_i32_5ccd_Bit,
    ) -> *const PersistentMap_i32_5ccd_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_i32_5ccd_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>()
        }
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_u32_289a_FocusedTree,
        level_: i32,
        bit: PersistentMap_u32_289a_Bit,
    ) -> *const PersistentMap_u32_289a_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_u32_289a_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_u32_289a_FocusedTree>()
        }
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
        level_: i32,
        bit: PersistentMap_Node_ptr_FieldInfo_Bit,
    ) -> *const PersistentMap_Node_ptr_FieldInfo_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_Node_ptr_FieldInfo_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>()
        }
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
        level_: i32,
        bit: PersistentMap_Node_ptr_aaa8_Bit,
    ) -> *const PersistentMap_Node_ptr_aaa8_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_Node_ptr_aaa8_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>()
        }
    }
}

impl PersistentMap_Node_ptr_b61d {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        level_: i32,
        bit: PersistentMap_Node_ptr_b61d_Bit,
    ) -> *const PersistentMap_Node_ptr_b61d_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_Node_ptr_b61d_FocusedTree::path(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_Node_ptr_b61d_FocusedTree>()
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
        level_: i32,
        bit: PersistentMap_Node_ptr_FieldOrElementValue_Bit,
    ) -> *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>()
        }
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_Variable_Node_ptr_FocusedTree,
        level_: i32,
        bit: PersistentMap_Variable_Node_ptr_Bit,
    ) -> *const PersistentMap_Variable_Node_ptr_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_Variable_Node_ptr_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>()
        }
    }
}

impl PersistentMap_i32_5ccd {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_i32_5ccd_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_19063,
    ) -> *const PersistentMap_i32_5ccd_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_19063::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}

impl PersistentMap_u32_289a {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_u32_289a_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_59fc2,
    ) -> *const PersistentMap_u32_289a_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_59fc2::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}

impl PersistentMap_Node_ptr_FieldInfo {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_30b83,
    ) -> *const PersistentMap_Node_ptr_FieldInfo_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_30b83::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_Node_ptr_aaa8_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_736e0,
    ) -> *const PersistentMap_Node_ptr_aaa8_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_736e0::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}

impl PersistentMap_Node_ptr_b61d {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_bf513,
    ) -> *const PersistentMap_Node_ptr_b61d_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_bf513::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_bf513::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_f6107,
    ) -> *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_f6107::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}

impl PersistentMap_Variable_Node_ptr {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_Variable_Node_ptr_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_60ed0,
    ) -> *const PersistentMap_Variable_Node_ptr_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_60ed0::op_index(path, *level_ as usize) =
                        Self::GetChild(current, *level_, Self::kLeft);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        current
    }
}
