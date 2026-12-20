// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::__functional::operations::{__Cr_less_755af, less_pair_Node_ptr_usize};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_const_iterator, __tree_const_iterator_127a,
    __tree_const_iterator_3291, __tree_const_iterator_58f6, __tree_const_iterator_6db2, __tree_const_iterator_90fb,
    __tree_const_iterator_eebf, __tree_node_00c2, __tree_node_1af7, __tree_node_47d6,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node___value_type_i32_u32_void_ptr,
};
use crate::lib::__utility::pair::{pair, pair_Node_ptr_b17a, pair_Node_ptr_d203, pair_const_i32_cecd, pair_const_u32_4915};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{
    __Cr_map_70abd, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator, map_Node_ptr_33f9,
    map_Node_ptr_529c, map_Node_ptr_63ab, map_Node_ptr_f90f, map_Variable_1886, map_b2f2, map_f200, map_i32_2cce,
    map_u32_2fd9,
};
use crate::lib::tuple::{
    make_tuple_Node_ptr_ref_FieldInfo_ref_FieldInfo_ref_1148,
    make_tuple_Node_ptr_ref_FieldOrElementValue_ref_FieldOrEle, make_tuple_Variable_ref, tuple_Node_ptr_2b52,
    tuple_Node_ptr_FieldInfo_FieldInfo, tuple_Node_ptr_ba64, tuple_Node_ptr_e3db, tuple_Variable_Node_ptr_Node_ptr,
    tuple_i32_1706, tuple_u32_93d2,
};
use crate::opaque::{
    __value_type, __value_type_Node_ptr_1ca8, __value_type_Node_ptr_ebf7, __value_type_i32_216e, __value_type_u32_f1ab,
};
use crate::src::base::hashing::{hash, hash_pair_Node_ptr_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::node::Node;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::copies::lib::__utility::pair::op_eq_Node_ptr_usize_Node_ptr_usize;
use crate::src::copies::lib::tuple::{
    get_1_Node_ptr_2c1c, get_1_Node_ptr_6826, get_1_Node_ptr_FieldInfo_FieldInfo, get_1_Node_ptr_bc9e,
    get_1_Variable_Node_ptr_Node_ptr, get_1_i32_ddc6, get_1_u32_7273, get_2_Node_ptr_9049,
    get_2_Node_ptr_FieldInfo_FieldInfo, get_2_Node_ptr_ea02, get_2_Node_ptr_ef8c, get_2_Variable_Node_ptr_Node_ptr,
    get_2_i32_7d4b, get_2_u32_1853, make_tuple_Node_ptr_ref_435b, make_tuple_Node_ptr_ref_4b1d,
    make_tuple_Node_ptr_ref_980f, make_tuple_Node_ptr_ref_c97d, make_tuple_i32_ref_3519, make_tuple_i32_ref_c48c,
    make_tuple_u32_ref_520e, make_tuple_u32_ref_55d8,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_Node_ptr_862a, ZoneMap_Node_ptr_FieldOrElementValue, ZoneMap_Node_ptr_f31d, ZoneMap_Variable_Node_ptr,
    ZoneMap_cee4, ZoneMap_i32_9ed1, ZoneMap_pair_Node_ptr_usize_NodeWithType, ZoneMap_u32_00e1, internal_ZoneMap_10317,
    internal_ZoneMap_Node_ptr_FieldInfo_f41a2, internal_ZoneMap_b5bd3,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::persistent_unittest::PersistentMapTest_Zip_Test_TestBody_bad_hash;
use rt::offset_of;

/// A fast and possibly incomplete equality check. If it returns false, the
/// values are certainly not equal, otherwise we do not know. The template is
/// intended to be specialized for types with expensive equality checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_may_be_unequal_445ab<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl compiler_may_be_unequal_445ab<BranchCondition> {
    #[inline]
    pub unsafe fn call_BranchCondition_ref(
        this: *mut Self,
        a: *const BranchCondition,
        b: *const BranchCondition,
    ) -> bool {
        BranchCondition::op_ne(a, b)
    }
}

impl compiler_may_be_unequal_445ab<CsaLoadElimination_FieldInfo> {
    #[inline]
    pub unsafe fn call_FieldInfo_ref(
        this: *mut Self,
        a: CsaLoadElimination_FieldInfo,
        b: CsaLoadElimination_FieldInfo,
    ) -> bool {
        a.op_ne(b)
    }
}

impl compiler_may_be_unequal_445ab<*mut Node> {
    #[inline]
    pub unsafe fn call_Node_ptr_ref(this: *mut Self, a: *mut Node, b: *mut Node) -> bool { a != b }
}

impl compiler_may_be_unequal_445ab<NodeWithType> {
    #[inline]
    pub unsafe fn call_NodeWithType_ref(this: *mut Self, a: *const NodeWithType, b: *const NodeWithType) -> bool {
        NodeWithType::op_ne(a, b)
    }
}

impl compiler_may_be_unequal_445ab<WasmLoadElimination_FieldOrElementValue> {
    #[inline]
    pub unsafe fn call_FieldOrElementValue_ref(
        this: *mut Self,
        a: WasmLoadElimination_FieldOrElementValue,
        b: WasmLoadElimination_FieldOrElementValue,
    ) -> bool {
        a.op_ne(b)
    }
}

/// PersistentMap is a persistent map datastructure based on hash trees (a binary
/// tree using the bits of a hash value as addresses). The map is a conceptually
/// infinite: All keys are initially mapped to a default value, values are
/// deleted by overwriting them with the default value. The iterators produce
/// exactly the keys that are not the default value. The hash values should have
/// high variance in their high bits, so dense integers are a bad choice.
/// Complexity:
/// - Copy and assignment: O(1)
/// - access: O(log n)
/// - update: O(log n) time and space
/// - iteration: amortized O(1) per step
/// - Zip: O(n)
/// - equality check: O(n)
/// TODO(turbofan): Cache map transitions to avoid re-allocation of the same map.
/// TODO(turbofan): Implement an O(1) equality check based on hash consing or
///              something similar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_PersistentMap_7814f<Value, Hasher> {
    pub tree_: *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
    pub def_value_: Value,
    pub zone_: *mut Zone,
    pub _of: std::marker::PhantomData<Hasher>,
}

pub type PersistentMap_i32_i32 = compiler_PersistentMap_7814f<i32, hash<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_PersistentMap_7e2e3<Key, Value> {
    pub tree_: *const PersistentMap_FocusedTree<
        Key,
        Value,
        hash<Key>,
        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
    >,
    pub def_value_: Value,
    pub zone_: *mut Zone,
}

pub type PersistentMap_i32_5ccd =
    compiler_PersistentMap_7e2e3<i32, compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

pub type PersistentMap_71cd = compiler_PersistentMap_7e2e3<pair<*mut Node, usize>, BranchCondition>;

pub type PersistentMap_pair_Node_ptr_usize_NodeWithType =
    compiler_PersistentMap_7e2e3<pair<*mut Node, usize>, NodeWithType>;

pub type PersistentMap_u32_289a =
    compiler_PersistentMap_7e2e3<u32, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

pub type PersistentMap_Node_ptr_aaa8 =
    compiler_PersistentMap_7e2e3<*mut Node, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Node_ptr_b61d {
    pub tree_: *const PersistentMap_Node_ptr_b61d_FocusedTree,
    pub def_value_: compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    pub zone_: *mut Zone,
}

pub const kHashBits: usize = 32;

pub type PersistentMap_Bit = i32;
pub const kLeft: PersistentMap_Bit = 0;
pub const kRight: PersistentMap_Bit = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_KeyValue<Key, Value, Hasher> {
    pub base: pair<Key, Value>,
    pub _of: std::marker::PhantomData<Hasher>,
}

pub type PersistentMap_i32_i32_KeyValue = PersistentMap_KeyValue<i32, i32, hash<i32>>;

impl<Key: Copy, Value: Copy, Hasher: Copy> PersistentMap_KeyValue<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn compiler_new_T_T_00b71(p1: Key, p2: Value) -> Self {
        Self { base: pair::<Key, Value>::__Cr_new_T_T_155_a811d(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn key(this: *const Self) -> *const Key { &raw const (*this).base.first }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const Value { &raw const (*this).base.second }
}

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_KeyValue =
    PersistentMap_KeyValue<i32, u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>;

pub type PersistentMap_i32_5ccd_KeyValue = PersistentMap_KeyValue<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
>;

impl<Key: Copy, Value: Copy> PersistentMap_KeyValue<Key, Value, hash<Key>> {
    #[inline]
    pub unsafe fn compiler_new_T_T_67337(p1: Key, p2: *mut Value) -> Self {
        Self { base: pair::<Key, Value>::__Cr_new_T_T_155_eb143(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type PersistentMap_71cd_KeyValue =
    PersistentMap_KeyValue<pair<*mut Node, usize>, BranchCondition, hash_pair_Node_ptr_usize>;

pub type PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue =
    PersistentMap_KeyValue<pair<*mut Node, usize>, NodeWithType, hash_pair_Node_ptr_usize>;

pub type PersistentMap_u32_289a_KeyValue =
    PersistentMap_KeyValue<u32, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>, hash<u32>>;

pub type PersistentMap_Node_ptr_FieldInfo_KeyValue =
    PersistentMap_KeyValue<*mut Node, CsaLoadElimination_FieldInfo, hash<*mut Node>>;

pub type PersistentMap_Node_ptr_aaa8_KeyValue = PersistentMap_KeyValue<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
>;

pub type PersistentMap_Node_ptr_b61d_KeyValue = PersistentMap_KeyValue<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<*mut Node>,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_KeyValue =
    PersistentMap_KeyValue<*mut Node, WasmLoadElimination_FieldOrElementValue, hash<*mut Node>>;

pub type PersistentMap_Variable_Node_ptr_KeyValue = PersistentMap_KeyValue<Variable, *mut Node, hash<Variable>>;

impl PersistentMap_i32_5ccd {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
        key: *const i32,
    ) -> *const compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue> {
        let key_hash = PersistentMap_i32_5ccd_HashValue::new(rt::zeroed!(hash<i32>).call_i32_ref(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(&raw const (*this).def_value_, &raw const (*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_i32_5ccd_ZipIterable::compiler_begin_6b81f(&raw mut range_1);
        let end_1 = PersistentMap_i32_5ccd_ZipIterable::compiler_end_0710b(&raw mut range_1);
        while PersistentMap_i32_5ccd_double_iterator::compiler_op_ne_double_iterator_ref_c5cfc(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple = PersistentMap_i32_5ccd_double_iterator::compiler_op_deref_0a50b(&raw mut begin_1);
            if compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(get_1_i32_ddc6(&raw mut triple), get_2_i32_7d4b(&raw mut triple)) {
                return false;
            }
            PersistentMap_i32_5ccd_double_iterator::compiler_op_inc_1421e(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn compiler_begin_const_7b038(this: *const Self) -> PersistentMap_i32_5ccd_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_i32_5ccd_iterator::compiler_begin_FocusedTree_ptr_PersistentMap_Node_ptr_FieldOrE_10775(
            (*this).tree_,
            (*this).def_value_,
        )
    }

    /// Add or overwrite an existing key-value pair.
    pub unsafe fn Set_i32(
        this: *mut Self,
        key: i32,
        mut new_value: compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) {
        Self::Modify_Lambda(
            this,
            key,
            PersistentMap_i32_5ccd_Set_Lambda { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: i32, f: PersistentMap_i32_5ccd_Set_Lambda) {
        let key_hash = PersistentMap_i32_5ccd_HashValue::new(rt::zeroed!(hash<i32>).call_i32_ref(key));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_i32_5ccd_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_i32_9ed1 = std::ptr::null_mut::<ZoneMap_i32_9ed1>();
        let old_value = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_i32_5ccd_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_4aea::call(&mut rt::zeroed!(may_be_unequal_4aea), old_value, &raw const new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMap_i32_5ccd_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::internal_New_Zone_ptr_102_01757::<
                i32,
                compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
                __Cr_less_755af<i32>,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_i32_9ed1::internal_op_assign_T_9f2df(more, (*old).more);
            } else {
                map_i32_2cce::__Cr_erase_i32_ref_b4705(
                    more as *mut map_i32_2cce,
                    PersistentMap_i32_5ccd_KeyValue::key(&raw const (*old).key_value),
                );
                map_i32_2cce::emplace_i32_ref_51c8(
                    more as *mut map_i32_2cce,
                    PersistentMap_i32_5ccd_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_i32_5ccd_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_i32_2cce::__Cr_erase_i32_ref_b4705(more as *mut map_i32_2cce, &raw const key);
            map_i32_2cce::emplace_i32_ref_7dbf(more as *mut map_i32_2cce, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMap_i32_5ccd_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_i32_5ccd_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_i32_5ccd_FocusedTree,
            PersistentMap_i32_5ccd_FocusedTree {
                key_value: PersistentMap_i32_5ccd_KeyValue::compiler_new_T_T_67337(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_i32_5ccd_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_i32_5ccd_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_i32_5ccd_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }

    /// Load value from the leaf node on the focused path of {tree}.
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_i32_5ccd_FocusedTree,
        key: *const i32,
    ) -> *const compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue> {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_i32_2cce::__Cr_find_i32_ref_const_309c6((*tree).more as *const map_i32_2cce, key);
            if __Cr_op_eq_T_T_70eaf::<
                i32,
                compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
                __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
            >(it, map_i32_2cce::end_const((*tree).more as *const map_i32_2cce))
            {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator::<__tree_const_iterator_58f6>::__Cr_op_arrow_const_d574b(
                    &raw const it,
                ))
                .second
            }
        } else if *key == *PersistentMap_i32_5ccd_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_i32_5ccd_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl<Value: Copy> compiler_PersistentMap_7e2e3<pair<*mut Node, usize>, Value> {
    #[inline]
    pub unsafe fn Get_pair_Node_ptr_usize_ref(this: *const Self, key: *const pair<*mut Node, usize>) -> *const Value {
        let key_hash = PersistentMap_HashValue::<pair<*mut Node, usize>, Value, hash_pair_Node_ptr_usize>::new(
            rt::zeroed!(hash_pair_Node_ptr_usize).call_pair_Node_ptr_usize_ref(key),
        );
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue_pair_Node_ptr_usize_ref(this, tree, key)
    }

    pub unsafe fn GetFocusedValue_pair_Node_ptr_usize_ref(
        this: *const Self,
        tree: *const PersistentMap_FocusedTree<
            pair<*mut Node, usize>,
            Value,
            hash_pair_Node_ptr_usize,
            internal_ZoneMap_b5bd3<pair<*mut Node, usize>, Value, less_pair_Node_ptr_usize>,
        >,
        key: *const pair<*mut Node, usize>,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = __Cr_map_70abd::<
                pair<*mut Node, usize>,
                Value,
                less_pair_Node_ptr_usize,
                __Cr___tree_node_c55ed<
                    __value_type<pair<*mut Node, usize>, Value>,
                    pair<pair<*mut Node, usize>, Value>,
                >,
            >::find_pair_Node_ptr_usize_ref(
                (*tree).more
                    as *const __Cr_map_70abd<
                        pair<*mut Node, usize>,
                        Value,
                        less_pair_Node_ptr_usize,
                        __Cr___tree_node_c55ed<
                            __value_type<pair<*mut Node, usize>, Value>,
                            pair<pair<*mut Node, usize>, Value>,
                        >,
                    >,
                key,
            );
            if __Cr_op_eq_T_T_70eaf::<
                pair<*mut Node, usize>,
                Value,
                __Cr___tree_node_c55ed<
                    __value_type<pair<*mut Node, usize>, Value>,
                    pair<pair<*mut Node, usize>, Value>,
                >,
            >(
                it,
                __Cr_map_70abd::<
                    pair<*mut Node, usize>,
                    Value,
                    less_pair_Node_ptr_usize,
                    __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, Value>,
                        pair<pair<*mut Node, usize>, Value>,
                    >,
                >::end_const(
                    (*tree).more
                        as *const __Cr_map_70abd<
                            pair<*mut Node, usize>,
                            Value,
                            less_pair_Node_ptr_usize,
                            __Cr___tree_node_c55ed<
                                __value_type<pair<*mut Node, usize>, Value>,
                                pair<pair<*mut Node, usize>, Value>,
                            >,
                        >,
                ),
            ) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<pair<*mut Node, usize>, Value>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<pair<*mut Node, usize>, Value>,
                            pair<pair<*mut Node, usize>, Value>,
                        >,
                    >,
                >::__Cr_op_arrow_const_d574b(&raw const it))
                .second
            }
        } else if op_eq_Node_ptr_usize_Node_ptr_usize(
            *key,
            *PersistentMap_KeyValue::<pair<*mut Node, usize>, Value, hash_pair_Node_ptr_usize>::key(
                &raw const (*tree).key_value,
            ),
        ) {
            PersistentMap_KeyValue::<pair<*mut Node, usize>, Value, hash_pair_Node_ptr_usize>::value(
                &raw const (*tree).key_value,
            )
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_u32_289a {
    #[inline]
    pub unsafe fn Get_u32_ref(
        this: *const Self,
        key: *const u32,
    ) -> *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo> {
        let key_hash = PersistentMap_u32_289a_HashValue::new(rt::zeroed!(hash<u32>).call_u32_ref(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue_u32_ref(this, tree, key)
    }

    #[inline]
    pub unsafe fn op_eq_PersistentMap_u32_289a_ref(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::op_ne_PersistentMap_Node_ptr_FieldInfo_ref(&raw const (*this).def_value_, &raw const (*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_u32_289a_ZipIterable::compiler_begin_01531(&raw mut range_1);
        let end_1 = PersistentMap_u32_289a_ZipIterable::compiler_end_0a313(&raw mut range_1);
        while PersistentMap_u32_289a_double_iterator::compiler_op_ne_double_iterator_ref_4453b(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple = PersistentMap_u32_289a_double_iterator::compiler_op_deref_0fc58(&raw mut begin_1);
            if compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::op_ne_PersistentMap_Node_ptr_FieldInfo_ref(get_1_u32_7273(&raw mut triple), get_2_u32_1853(&raw mut triple)) {
                return false;
            }
            PersistentMap_u32_289a_double_iterator::compiler_op_inc_14115(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn Set_u32(
        this: *mut Self,
        key: u32,
        mut new_value: compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) {
        Self::Modify_Lambda_u32(
            this,
            key,
            PersistentMap_u32_289a_Set_Lambda { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn Modify_Lambda_u32(this: *mut Self, mut key: u32, f: PersistentMap_u32_289a_Set_Lambda) {
        let key_hash = PersistentMap_u32_289a_HashValue::new(rt::zeroed!(hash<u32>).call_u32_ref(key));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_u32_289a_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_u32_00e1 = std::ptr::null_mut::<ZoneMap_u32_00e1>();
        let old_value = Self::GetFocusedValue_u32_ref(this, old, &raw const key);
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
            more = Zone::internal_New_Zone_ptr_102_01757::<
                u32,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                __Cr_less_755af<u32>,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_u32_00e1::internal_op_assign_T_9f2df(more, (*old).more);
            } else {
                map_u32_2fd9::__Cr_erase_u32_ref_b91fc(
                    more as *mut map_u32_2fd9,
                    PersistentMap_u32_289a_KeyValue::key(&raw const (*old).key_value),
                );
                map_u32_2fd9::emplace_u32_ref_d064(
                    more as *mut map_u32_2fd9,
                    PersistentMap_u32_289a_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_u32_289a_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_u32_2fd9::__Cr_erase_u32_ref_b91fc(more as *mut map_u32_2fd9, &raw const key);
            map_u32_2fd9::emplace_u32_ref_4518(more as *mut map_u32_2fd9, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMap_u32_289a_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_u32_289a_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_u32_289a_FocusedTree,
            PersistentMap_u32_289a_FocusedTree {
                key_value: PersistentMap_u32_289a_KeyValue::compiler_new_T_T_67337(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_u32_289a_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_u32_289a_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_u32_289a_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }

    pub unsafe fn GetFocusedValue_u32_ref(
        this: *const Self,
        tree: *const PersistentMap_u32_289a_FocusedTree,
        key: *const u32,
    ) -> *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo> {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_u32_2fd9::find_u32_ref_const((*tree).more as *const map_u32_2fd9, key);
            if __Cr_op_eq_T_T_70eaf::<
                u32,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
            >(it, map_u32_2fd9::end_const((*tree).more as *const map_u32_2fd9))
            {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator::<__tree_const_iterator_3291>::__Cr_op_arrow_const_d574b(
                    &raw const it,
                ))
                .second
            }
        } else if *key == *PersistentMap_u32_289a_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_u32_289a_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl<Value: Copy> compiler_PersistentMap_7e2e3<*mut Node, Value> {
    #[inline]
    pub unsafe fn Get_Node_ptr_ref(this: *const Self, key: *const *mut Node) -> *const Value {
        let key_hash = PersistentMap_HashValue::<*mut Node, Value, hash<*mut Node>>::new(
            rt::zeroed!(hash<*mut Node>).base_call_T_const_2e019(*key),
        );
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue_Node_ptr_ref(this, tree, key)
    }

    pub unsafe fn GetFocusedValue_Node_ptr_ref(
        this: *const Self,
        tree: *const PersistentMap_FocusedTree<
            *mut Node,
            Value,
            hash<*mut Node>,
            internal_ZoneMap_b5bd3<*mut Node, Value, __Cr_less_755af<*mut Node>>,
        >,
        key: *const *mut Node,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = __Cr_map_70abd::<
                *mut Node,
                Value,
                __Cr_less_755af<*mut Node>,
                __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            >::find_Node_ptr_ref(
                (*tree).more
                    as *const __Cr_map_70abd<
                        *mut Node,
                        Value,
                        __Cr_less_755af<*mut Node>,
                        __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                    >,
                key,
            );
            if __Cr_op_eq_T_T_70eaf::<
                *mut Node,
                Value,
                __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            >(
                it,
                __Cr_map_70abd::<
                    *mut Node,
                    Value,
                    __Cr_less_755af<*mut Node>,
                    __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                >::end_const(
                    (*tree).more
                        as *const __Cr_map_70abd<
                            *mut Node,
                            Value,
                            __Cr_less_755af<*mut Node>,
                            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                        >,
                ),
            ) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<*mut Node, Value>,
                        *mut __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                    >,
                >::__Cr_op_arrow_const_d574b(&raw const it))
                .second
            }
        } else if *key
            == *PersistentMap_KeyValue::<*mut Node, Value, hash<*mut Node>>::key(&raw const (*tree).key_value)
        {
            PersistentMap_KeyValue::<*mut Node, Value, hash<*mut Node>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl compiler_PersistentMap_7e2e3<Variable, *mut Node> {
    #[inline]
    pub unsafe fn Get_Variable_ref(this: *const Self, key: *const Variable) -> *const *mut Node {
        let key_hash =
            PersistentMap_Variable_Node_ptr_HashValue::new(rt::zeroed!(hash<Variable>).call_Variable_ref(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue_Variable_ref(this, tree, key)
    }

    #[inline]
    pub unsafe fn op_eq_PersistentMap_Variable_Node_ptr_ref(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if (*this).def_value_ != (*other).def_value_ {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Variable_Node_ptr_ZipIterable::compiler_begin_b6365(&raw mut range_1);
        let end_1 = PersistentMap_Variable_Node_ptr_ZipIterable::compiler_end_39329(&raw mut range_1);
        while PersistentMap_Variable_Node_ptr_double_iterator::compiler_op_ne_double_iterator_ref_ff693(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple = PersistentMap_Variable_Node_ptr_double_iterator::compiler_op_deref_ba07d(&raw mut begin_1);
            if *get_1_Variable_Node_ptr_Node_ptr(&raw mut triple) != *get_2_Variable_Node_ptr_Node_ptr(&raw mut triple)
            {
                return false;
            }
            PersistentMap_Variable_Node_ptr_double_iterator::compiler_op_inc_c28ca(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        !Self::op_eq_PersistentMap_Variable_Node_ptr_ref(this, other)
    }

    #[inline]
    pub unsafe fn compiler_begin_const_8f60f(this: *const Self) -> PersistentMap_Variable_Node_ptr_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Variable_Node_ptr_iterator::begin_Node_ptr((*this).tree_, (*this).def_value_)
    }

    pub unsafe fn Set(this: *mut Self, key: Variable, mut new_value: *mut Node) {
        Self::Modify_Lambda_Variable(
            this,
            key,
            PersistentMap_Variable_Node_ptr_Set_Lambda { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn Modify_Lambda_Variable(
        this: *mut Self,
        mut key: Variable,
        f: PersistentMap_Variable_Node_ptr_Set_Lambda,
    ) {
        let key_hash =
            PersistentMap_Variable_Node_ptr_HashValue::new(rt::zeroed!(hash<Variable>).call_Variable_ref(key));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_Variable_Node_ptr_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_Variable_Node_ptr = std::ptr::null_mut::<ZoneMap_Variable_Node_ptr>();
        let old_value = Self::GetFocusedValue_Variable_ref(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Variable_Node_ptr_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<*mut Node>::call_Node_ptr_ref(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<*mut Node>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && (*PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*old).key_value)).op_eq(key))
        {
            more = Zone::internal_New_Zone_ptr_102_01757::<Variable, *mut Node, __Cr_less_755af<Variable>>(
                (*this).zone_,
                (*this).zone_,
            );
            if !(*old).more.is_null() {
                ZoneMap_Variable_Node_ptr::internal_op_assign_T_b7149(more, (*old).more);
            } else {
                map_Variable_1886::erase_Variable_ref(
                    more as *mut map_Variable_1886,
                    PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*old).key_value),
                );
                map_Variable_1886::__Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_b12f2(
                    more as *mut map_Variable_1886,
                    PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Variable_Node_ptr_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Variable_1886::erase_Variable_ref(more as *mut map_Variable_1886, &raw const key);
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
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_Variable_Node_ptr_FocusedTree,
            PersistentMap_Variable_Node_ptr_FocusedTree {
                key_value: PersistentMap_Variable_Node_ptr_KeyValue::compiler_new_T_T_00b71(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Variable_Node_ptr_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Variable_Node_ptr_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_Variable_Node_ptr_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }

    pub unsafe fn GetFocusedValue_Variable_ref(
        this: *const Self,
        tree: *const PersistentMap_Variable_Node_ptr_FocusedTree,
        key: *const Variable,
    ) -> *const *mut Node {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_Variable_1886::find_Variable_ref((*tree).more as *const map_Variable_1886, key);
            if __Cr_op_eq_T_T_70eaf::<Variable, *mut Node, __tree_node_1af7>(
                it,
                map_Variable_1886::end_const((*tree).more as *const map_Variable_1886),
            ) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator::<__tree_const_iterator_127a>::__Cr_op_arrow_const_d574b(
                    &raw const it,
                ))
                .second
            }
        } else if (*key).op_eq(*PersistentMap_Variable_Node_ptr_KeyValue::key(&raw const (*tree).key_value)) {
            PersistentMap_Variable_Node_ptr_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo> {
    #[inline]
    pub unsafe fn op_eq_PersistentMap_Node_ptr_FieldInfo_ref(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if (*this).def_value_.op_ne((*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_FieldInfo_ZipIterable::compiler_begin_90e7a(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_FieldInfo_ZipIterable::compiler_end_cd67d(&raw mut range_1);
        while PersistentMap_Node_ptr_FieldInfo_double_iterator::compiler_op_ne_double_iterator_ref_f3a8f(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple =
                PersistentMap_Node_ptr_FieldInfo_double_iterator::compiler_op_deref_89773(&raw mut begin_1);
            if (*get_1_Node_ptr_FieldInfo_FieldInfo(&raw mut triple))
                .op_ne(*get_2_Node_ptr_FieldInfo_FieldInfo(&raw mut triple))
            {
                return false;
            }
            PersistentMap_Node_ptr_FieldInfo_double_iterator::compiler_op_inc_1ad0b(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn op_ne_PersistentMap_Node_ptr_FieldInfo_ref(this: *const Self, other: *const Self) -> bool {
        !Self::op_eq_PersistentMap_Node_ptr_FieldInfo_ref(this, other)
    }

    #[inline]
    pub unsafe fn compiler_begin_const_ca302(this: *const Self) -> PersistentMap_Node_ptr_FieldInfo_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_FieldInfo_iterator::begin_FieldInfo((*this).tree_, (*this).def_value_)
    }

    pub unsafe fn Set_Node_ptr_FieldInfo(this: *mut Self, key: *mut Node, mut new_value: CsaLoadElimination_FieldInfo) {
        Self::compiler_Modify_Lambda_Node_ptr_Lambda_407_2e87d(
            this,
            key,
            PersistentMap_Node_ptr_FieldInfo_Set_Lambda {
                new_value: &raw mut new_value,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn compiler_Modify_Lambda_Node_ptr_Lambda_407_2e87d(
        this: *mut Self,
        mut key: *mut Node,
        f: PersistentMap_Node_ptr_FieldInfo_Set_Lambda,
    ) {
        let key_hash =
            PersistentMap_Node_ptr_FieldInfo_HashValue::new(rt::zeroed!(hash<*mut Node>).base_call_T_const_2e019(key));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_Node_ptr_FieldInfo_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut internal_ZoneMap_Node_ptr_FieldInfo_f41a2 =
            std::ptr::null_mut::<internal_ZoneMap_Node_ptr_FieldInfo_f41a2>();
        let old_value = Self::GetFocusedValue_Node_ptr_ref(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Node_ptr_FieldInfo_Set_Lambda::call_FieldInfo_ptr(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<CsaLoadElimination_FieldInfo>::call_FieldInfo_ref(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<CsaLoadElimination_FieldInfo>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::internal_New_Zone_ptr_102_01757::<
                *mut Node,
                CsaLoadElimination_FieldInfo,
                __Cr_less_755af<*mut Node>,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                internal_ZoneMap_Node_ptr_FieldInfo_f41a2::internal_op_assign_T_9f2df(more, (*old).more);
            } else {
                map_Node_ptr_529c::erase_Node_ptr_ref(
                    more as *mut map_Node_ptr_529c,
                    PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*old).key_value),
                );
                map_Node_ptr_529c::emplace_Node_ptr_ref(
                    more as *mut map_Node_ptr_529c,
                    PersistentMap_Node_ptr_FieldInfo_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Node_ptr_FieldInfo_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Node_ptr_529c::erase_Node_ptr_ref(more as *mut map_Node_ptr_529c, &raw const key);
            map_Node_ptr_529c::__Cr_emplace_T_T_1185_2289f::<*mut Node, *mut CsaLoadElimination_FieldInfo>(
                more as *mut map_Node_ptr_529c,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_Node_ptr_FieldInfo_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_Node_ptr_FieldInfo_FocusedTree,
            PersistentMap_Node_ptr_FieldInfo_FocusedTree {
                key_value: PersistentMap_Node_ptr_FieldInfo_KeyValue::compiler_new_T_T_00b71(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Node_ptr_FieldInfo_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Node_ptr_FieldInfo_FocusedTree::path(tree, i) = *__Cr_array_b7f31::<
                *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
                32,
            >::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_Node_ptr_aaa8 {
    #[inline]
    pub unsafe fn op_eq_PersistentMap_Node_ptr_aaa8_ref(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::op_ne_PersistentMap_Node_ptr_FieldInfo_ref(&raw const (*this).def_value_, &raw const (*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_aaa8_ZipIterable::compiler_begin_460f8(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_aaa8_ZipIterable::compiler_end_cd67d(&raw mut range_1);
        while PersistentMap_Node_ptr_aaa8_double_iterator::compiler_op_ne_double_iterator_ref_f3a8f(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple = PersistentMap_Node_ptr_aaa8_double_iterator::compiler_op_deref_6b566(&raw mut begin_1);
            if compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::op_ne_PersistentMap_Node_ptr_FieldInfo_ref(get_1_Node_ptr_bc9e(&raw mut triple), get_2_Node_ptr_ef8c(&raw mut triple)) {
                return false;
            }
            PersistentMap_Node_ptr_aaa8_double_iterator::compiler_op_inc_61652(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn Set_Node_ptr_PersistentMap_Node_ptr_FieldInfo(
        this: *mut Self,
        key: *mut Node,
        mut new_value: compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) {
        Self::compiler_Modify_Lambda_Node_ptr_Lambda_407_20c59(
            this,
            key,
            PersistentMap_Node_ptr_aaa8_Set_Lambda { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn compiler_Modify_Lambda_Node_ptr_Lambda_407_20c59(
        this: *mut Self,
        mut key: *mut Node,
        f: PersistentMap_Node_ptr_aaa8_Set_Lambda,
    ) {
        let key_hash =
            PersistentMap_Node_ptr_aaa8_HashValue::new(rt::zeroed!(hash<*mut Node>).base_call_T_const_2e019(key));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_Node_ptr_aaa8_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_Node_ptr_862a = std::ptr::null_mut::<ZoneMap_Node_ptr_862a>();
        let old_value = Self::GetFocusedValue_Node_ptr_ref(this, old, &raw const key);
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
            more = Zone::internal_New_Zone_ptr_102_01757::<
                *mut Node,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                __Cr_less_755af<*mut Node>,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_Node_ptr_862a::internal_op_assign_T_9f2df(more, (*old).more);
            } else {
                map_Node_ptr_63ab::erase_Node_ptr_ref(
                    more as *mut map_Node_ptr_63ab,
                    PersistentMap_Node_ptr_aaa8_KeyValue::key(&raw const (*old).key_value),
                );
                map_Node_ptr_63ab::emplace_Node_ptr_ref_4376(
                    more as *mut map_Node_ptr_63ab,
                    PersistentMap_Node_ptr_aaa8_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Node_ptr_aaa8_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Node_ptr_63ab::erase_Node_ptr_ref(more as *mut map_Node_ptr_63ab, &raw const key);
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
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_Node_ptr_aaa8_FocusedTree,
            PersistentMap_Node_ptr_aaa8_FocusedTree {
                key_value: PersistentMap_Node_ptr_aaa8_KeyValue::compiler_new_T_T_67337(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Node_ptr_aaa8_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Node_ptr_aaa8_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_Node_ptr_aaa8_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_Node_ptr_b61d {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(&raw const (*this).def_value_, &raw const (*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 = PersistentMap_Node_ptr_b61d_ZipIterable::compiler_begin_effdc(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_b61d_ZipIterable::compiler_end_52e66(&raw mut range_1);
        while PersistentMap_Node_ptr_b61d_double_iterator::compiler_op_ne_double_iterator_ref_f3a8f(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple = PersistentMap_Node_ptr_b61d_double_iterator::compiler_op_deref_b3f1d(&raw mut begin_1);
            if compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(get_1_Node_ptr_6826(&raw mut triple), get_2_Node_ptr_9049(&raw mut triple)) {
                return false;
            }
            PersistentMap_Node_ptr_b61d_double_iterator::compiler_op_inc_7b131(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Node_ptr_b61d_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_b61d_iterator::compiler_begin_FocusedTree_ptr_PersistentMap_Node_ptr_FieldOrE_f0107(
            (*this).tree_,
            (*this).def_value_,
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Node_ptr_b61d_iterator {
        PersistentMap_Node_ptr_b61d_iterator::end((*this).def_value_)
    }

    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_Node_ptr_b61d_ZipIterable {
        PersistentMap_Node_ptr_b61d_ZipIterable { a: *this, b: *other, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        def_value: compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_Node_ptr_b61d_FocusedTree>(), zone, def_value)
    }

    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        zone: *mut Zone,
        def_value: compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }

    /// Return the {FocusedTree} representing the left (bit==kLeft) or right
    /// (bit==kRight) child of the node on the path of {tree} at tree level
    /// {level}.
    pub unsafe fn GetChild(
        tree: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        level_: i32,
        bit: PersistentMap_Bit,
    ) -> *const PersistentMap_Node_ptr_b61d_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_Node_ptr_b61d_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_Node_ptr_b61d_FocusedTree>()
        }
    }

    /// Find the leftmost path in the tree, starting at the node at tree level
    /// {level} on the path of {start}. Output the level of the leaf to {level} and
    /// the path to {path}.
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_b7f31<*const PersistentMap_Node_ptr_b61d_FocusedTree, 32>,
    ) -> *const PersistentMap_Node_ptr_b61d_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, kLeft);
            if !left_child.is_null() {
                *__Cr_array_b7f31::<*const PersistentMap_Node_ptr_b61d_FocusedTree, 32>::op_index(
                    path,
                    *level_ as usize,
                ) = Self::GetChild(current, *level_, kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, kRight);
                if !right_child.is_null() {
                    *__Cr_array_b7f31::<*const PersistentMap_Node_ptr_b61d_FocusedTree, 32>::op_index(
                        path,
                        *level_ as usize,
                    ) = Self::GetChild(current, *level_, kLeft);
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

impl compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue> {
    #[inline]
    pub unsafe fn op_eq_PersistentMap_Node_ptr_FieldOrElementValue_ref(this: *const Self, other: *const Self) -> bool {
        if (*this).tree_ == (*other).tree_ {
            return true;
        }
        if (*this).def_value_.op_ne((*other).def_value_) {
            return false;
        }
        let mut range_1 = Self::Zip(this, other);
        let mut begin_1 =
            PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable::compiler_begin_80fa5(&raw mut range_1);
        let end_1 = PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable::compiler_end_b30ee(&raw mut range_1);
        while PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::compiler_op_ne_double_iterator_ref_c2cde(
            &raw mut begin_1,
            &raw const end_1,
        ) {
            let mut triple =
                PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::compiler_op_deref_bb801(&raw mut begin_1);
            if (*get_1_Node_ptr_2c1c(&raw mut triple)).op_ne(*get_2_Node_ptr_ea02(&raw mut triple)) {
                return false;
            }
            PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::compiler_op_inc_9a1a0(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(this: *const Self, other: *const Self) -> bool {
        !Self::op_eq_PersistentMap_Node_ptr_FieldOrElementValue_ref(this, other)
    }

    #[inline]
    pub unsafe fn compiler_begin_const_a5194(this: *const Self) -> PersistentMap_Node_ptr_FieldOrElementValue_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_Node_ptr_FieldOrElementValue_iterator::begin_FieldOrElementValue(
            (*this).tree_,
            (*this).def_value_,
        )
    }

    pub unsafe fn Set_Node_ptr_FieldOrElementValue(
        this: *mut Self,
        key: *mut Node,
        mut new_value: WasmLoadElimination_FieldOrElementValue,
    ) {
        Self::compiler_Modify_Lambda_Node_ptr_Lambda_407_ab38b(
            this,
            key,
            PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda {
                new_value: &raw mut new_value,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn compiler_Modify_Lambda_Node_ptr_Lambda_407_ab38b(
        this: *mut Self,
        mut key: *mut Node,
        f: PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda,
    ) {
        let key_hash = PersistentMap_Node_ptr_FieldOrElementValue_HashValue::new(
            rt::zeroed!(hash<*mut Node>).base_call_T_const_2e019(key),
        );
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_Node_ptr_FieldOrElementValue =
            std::ptr::null_mut::<ZoneMap_Node_ptr_FieldOrElementValue>();
        let old_value = Self::GetFocusedValue_Node_ptr_ref(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<WasmLoadElimination_FieldOrElementValue>::call_FieldOrElementValue_ref(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<WasmLoadElimination_FieldOrElementValue>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::internal_New_Zone_ptr_102_01757::<
                *mut Node,
                WasmLoadElimination_FieldOrElementValue,
                __Cr_less_755af<*mut Node>,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_Node_ptr_FieldOrElementValue::internal_op_assign_T_b7149(more, (*old).more);
            } else {
                map_Node_ptr_f90f::erase_Node_ptr_ref(
                    more as *mut map_Node_ptr_f90f,
                    PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*old).key_value),
                );
                map_Node_ptr_f90f::emplace_Node_ptr_ref(
                    more as *mut map_Node_ptr_f90f,
                    PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_Node_ptr_f90f::erase_Node_ptr_ref(more as *mut map_Node_ptr_f90f, &raw const key);
            map_Node_ptr_f90f::__Cr_emplace_T_T_1185_2289f::<*mut Node, *mut WasmLoadElimination_FieldOrElementValue>(
                more as *mut map_Node_ptr_f90f,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
            PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
                key_value: PersistentMap_Node_ptr_FieldOrElementValue_KeyValue::compiler_new_T_T_00b71(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree, 32>::op_index(
                    path, i as usize,
                );
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl<Key: Copy>
    compiler_PersistentMap_7e2e3<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>
{
    #[inline]
    pub unsafe fn compiler_begin_const_6279d(
        this: *const Self,
    ) -> PersistentMap_iterator<
        Key,
        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
        hash<Key>,
        __Cr___tree_node_c55ed<
            __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
            pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
        >,
        internal_ZoneMap_b5bd3<
            Key,
            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
            __Cr_less_755af<Key>,
        >,
    > {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_iterator::<
            Key,
            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
            hash<Key>,
            __Cr___tree_node_c55ed<
                __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
            >,
            internal_ZoneMap_b5bd3<
                Key,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                __Cr_less_755af<Key>,
            >,
        >::begin_PersistentMap_Node_ptr_FieldInfo((*this).tree_, (*this).def_value_)
    }
}

impl<Value: Copy, Hasher: Copy> compiler_PersistentMap_7814f<Value, Hasher> {
    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> PersistentMap_iterator<
        i32,
        Value,
        Hasher,
        __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
        internal_ZoneMap_10317<i32, Value>,
    > {
        PersistentMap_iterator::<
            i32,
            Value,
            Hasher,
            __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
            internal_ZoneMap_10317<i32, Value>,
        >::end((*this).def_value_)
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: Value) -> Self {
        Self::new_FocusedTree_ptr(
            std::ptr::null::<PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>>(),
            zone,
            def_value,
        )
    }

    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
        zone: *mut Zone,
        def_value: Value,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone, _of: std::marker::PhantomData }
    }

    /// Find the {FocusedTree} that contains a key-value pair with key hash {hash}.
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_HashValue<i32, Value, Hasher>,
    ) -> *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>> {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_FocusedTree::<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>::path_const(
                    tree, level_,
                )
            } else {
                std::ptr::null::<PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }

    /// Find the {FocusedTree} that contains a key-value pair with key hash {hash}.
    /// Output the path to this {FocusedTree} and its length. If no such
    /// {FocusedTree} exists, return {nullptr} and output the path to the last node
    /// with a matching hash prefix. Note that {length} is the length of the found
    /// path and may be less than the length of the found {FocusedTree}.
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_HashValue<i32, Value, Hasher>,
        path: *mut __Cr_array_b7f31<
            *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
            32,
        >,
        length: *mut i32,
    ) -> *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>> {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
                    32,
                >::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_FocusedTree::<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>::path_const(
                        tree, level_,
                    )
                } else {
                    std::ptr::null::<PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>>(
                    )
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_b7f31::<
                *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
                32,
            >::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_FocusedTree::<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>::path_const(
                    tree, level_,
                )
            } else {
                std::ptr::null::<PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
                    32,
                >::op_index(path, level_ as usize) =
                    PersistentMap_FocusedTree::<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>::path_const(
                        tree, level_,
                    );
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
        key: *const i32,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = __Cr_map_70abd::<
                i32,
                Value,
                __Cr_less_755af<i32>,
                __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
            >::__Cr_find_i32_ref_const_a66b3(
                (*tree).more
                    as *const __Cr_map_70abd<
                        i32,
                        Value,
                        __Cr_less_755af<i32>,
                        __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
                    >,
                key,
            );
            if __Cr_op_eq_T_T_70eaf::<i32, Value, __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>>(
                it,
                __Cr_map_70abd::<
                    i32,
                    Value,
                    __Cr_less_755af<i32>,
                    __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
                >::end_const(
                    (*tree).more
                        as *const __Cr_map_70abd<
                            i32,
                            Value,
                            __Cr_less_755af<i32>,
                            __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
                        >,
                ),
            ) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<i32, Value>,
                        *mut __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
                    >,
                >::__Cr_op_arrow_const_58c93(&raw const it))
                .second
            }
        } else if *key == *PersistentMap_KeyValue::<i32, Value, Hasher>::key(&raw const (*tree).key_value) {
            PersistentMap_KeyValue::<i32, Value, Hasher>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }

    pub unsafe fn GetChild(
        tree: *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
        level_: i32,
        bit: PersistentMap_Bit,
    ) -> *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>> {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_FocusedTree::<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>::path_const(
                tree, level_,
            )
        } else {
            std::ptr::null::<PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>>()
        }
    }

    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
        level_: *mut i32,
        path: *mut __Cr_array_b7f31<
            *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
            32,
        >,
    ) -> *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>> {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, kLeft);
            if !left_child.is_null() {
                *__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
                    32,
                >::op_index(path, *level_ as usize) = Self::GetChild(current, *level_, kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, kRight);
                if !right_child.is_null() {
                    *__Cr_array_b7f31::<
                        *const PersistentMap_FocusedTree<i32, Value, Hasher, internal_ZoneMap_10317<i32, Value>>,
                        32,
                    >::op_index(path, *level_ as usize) = Self::GetChild(current, *level_, kLeft);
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

impl<Key: Copy, Value: Copy> compiler_PersistentMap_7e2e3<Key, Value> {
    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> PersistentMap_iterator<
        Key,
        Value,
        hash<Key>,
        __Cr___tree_node_c55ed<__value_type<Key, Value>, pair<Key, Value>>,
        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
    > {
        PersistentMap_iterator::<
            Key,
            Value,
            hash<Key>,
            __Cr___tree_node_c55ed<__value_type<Key, Value>, pair<Key, Value>>,
            internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
        >::end((*this).def_value_)
    }

    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_ZipIterable<Key, Value, hash<Key>, Self> {
        PersistentMap_ZipIterable::<Key, Value, hash<Key>, compiler_PersistentMap_7e2e3<Key, Value>> {
            a: *this,
            b: *other,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: Value) -> Self {
        Self::new_FocusedTree_ptr(
            std::ptr::null::<
                PersistentMap_FocusedTree<
                    Key,
                    Value,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                >,
            >(),
            zone,
            def_value,
        )
    }

    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_FocusedTree<
            Key,
            Value,
            hash<Key>,
            internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
        >,
        zone: *mut Zone,
        def_value: Value,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }

    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_HashValue<Key, Value, hash<Key>>,
    ) -> *const PersistentMap_FocusedTree<Key, Value, hash<Key>, internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>>
    {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_FocusedTree::<
                    Key,
                    Value,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                >::path_const(tree, level_)
            } else {
                std::ptr::null::<
                    PersistentMap_FocusedTree<
                        Key,
                        Value,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                    >,
                >()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }

    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_HashValue<Key, Value, hash<Key>>,
        path: *mut __Cr_array_b7f31<
            *const PersistentMap_FocusedTree<
                Key,
                Value,
                hash<Key>,
                internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
            >,
            32,
        >,
        length: *mut i32,
    ) -> *const PersistentMap_FocusedTree<Key, Value, hash<Key>, internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>>
    {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<
                        Key,
                        Value,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                    >,
                    32,
                >::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_FocusedTree::<
                        Key,
                        Value,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                    >::path_const(tree, level_)
                } else {
                    std::ptr::null::<
                        PersistentMap_FocusedTree<
                            Key,
                            Value,
                            hash<Key>,
                            internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                        >,
                    >()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_b7f31::<
                *const PersistentMap_FocusedTree<
                    Key,
                    Value,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                >,
                32,
            >::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_FocusedTree::<
                    Key,
                    Value,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                >::path_const(tree, level_)
            } else {
                std::ptr::null::<
                    PersistentMap_FocusedTree<
                        Key,
                        Value,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                    >,
                >()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<
                        Key,
                        Value,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                    >,
                    32,
                >::op_index(path, level_ as usize) = PersistentMap_FocusedTree::<
                    Key,
                    Value,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                >::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }

    pub unsafe fn GetChild(
        tree: *const PersistentMap_FocusedTree<
            Key,
            Value,
            hash<Key>,
            internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
        >,
        level_: i32,
        bit: PersistentMap_Bit,
    ) -> *const PersistentMap_FocusedTree<Key, Value, hash<Key>, internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>>
    {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_FocusedTree::<Key, Value, hash<Key>, internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>>::path_const(tree, level_)
        } else {
            std::ptr::null::<
                PersistentMap_FocusedTree<
                    Key,
                    Value,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                >,
            >()
        }
    }

    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_FocusedTree<
            Key,
            Value,
            hash<Key>,
            internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
        >,
        level_: *mut i32,
        path: *mut __Cr_array_b7f31<
            *const PersistentMap_FocusedTree<
                Key,
                Value,
                hash<Key>,
                internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
            >,
            32,
        >,
    ) -> *const PersistentMap_FocusedTree<Key, Value, hash<Key>, internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>>
    {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, kLeft);
            if !left_child.is_null() {
                *__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<
                        Key,
                        Value,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                    >,
                    32,
                >::op_index(path, *level_ as usize) = Self::GetChild(current, *level_, kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, kRight);
                if !right_child.is_null() {
                    *__Cr_array_b7f31::<
                        *const PersistentMap_FocusedTree<
                            Key,
                            Value,
                            hash<Key>,
                            internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
                        >,
                        32,
                    >::op_index(path, *level_ as usize) = Self::GetChild(current, *level_, kLeft);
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

/// An iterable to iterate over the two maps in lockstep.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_ZipIterable<Key, Value, Hasher, T> {
    pub a: T,
    pub b: T,
    pub _of: std::marker::PhantomData<(Key, Value, Hasher)>,
}

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_ZipIterable = PersistentMap_ZipIterable<
    i32,
    u32,
    PersistentMapTest_Zip_Test_TestBody_bad_hash,
    compiler_PersistentMap_7814f<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>,
>;

pub type PersistentMap_i32_5ccd_ZipIterable = PersistentMap_ZipIterable<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
    PersistentMap_i32_5ccd,
>;

pub type PersistentMap_u32_289a_ZipIterable = PersistentMap_ZipIterable<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<u32>,
    PersistentMap_u32_289a,
>;

pub type PersistentMap_Node_ptr_FieldInfo_ZipIterable = PersistentMap_ZipIterable<
    *mut Node,
    CsaLoadElimination_FieldInfo,
    hash<*mut Node>,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
>;

pub type PersistentMap_Node_ptr_aaa8_ZipIterable = PersistentMap_ZipIterable<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
    PersistentMap_Node_ptr_aaa8,
>;

pub type PersistentMap_Node_ptr_b61d_ZipIterable = PersistentMap_ZipIterable<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<*mut Node>,
    PersistentMap_Node_ptr_b61d,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable = PersistentMap_ZipIterable<
    *mut Node,
    WasmLoadElimination_FieldOrElementValue,
    hash<*mut Node>,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
>;

pub type PersistentMap_Variable_Node_ptr_ZipIterable =
    PersistentMap_ZipIterable<Variable, *mut Node, hash<Variable>, compiler_PersistentMap_7e2e3<Variable, *mut Node>>;

impl PersistentMap_i32_5ccd_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_6b81f(this: *mut Self) -> PersistentMap_i32_5ccd_double_iterator {
        rt::local!(v_1, PersistentMap_i32_5ccd_double_iterator);
        PersistentMap_i32_5ccd_double_iterator::compiler_ctor_iterator_iterator_277c4(
            v_1,
            PersistentMap_i32_5ccd::compiler_begin_const_7b038(&raw const (*this).a),
            PersistentMap_i32_5ccd::compiler_begin_const_7b038(&raw const (*this).b),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_end_0710b(this: *mut Self) -> PersistentMap_i32_5ccd_double_iterator {
        rt::local!(v_1, PersistentMap_i32_5ccd_double_iterator);
        PersistentMap_i32_5ccd_double_iterator::compiler_ctor_iterator_iterator_277c4(
            v_1,
            PersistentMap_i32_5ccd::end(&raw const (*this).a),
            PersistentMap_i32_5ccd::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_u32_289a_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_01531(this: *mut Self) -> PersistentMap_u32_289a_double_iterator {
        rt::local!(v_1, PersistentMap_u32_289a_double_iterator);
        PersistentMap_u32_289a_double_iterator::compiler_ctor_iterator_iterator_04593(
            v_1,
            PersistentMap_u32_289a::compiler_begin_const_6279d(&raw const (*this).a),
            PersistentMap_u32_289a::compiler_begin_const_6279d(&raw const (*this).b),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_end_0a313(this: *mut Self) -> PersistentMap_u32_289a_double_iterator {
        rt::local!(v_1, PersistentMap_u32_289a_double_iterator);
        PersistentMap_u32_289a_double_iterator::compiler_ctor_iterator_iterator_04593(
            v_1,
            PersistentMap_u32_289a::end(&raw const (*this).a),
            PersistentMap_u32_289a::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldInfo_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_90e7a(this: *mut Self) -> PersistentMap_Node_ptr_FieldInfo_double_iterator {
        rt::local!(v_1, PersistentMap_Node_ptr_FieldInfo_double_iterator);
        PersistentMap_Node_ptr_FieldInfo_double_iterator::compiler_ctor_iterator_iterator_16239(
            v_1,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                &raw const (*this).a,
            ),
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                &raw const (*this).b,
            ),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_aaa8_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_460f8(this: *mut Self) -> PersistentMap_Node_ptr_aaa8_double_iterator {
        rt::local!(v_1, PersistentMap_Node_ptr_aaa8_double_iterator);
        PersistentMap_Node_ptr_aaa8_double_iterator::compiler_ctor_iterator_iterator_16239(
            v_1,
            PersistentMap_Node_ptr_aaa8::compiler_begin_const_6279d(&raw const (*this).a),
            PersistentMap_Node_ptr_aaa8::compiler_begin_const_6279d(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_b61d_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_effdc(this: *mut Self) -> PersistentMap_Node_ptr_b61d_double_iterator {
        rt::local!(v_1, PersistentMap_Node_ptr_b61d_double_iterator);
        PersistentMap_Node_ptr_b61d_double_iterator::compiler_ctor_iterator_iterator_16239(
            v_1,
            PersistentMap_Node_ptr_b61d::begin(&raw const (*this).a),
            PersistentMap_Node_ptr_b61d::begin(&raw const (*this).b),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_end_52e66(this: *mut Self) -> PersistentMap_Node_ptr_b61d_double_iterator {
        rt::local!(v_1, PersistentMap_Node_ptr_b61d_double_iterator);
        PersistentMap_Node_ptr_b61d_double_iterator::compiler_ctor_iterator_iterator_16239(
            v_1,
            PersistentMap_Node_ptr_b61d::end(&raw const (*this).a),
            PersistentMap_Node_ptr_b61d::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_80fa5(this: *mut Self) -> PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
        rt::local!(v_1, PersistentMap_Node_ptr_FieldOrElementValue_double_iterator);
        PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::compiler_ctor_iterator_iterator_195a1(v_1, compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::compiler_begin_const_a5194(&raw const (*this).a), compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::compiler_begin_const_a5194(&raw const (*this).b));
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_end_b30ee(this: *mut Self) -> PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
        rt::local!(v_1, PersistentMap_Node_ptr_FieldOrElementValue_double_iterator);
        PersistentMap_Node_ptr_FieldOrElementValue_double_iterator::compiler_ctor_iterator_iterator_195a1(
            v_1,
            compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::end(
                &raw const (*this).a,
            ),
            compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::end(
                &raw const (*this).b,
            ),
        );
        *v_1
    }
}

impl PersistentMap_Variable_Node_ptr_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_b6365(this: *mut Self) -> PersistentMap_Variable_Node_ptr_double_iterator {
        rt::local!(v_1, PersistentMap_Variable_Node_ptr_double_iterator);
        PersistentMap_Variable_Node_ptr_double_iterator::compiler_ctor_iterator_iterator_09d64(
            v_1,
            compiler_PersistentMap_7e2e3::<Variable, *mut Node>::compiler_begin_const_8f60f(&raw const (*this).a),
            compiler_PersistentMap_7e2e3::<Variable, *mut Node>::compiler_begin_const_8f60f(&raw const (*this).b),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_end_39329(this: *mut Self) -> PersistentMap_Variable_Node_ptr_double_iterator {
        rt::local!(v_1, PersistentMap_Variable_Node_ptr_double_iterator);
        PersistentMap_Variable_Node_ptr_double_iterator::compiler_ctor_iterator_iterator_09d64(
            v_1,
            compiler_PersistentMap_7e2e3::<Variable, *mut Node>::end(&raw const (*this).a),
            compiler_PersistentMap_7e2e3::<Variable, *mut Node>::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl<Value: Copy>
    PersistentMap_ZipIterable<*mut Node, Value, hash<*mut Node>, compiler_PersistentMap_7e2e3<*mut Node, Value>>
{
    #[inline]
    pub unsafe fn compiler_end_cd67d(
        this: *mut Self,
    ) -> PersistentMap_double_iterator<
        *mut Node,
        Value,
        hash<*mut Node>,
        __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        internal_ZoneMap_b5bd3<*mut Node, Value, __Cr_less_755af<*mut Node>>,
    > {
        rt::local!(
            v_1,
            PersistentMap_double_iterator<
                *mut Node,
                Value,
                hash<*mut Node>,
                __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                internal_ZoneMap_b5bd3<*mut Node, Value, __Cr_less_755af<*mut Node>>,
            >
        );
        PersistentMap_double_iterator::<
            *mut Node,
            Value,
            hash<*mut Node>,
            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            internal_ZoneMap_b5bd3<*mut Node, Value, __Cr_less_755af<*mut Node>>,
        >::compiler_ctor_iterator_iterator_16239(
            v_1,
            compiler_PersistentMap_7e2e3::<*mut Node, Value>::end(&raw const (*this).a),
            compiler_PersistentMap_7e2e3::<*mut Node, Value>::end(&raw const (*this).b),
        );
        *v_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_may_be_unequal_31287<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type may_be_unequal_PersistentMap_Node_ptr_FieldInfo =
    compiler_may_be_unequal_31287<compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

pub type may_be_unequal_4aea =
    compiler_may_be_unequal_31287<compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

impl<T: Copy> compiler_may_be_unequal_31287<compiler_PersistentMap_7e2e3<*mut Node, T>> {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        a: *const compiler_PersistentMap_7e2e3<*mut Node, T>,
        b: *const compiler_PersistentMap_7e2e3<*mut Node, T>,
    ) -> bool {
        (*a).tree_ != (*b).tree_
    }
}

/// This structure represents a hash tree with one focused path to a specific
/// leaf. For the focused leaf, it stores key, value and key hash. The path is
/// defined by the hash bits of the focused leaf. In a traditional tree
/// datastructure, the nodes of a path form a linked list with the values being
/// the pointers outside of this path. Instead of storing all of these nodes,
/// we store an array of the pointers pointing outside of the path. This is
/// similar to the stack used when doing DFS traversal of a tree. The hash of
/// the leaf is used to know if the pointers point to the left or the
/// right of the path. As there is no explicit representation of a tree node,
/// this structure also represents all the nodes on its path. The intended node
/// depends on the tree depth, which is always clear from the referencing
/// context. So the pointer to a {FocusedTree} stored in the
/// {PersistentMap.tree_} always references the root, while a pointer from a
/// focused node of another {FocusedTree} always references to one tree level
/// lower than before.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_FocusedTree<Key, Value, Hasher, T> {
    pub key_value: PersistentMap_KeyValue<Key, Value, Hasher>,
    /// The depth of the focused path, that is, the number of pointers stored in
    /// this structure.
    pub length: i8,
    pub key_hash: PersistentMap_HashValue<Key, Value, Hasher>,
    /// Out-of-line storage for hash collisions.
    pub more: *const T,
    /// {path_array} has to be the last member: To store an array inline, we
    /// over-allocate memory for this structure and access memory beyond
    /// {path_array}. This corresponds to a flexible array member as defined in
    /// C99.
    pub path_array: [*const PersistentMap_FocusedTree<Key, Value, Hasher, T>; 1],
    pub _of: std::marker::PhantomData<Hasher>,
}

pub type PersistentMap_i32_i32_FocusedTree =
    PersistentMap_FocusedTree<i32, i32, hash<i32>, internal_ZoneMap_10317<i32, i32>>;

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_FocusedTree =
    PersistentMap_FocusedTree<i32, u32, PersistentMapTest_Zip_Test_TestBody_bad_hash, internal_ZoneMap_10317<i32, u32>>;

pub type PersistentMap_i32_5ccd_FocusedTree = PersistentMap_FocusedTree<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
    ZoneMap_i32_9ed1,
>;

pub type PersistentMap_71cd_FocusedTree =
    PersistentMap_FocusedTree<pair<*mut Node, usize>, BranchCondition, hash_pair_Node_ptr_usize, ZoneMap_cee4>;

pub type PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree = PersistentMap_FocusedTree<
    pair<*mut Node, usize>,
    NodeWithType,
    hash_pair_Node_ptr_usize,
    ZoneMap_pair_Node_ptr_usize_NodeWithType,
>;

pub type PersistentMap_u32_289a_FocusedTree = PersistentMap_FocusedTree<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<u32>,
    ZoneMap_u32_00e1,
>;

pub type PersistentMap_Node_ptr_FieldInfo_FocusedTree = PersistentMap_FocusedTree<
    *mut Node,
    CsaLoadElimination_FieldInfo,
    hash<*mut Node>,
    internal_ZoneMap_Node_ptr_FieldInfo_f41a2,
>;

pub type PersistentMap_Node_ptr_aaa8_FocusedTree = PersistentMap_FocusedTree<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
    ZoneMap_Node_ptr_862a,
>;

pub type PersistentMap_Node_ptr_b61d_FocusedTree = PersistentMap_FocusedTree<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<*mut Node>,
    ZoneMap_Node_ptr_f31d,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree = PersistentMap_FocusedTree<
    *mut Node,
    WasmLoadElimination_FieldOrElementValue,
    hash<*mut Node>,
    ZoneMap_Node_ptr_FieldOrElementValue,
>;

pub type PersistentMap_Variable_Node_ptr_FocusedTree =
    PersistentMap_FocusedTree<Variable, *mut Node, hash<Variable>, ZoneMap_Variable_Node_ptr>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy> PersistentMap_FocusedTree<Key, Value, Hasher, T> {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(core::mem::offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }

    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(core::mem::offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_HashValue<Key, Value, Hasher> {
    pub bits_: u32,
    pub _of: std::marker::PhantomData<(Key, Value, Hasher)>,
}

pub type PersistentMap_i32_i32_HashValue = PersistentMap_HashValue<i32, i32, hash<i32>>;

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_HashValue =
    PersistentMap_HashValue<i32, u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>;

pub type PersistentMap_i32_5ccd_HashValue = PersistentMap_HashValue<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
>;

pub type PersistentMap_71cd_HashValue =
    PersistentMap_HashValue<pair<*mut Node, usize>, BranchCondition, hash_pair_Node_ptr_usize>;

pub type PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue =
    PersistentMap_HashValue<pair<*mut Node, usize>, NodeWithType, hash_pair_Node_ptr_usize>;

pub type PersistentMap_u32_289a_HashValue =
    PersistentMap_HashValue<u32, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>, hash<u32>>;

pub type PersistentMap_Node_ptr_FieldInfo_HashValue =
    PersistentMap_HashValue<*mut Node, CsaLoadElimination_FieldInfo, hash<*mut Node>>;

pub type PersistentMap_Node_ptr_aaa8_HashValue = PersistentMap_HashValue<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
>;

pub type PersistentMap_Node_ptr_b61d_HashValue = PersistentMap_HashValue<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<*mut Node>,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_HashValue =
    PersistentMap_HashValue<*mut Node, WasmLoadElimination_FieldOrElementValue, hash<*mut Node>>;

pub type PersistentMap_Variable_Node_ptr_HashValue = PersistentMap_HashValue<Variable, *mut Node, hash<Variable>>;

impl<Key: Copy, Value: Copy, Hasher: Copy> PersistentMap_HashValue<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_Bit {
        if (self.bits_ & 1u32.wrapping_shl(kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32)) != 0 {
            kRight
        } else {
            kLeft
        }
    }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }

    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_iterator<Key, Value, Hasher, T, U> {
    pub level_: i32,
    pub more_iter_: __map_const_iterator<__tree_const_iterator<__value_type<Key, Value>, *mut T>>,
    pub current_: *const PersistentMap_FocusedTree<Key, Value, Hasher, U>,
    pub path_: __Cr_array_b7f31<*const PersistentMap_FocusedTree<Key, Value, Hasher, U>, 32>,
    pub def_value_: Value,
    pub _of: std::marker::PhantomData<(Hasher, T)>,
}

pub type PersistentMap_i32_i32_iterator = PersistentMap_iterator<
    i32,
    i32,
    hash<i32>,
    __tree_node___value_type_i32_i32_void_ptr,
    internal_ZoneMap_10317<i32, i32>,
>;

impl<Value: Copy, Hasher: Copy>
    PersistentMap_iterator<
        i32,
        Value,
        Hasher,
        __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
        internal_ZoneMap_10317<i32, Value>,
    >
{
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).level_ = (*p1).level_;
        (*this).more_iter_ = (*p1).more_iter_;
        (*this).current_ = (*p1).current_;
        (*this).path_ = (*p1).path_;
        (*this).def_value_ = (*p1).def_value_;
        this
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_2ff3b(this: *const Self) -> pair<i32, Value> {
        if !(*(*this).current_).more.is_null() {
            pair::<i32, Value>::__Cr_new_T_177_7c4c9(*__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<i32, Value>,
                    *mut __Cr___tree_node_51565<__value_type<i32, Value>, pair<i32, Value>>,
                >,
            >::__Cr_op_deref_const_cfabb(
                &raw const (*this).more_iter_
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }

    #[inline]
    pub unsafe fn compiler_op_eq_iterator_ref_const_52e9f(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::compiler_op_deref_const_2ff3b(this).first == Self::compiler_op_deref_const_2ff3b(other).first
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_iterator_ref_const_c7d65(this: *const Self, other: *const Self) -> bool {
        !Self::compiler_op_eq_iterator_ref_const_52e9f(this, other)
    }
}

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_iterator = PersistentMap_iterator<
    i32,
    u32,
    PersistentMapTest_Zip_Test_TestBody_bad_hash,
    __tree_node___value_type_i32_u32_void_ptr,
    internal_ZoneMap_10317<i32, u32>,
>;

pub type PersistentMap_i32_5ccd_iterator = PersistentMap_iterator<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
    __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
    ZoneMap_i32_9ed1,
>;

pub type PersistentMap_u32_289a_iterator = PersistentMap_iterator<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<u32>,
    __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
    ZoneMap_u32_00e1,
>;

pub type PersistentMap_Node_ptr_FieldInfo_iterator = PersistentMap_iterator<
    *mut Node,
    CsaLoadElimination_FieldInfo,
    hash<*mut Node>,
    __tree_node_00c2,
    internal_ZoneMap_Node_ptr_FieldInfo_f41a2,
>;

pub type PersistentMap_Node_ptr_aaa8_iterator = PersistentMap_iterator<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
    ZoneMap_Node_ptr_862a,
>;

pub type PersistentMap_Node_ptr_b61d_iterator = PersistentMap_iterator<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_ebf7, pair_Node_ptr_d203>,
    ZoneMap_Node_ptr_f31d,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_iterator = PersistentMap_iterator<
    *mut Node,
    WasmLoadElimination_FieldOrElementValue,
    hash<*mut Node>,
    __tree_node_47d6,
    ZoneMap_Node_ptr_FieldOrElementValue,
>;

pub type PersistentMap_Variable_Node_ptr_iterator =
    PersistentMap_iterator<Variable, *mut Node, hash<Variable>, __tree_node_1af7, ZoneMap_Variable_Node_ptr>;

impl<Key: Copy, Value: Copy, T: Copy>
    PersistentMap_iterator<Key, Value, hash<Key>, __Cr___tree_node_c55ed<__value_type<Key, Value>, pair<Key, Value>>, T>
{
    #[inline]
    pub unsafe fn compiler_op_deref_const_91d5d(this: *const Self) -> pair<Key, Value> {
        if !(*(*this).current_).more.is_null() {
            pair::<Key, Value>::__Cr_new_T_177_2454b(__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<Key, Value>,
                    *mut __Cr___tree_node_c55ed<__value_type<Key, Value>, pair<Key, Value>>,
                >,
            >::__Cr_op_deref_const_ff0ab(
                &raw const (*this).more_iter_
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl<Key: Copy, Value: Copy>
    PersistentMap_iterator<
        Key,
        Value,
        hash<Key>,
        __Cr___tree_node_c55ed<__value_type<Key, Value>, pair<Key, Value>>,
        internal_ZoneMap_b5bd3<Key, Value, __Cr_less_755af<Key>>,
    >
{
    #[inline]
    pub unsafe fn compiler_op_deref_const_b4d11(this: *const Self) -> pair<Key, Value> {
        if !(*(*this).current_).more.is_null() {
            pair::<Key, Value>::__Cr_new_T_177_7c4c9(*__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<Key, Value>,
                    *mut __Cr___tree_node_c55ed<__value_type<Key, Value>, pair<Key, Value>>,
                >,
            >::__Cr_op_deref_const_ff0ab(
                &raw const (*this).more_iter_
            ))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_i32_5ccd_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_399a0(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_58f6>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<
                    i32,
                    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
                    __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
                >(
                    (*this).more_iter_, map_i32_2cce::end_const((*(*this).current_).more as *const map_i32_2cce)
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_i32_5ccd_FocusedTree, 32>::op_index(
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
            let first_right_alternative = *__Cr_array_b7f31::<*const PersistentMap_i32_5ccd_FocusedTree, 32>::op_index(
                &raw mut (*this).path_,
                (*this).level_ as usize,
            );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_i32_5ccd::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_i32_2cce::begin_const((*(*this).current_).more as *const map_i32_2cce);
            }
            if compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(&Self::compiler_op_deref_const_91d5d(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn compiler_op_eq_iterator_ref_const_bfbfa(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::compiler_op_deref_const_91d5d(this).first == Self::compiler_op_deref_const_91d5d(other).first
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_iterator_ref_const_62d43(this: *const Self, other: *const Self) -> bool {
        !Self::compiler_op_eq_iterator_ref_const_bfbfa(this, other)
    }

    #[inline]
    pub unsafe fn compiler_op_lt_iterator_ref_const_1b79d(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::compiler_op_deref_const_91d5d(this).first < Self::compiler_op_deref_const_91d5d(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }

    #[inline]
    pub unsafe fn compiler_begin_FocusedTree_ptr_PersistentMap_Node_ptr_FieldOrE_10775(
        tree: *const PersistentMap_i32_5ccd_FocusedTree,
        def_value: compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_i32_5ccd::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_i32_2cce::begin_const((*(*i).current_).more as *const map_i32_2cce);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(&Self::compiler_op_deref_const_91d5d(i).second, &raw const def_value) {
            Self::compiler_op_inc_399a0(i);
        }
        *i
    }
}

impl<Key: Copy>
    PersistentMap_iterator<
        Key,
        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
        hash<Key>,
        __Cr___tree_node_c55ed<
            __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
            pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
        >,
        internal_ZoneMap_b5bd3<
            Key,
            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
            __Cr_less_755af<Key>,
        >,
    >
{
    #[inline]
    pub unsafe fn compiler_op_inc_4c929(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                        *mut __Cr___tree_node_c55ed<
                            __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                            pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                        >,
                    >,
                >::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<
                    Key,
                    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                    __Cr___tree_node_c55ed<
                        __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                        pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                    >,
                >(
                    (*this).more_iter_,
                    __Cr_map_70abd::<
                        Key,
                        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                        __Cr_less_755af<Key>,
                        __Cr___tree_node_c55ed<
                            __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                            pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                        >,
                    >::end_const(
                        (*(*this).current_).more
                            as *const __Cr_map_70abd<
                                Key,
                                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                                __Cr_less_755af<Key>,
                                __Cr___tree_node_c55ed<
                                    __value_type<
                                        Key,
                                        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                                    >,
                                    pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                                >,
                            >,
                    ),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<
                    *const PersistentMap_FocusedTree<
                        Key,
                        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                        hash<Key>,
                        internal_ZoneMap_b5bd3<
                            Key,
                            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                            __Cr_less_755af<Key>,
                        >,
                    >,
                    32,
                >::op_index(&raw mut (*this).path_, (*this).level_ as usize))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value_);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *__Cr_array_b7f31::<
                *const PersistentMap_FocusedTree<
                    Key,
                    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                    hash<Key>,
                    internal_ZoneMap_b5bd3<
                        Key,
                        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                        __Cr_less_755af<Key>,
                    >,
                >,
                32,
            >::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = compiler_PersistentMap_7e2e3::<
                Key,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
            >::FindLeftmost(
                first_right_alternative, &raw mut (*this).level_, &raw mut (*this).path_
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = __Cr_map_70abd::<
                    Key,
                    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                    __Cr_less_755af<Key>,
                    __Cr___tree_node_c55ed<
                        __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                        pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                    >,
                >::begin_const(
                    (*(*this).current_).more
                        as *const __Cr_map_70abd<
                            Key,
                            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                            __Cr_less_755af<Key>,
                            __Cr___tree_node_c55ed<
                                __value_type<
                                    Key,
                                    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                                >,
                                pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                            >,
                        >,
                );
            }
            if compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::op_ne_PersistentMap_Node_ptr_FieldInfo_ref(&Self::compiler_op_deref_const_91d5d(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin_PersistentMap_Node_ptr_FieldInfo(
        tree: *const PersistentMap_FocusedTree<
            Key,
            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
            hash<Key>,
            internal_ZoneMap_b5bd3<
                Key,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                __Cr_less_755af<Key>,
            >,
        >,
        def_value: compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = compiler_PersistentMap_7e2e3::<
            Key,
            compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
        >::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = __Cr_map_70abd::<
                Key,
                compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                __Cr_less_755af<Key>,
                __Cr___tree_node_c55ed<
                    __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                    pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                >,
            >::begin_const(
                (*(*i).current_).more
                    as *const __Cr_map_70abd<
                        Key,
                        compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
                        __Cr_less_755af<Key>,
                        __Cr___tree_node_c55ed<
                            __value_type<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                            pair<Key, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>,
                        >,
                    >,
            );
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::op_ne_PersistentMap_Node_ptr_FieldInfo_ref(&Self::compiler_op_deref_const_91d5d(i).second, &raw const def_value) {
            Self::compiler_op_inc_4c929(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_FieldInfo_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_2147d(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_90fb>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<*mut Node, CsaLoadElimination_FieldInfo, __tree_node_00c2>(
                    (*this).more_iter_,
                    map_Node_ptr_529c::end_const((*(*this).current_).more as *const map_Node_ptr_529c),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_Node_ptr_FieldInfo_FocusedTree, 32>::op_index(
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
                *__Cr_array_b7f31::<*const PersistentMap_Node_ptr_FieldInfo_FocusedTree, 32>::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ =
                    map_Node_ptr_529c::begin_const((*(*this).current_).more as *const map_Node_ptr_529c);
            }
            if Self::compiler_op_deref_const_91d5d(this).second.op_ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin_FieldInfo(
        tree: *const PersistentMap_Node_ptr_FieldInfo_FocusedTree,
        def_value: CsaLoadElimination_FieldInfo,
    ) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::FindLeftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path_,
        );
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_529c::begin_const((*(*i).current_).more as *const map_Node_ptr_529c);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::compiler_op_deref_const_91d5d(i).second.op_ne(def_value) {
            Self::compiler_op_inc_2147d(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_b61d_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_68df5(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_6db2>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<
                    *mut Node,
                    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
                    __Cr___tree_node_c55ed<__value_type_Node_ptr_ebf7, pair_Node_ptr_d203>,
                >(
                    (*this).more_iter_,
                    map_Node_ptr_33f9::end_const((*(*this).current_).more as *const map_Node_ptr_33f9),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_Node_ptr_b61d_FocusedTree, 32>::op_index(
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
                *__Cr_array_b7f31::<*const PersistentMap_Node_ptr_b61d_FocusedTree, 32>::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_Node_ptr_b61d::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ =
                    map_Node_ptr_33f9::begin_const((*(*this).current_).more as *const map_Node_ptr_33f9);
            }
            if compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(&Self::compiler_op_deref_const_91d5d(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn compiler_begin_FocusedTree_ptr_PersistentMap_Node_ptr_FieldOrE_f0107(
        tree: *const PersistentMap_Node_ptr_b61d_FocusedTree,
        def_value: compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_Node_ptr_b61d::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_33f9::begin_const((*(*i).current_).more as *const map_Node_ptr_33f9);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::op_ne_PersistentMap_Node_ptr_FieldOrElementValue_ref(&Self::compiler_op_deref_const_91d5d(i).second, &raw const def_value) {
            Self::compiler_op_inc_68df5(i);
        }
        *i
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_5161e(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_eebf>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<*mut Node, WasmLoadElimination_FieldOrElementValue, __tree_node_47d6>(
                    (*this).more_iter_,
                    map_Node_ptr_f90f::end_const((*(*this).current_).more as *const map_Node_ptr_f90f),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree, 32>::op_index(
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
            let first_right_alternative = *__Cr_array_b7f31::<
                *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
                32,
            >::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ =
                compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::FindLeftmost(
                    first_right_alternative,
                    &raw mut (*this).level_,
                    &raw mut (*this).path_,
                );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ =
                    map_Node_ptr_f90f::begin_const((*(*this).current_).more as *const map_Node_ptr_f90f);
            }
            if Self::compiler_op_deref_const_b4d11(this).second.op_ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn compiler_op_eq_iterator_ref_const_cd35e(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::compiler_op_deref_const_b4d11(this).first == Self::compiler_op_deref_const_b4d11(other).first
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_iterator_ref_const_38d34(this: *const Self, other: *const Self) -> bool {
        !Self::compiler_op_eq_iterator_ref_const_cd35e(this, other)
    }

    #[inline]
    pub unsafe fn compiler_op_lt_iterator_ref_const_248e3(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::compiler_op_deref_const_b4d11(this).first < Self::compiler_op_deref_const_b4d11(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }

    #[inline]
    pub unsafe fn begin_FieldOrElementValue(
        tree: *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree,
        def_value: WasmLoadElimination_FieldOrElementValue,
    ) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ =
            compiler_PersistentMap_7e2e3::<*mut Node, WasmLoadElimination_FieldOrElementValue>::FindLeftmost(
                tree,
                &raw mut (*i).level_,
                &raw mut (*i).path_,
            );
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Node_ptr_f90f::begin_const((*(*i).current_).more as *const map_Node_ptr_f90f);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::compiler_op_deref_const_b4d11(i).second.op_ne(def_value) {
            Self::compiler_op_inc_5161e(i);
        }
        *i
    }
}

impl PersistentMap_Variable_Node_ptr_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_68d25(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_127a>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<Variable, *mut Node, __tree_node_1af7>(
                    (*this).more_iter_,
                    map_Variable_1886::end_const((*(*this).current_).more as *const map_Variable_1886),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value_);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_Variable_Node_ptr_FocusedTree, 32>::op_index(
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
                *__Cr_array_b7f31::<*const PersistentMap_Variable_Node_ptr_FocusedTree, 32>::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = compiler_PersistentMap_7e2e3::<Variable, *mut Node>::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ =
                    map_Variable_1886::begin_const((*(*this).current_).more as *const map_Variable_1886);
            }
            if Self::compiler_op_deref_const_b4d11(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn compiler_op_eq_iterator_ref_const_e990c(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::compiler_op_deref_const_b4d11(this).first.op_eq(Self::compiler_op_deref_const_b4d11(other).first)
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_iterator_ref_const_813d4(this: *const Self, other: *const Self) -> bool {
        !Self::compiler_op_eq_iterator_ref_const_e990c(this, other)
    }

    #[inline]
    pub unsafe fn compiler_op_lt_iterator_ref_const_ba1c2(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::compiler_op_deref_const_b4d11(this).first.op_lt(Self::compiler_op_deref_const_b4d11(other).first)
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }

    #[inline]
    pub unsafe fn begin_Node_ptr(
        tree: *const PersistentMap_Variable_Node_ptr_FocusedTree,
        def_value: *mut Node,
    ) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = compiler_PersistentMap_7e2e3::<Variable, *mut Node>::FindLeftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path_,
        );
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ = map_Variable_1886::begin_const((*(*i).current_).more as *const map_Variable_1886);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::compiler_op_deref_const_b4d11(i).second == def_value {
            Self::compiler_op_inc_68d25(i);
        }
        *i
    }
}

impl PersistentMap_u32_289a_iterator {
    #[inline]
    pub unsafe fn compiler_op_eq_iterator_ref_const_37fff(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::compiler_op_deref_const_91d5d(this).first == Self::compiler_op_deref_const_91d5d(other).first
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_iterator_ref_const_73452(this: *const Self, other: *const Self) -> bool {
        !Self::compiler_op_eq_iterator_ref_const_37fff(this, other)
    }

    #[inline]
    pub unsafe fn compiler_op_lt_iterator_ref_const_75a54(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::compiler_op_deref_const_91d5d(this).first < Self::compiler_op_deref_const_91d5d(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl<Value: Copy, T: Copy>
    PersistentMap_iterator<
        *mut Node,
        Value,
        hash<*mut Node>,
        __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        T,
    >
{
    #[inline]
    pub unsafe fn compiler_op_eq_iterator_ref_const_5fa31(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current_).key_hash.op_ne((*(*other).current_).key_hash) {
            false
        } else {
            Self::compiler_op_deref_const_91d5d(this).first == Self::compiler_op_deref_const_91d5d(other).first
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_iterator_ref_const_75a25(this: *const Self, other: *const Self) -> bool {
        !Self::compiler_op_eq_iterator_ref_const_5fa31(this, other)
    }

    #[inline]
    pub unsafe fn compiler_op_lt_iterator_ref_const_b4e4b(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::compiler_op_deref_const_91d5d(this).first < Self::compiler_op_deref_const_91d5d(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }
}

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMap_iterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }

    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const Value { &raw const (*this).def_value_ }

    #[inline]
    pub unsafe fn end(def_value: Value) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: Value) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator::<__tree_const_iterator<__value_type<Key, Value>, *mut T>>::new();
        (*this).current_ = std::ptr::null::<PersistentMap_FocusedTree<Key, Value, Hasher, U>>();
        (*this).def_value_ = def_value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_double_iterator<Key, Value, Hasher, T, U> {
    pub first_: PersistentMap_iterator<Key, Value, Hasher, T, U>,
    pub second_: PersistentMap_iterator<Key, Value, Hasher, T, U>,
    pub first_current_: bool,
    pub second_current_: bool,
    pub _of: std::marker::PhantomData<(Hasher, T)>,
}

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_double_iterator = PersistentMap_double_iterator<
    i32,
    u32,
    PersistentMapTest_Zip_Test_TestBody_bad_hash,
    __tree_node___value_type_i32_u32_void_ptr,
    internal_ZoneMap_10317<i32, u32>,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMap_double_iterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }
}

pub type PersistentMap_i32_5ccd_double_iterator = PersistentMap_double_iterator<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
    __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
    ZoneMap_i32_9ed1,
>;

pub type PersistentMap_u32_289a_double_iterator = PersistentMap_double_iterator<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<u32>,
    __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
    ZoneMap_u32_00e1,
>;

pub type PersistentMap_Node_ptr_FieldInfo_double_iterator = PersistentMap_double_iterator<
    *mut Node,
    CsaLoadElimination_FieldInfo,
    hash<*mut Node>,
    __tree_node_00c2,
    internal_ZoneMap_Node_ptr_FieldInfo_f41a2,
>;

pub type PersistentMap_Node_ptr_aaa8_double_iterator = PersistentMap_double_iterator<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
    ZoneMap_Node_ptr_862a,
>;

pub type PersistentMap_Node_ptr_b61d_double_iterator = PersistentMap_double_iterator<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_ebf7, pair_Node_ptr_d203>,
    ZoneMap_Node_ptr_f31d,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_double_iterator = PersistentMap_double_iterator<
    *mut Node,
    WasmLoadElimination_FieldOrElementValue,
    hash<*mut Node>,
    __tree_node_47d6,
    ZoneMap_Node_ptr_FieldOrElementValue,
>;

pub type PersistentMap_Variable_Node_ptr_double_iterator =
    PersistentMap_double_iterator<Variable, *mut Node, hash<Variable>, __tree_node_1af7, ZoneMap_Variable_Node_ptr>;

impl PersistentMap_i32_5ccd_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_0a50b(this: *mut Self) -> tuple_i32_1706 {
        if (*this).first_current_ {
            let mut pair = PersistentMap_i32_5ccd_iterator::compiler_op_deref_const_91d5d(&raw const (*this).first_);
            make_tuple_i32_ref_c48c(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_i32_5ccd_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_).second
                } else {
                    *PersistentMap_i32_5ccd_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair = PersistentMap_i32_5ccd_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_);
            make_tuple_i32_ref_3519(
                pair.first,
                PersistentMap_i32_5ccd_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_1421e(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_i32_5ccd_iterator::compiler_op_inc_399a0(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_i32_5ccd_iterator::compiler_op_inc_399a0(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_277c4(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_iterator_iterator_277c4(
        this: *mut Self,
        first: PersistentMap_i32_5ccd_iterator,
        second: PersistentMap_i32_5ccd_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_i32_5ccd_iterator::compiler_op_eq_iterator_ref_const_bfbfa(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_i32_5ccd_iterator::compiler_op_lt_iterator_ref_const_1b79d(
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

    #[inline]
    pub unsafe fn compiler_op_ne_double_iterator_ref_c5cfc(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_i32_5ccd_iterator::compiler_op_ne_iterator_ref_const_62d43(
            &raw const (*this).first_,
            &raw const (*other).first_,
        ) || PersistentMap_i32_5ccd_iterator::compiler_op_ne_iterator_ref_const_62d43(
            &raw const (*this).second_,
            &raw const (*other).second_,
        )
    }
}

impl PersistentMap_u32_289a_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_0fc58(this: *mut Self) -> tuple_u32_93d2 {
        if (*this).first_current_ {
            let mut pair = PersistentMap_u32_289a_iterator::compiler_op_deref_const_91d5d(&raw const (*this).first_);
            make_tuple_u32_ref_520e(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_u32_289a_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_).second
                } else {
                    *PersistentMap_u32_289a_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair = PersistentMap_u32_289a_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_);
            make_tuple_u32_ref_55d8(
                pair.first,
                PersistentMap_u32_289a_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_14115(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_u32_289a_iterator::compiler_op_inc_4c929(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_u32_289a_iterator::compiler_op_inc_4c929(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_04593(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_iterator_iterator_04593(
        this: *mut Self,
        first: PersistentMap_u32_289a_iterator,
        second: PersistentMap_u32_289a_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_u32_289a_iterator::compiler_op_eq_iterator_ref_const_37fff(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_u32_289a_iterator::compiler_op_lt_iterator_ref_const_75a54(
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

    #[inline]
    pub unsafe fn compiler_op_ne_double_iterator_ref_4453b(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_u32_289a_iterator::compiler_op_ne_iterator_ref_const_73452(
            &raw const (*this).first_,
            &raw const (*other).first_,
        ) || PersistentMap_u32_289a_iterator::compiler_op_ne_iterator_ref_const_73452(
            &raw const (*this).second_,
            &raw const (*other).second_,
        )
    }
}

impl PersistentMap_Node_ptr_FieldInfo_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_89773(this: *mut Self) -> tuple_Node_ptr_FieldInfo_FieldInfo {
        if (*this).first_current_ {
            let pair =
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_FieldInfo_ref_FieldInfo_ref_1148(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_)
                        .second
                } else {
                    *PersistentMap_Node_ptr_FieldInfo_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair =
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_FieldInfo_ref_FieldInfo_ref_1148(
                pair.first,
                *PersistentMap_Node_ptr_FieldInfo_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_1ad0b(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_16239(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_aaa8_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_6b566(this: *mut Self) -> tuple_Node_ptr_2b52 {
        if (*this).first_current_ {
            let mut pair =
                PersistentMap_Node_ptr_aaa8_iterator::compiler_op_deref_const_91d5d(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_4b1d(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_Node_ptr_aaa8_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_)
                        .second
                } else {
                    *PersistentMap_Node_ptr_aaa8_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair =
                PersistentMap_Node_ptr_aaa8_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_980f(
                pair.first,
                PersistentMap_Node_ptr_aaa8_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_61652(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_aaa8_iterator::compiler_op_inc_4c929(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_aaa8_iterator::compiler_op_inc_4c929(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_16239(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_b61d_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_b3f1d(this: *mut Self) -> tuple_Node_ptr_e3db {
        if (*this).first_current_ {
            let mut pair =
                PersistentMap_Node_ptr_b61d_iterator::compiler_op_deref_const_91d5d(&raw const (*this).first_);
            make_tuple_Node_ptr_ref_435b(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current_ {
                    PersistentMap_Node_ptr_b61d_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_)
                        .second
                } else {
                    *PersistentMap_Node_ptr_b61d_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let mut pair =
                PersistentMap_Node_ptr_b61d_iterator::compiler_op_deref_const_91d5d(&raw const (*this).second_);
            make_tuple_Node_ptr_ref_c97d(
                pair.first,
                PersistentMap_Node_ptr_b61d_iterator::def_value(&raw mut (*this).first_),
                &raw mut pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_7b131(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_b61d_iterator::compiler_op_inc_68df5(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_b61d_iterator::compiler_op_inc_68df5(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_16239(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }
}

impl PersistentMap_Node_ptr_FieldOrElementValue_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_bb801(this: *mut Self) -> tuple_Node_ptr_ba64 {
        if (*this).first_current_ {
            let pair = PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_deref_const_b4d11(
                &raw const (*this).first_,
            );
            make_tuple_Node_ptr_ref_FieldOrElementValue_ref_FieldOrEle(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_deref_const_b4d11(
                        &raw const (*this).second_,
                    )
                    .second
                } else {
                    *PersistentMap_Node_ptr_FieldOrElementValue_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair = PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_deref_const_b4d11(
                &raw const (*this).second_,
            );
            make_tuple_Node_ptr_ref_FieldOrElementValue_ref_FieldOrEle(
                pair.first,
                *PersistentMap_Node_ptr_FieldOrElementValue_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_9a1a0(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_inc_5161e(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_inc_5161e(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_195a1(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_iterator_iterator_195a1(
        this: *mut Self,
        first: PersistentMap_Node_ptr_FieldOrElementValue_iterator,
        second: PersistentMap_Node_ptr_FieldOrElementValue_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_eq_iterator_ref_const_cd35e(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_lt_iterator_ref_const_248e3(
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

    #[inline]
    pub unsafe fn compiler_op_ne_double_iterator_ref_c2cde(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_ne_iterator_ref_const_38d34(
            &raw const (*this).first_,
            &raw const (*other).first_,
        ) || PersistentMap_Node_ptr_FieldOrElementValue_iterator::compiler_op_ne_iterator_ref_const_38d34(
            &raw const (*this).second_,
            &raw const (*other).second_,
        )
    }
}

impl PersistentMap_Variable_Node_ptr_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_ba07d(this: *mut Self) -> tuple_Variable_Node_ptr_Node_ptr {
        if (*this).first_current_ {
            let pair =
                PersistentMap_Variable_Node_ptr_iterator::compiler_op_deref_const_b4d11(&raw const (*this).first_);
            make_tuple_Variable_ref(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_Variable_Node_ptr_iterator::compiler_op_deref_const_b4d11(&raw const (*this).second_)
                        .second
                } else {
                    *PersistentMap_Variable_Node_ptr_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair =
                PersistentMap_Variable_Node_ptr_iterator::compiler_op_deref_const_b4d11(&raw const (*this).second_);
            make_tuple_Variable_ref(
                pair.first,
                *PersistentMap_Variable_Node_ptr_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_c28ca(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_Variable_Node_ptr_iterator::compiler_op_inc_68d25(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_Variable_Node_ptr_iterator::compiler_op_inc_68d25(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_09d64(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_iterator_iterator_09d64(
        this: *mut Self,
        first: PersistentMap_Variable_Node_ptr_iterator,
        second: PersistentMap_Variable_Node_ptr_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_Variable_Node_ptr_iterator::compiler_op_eq_iterator_ref_const_e990c(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_Variable_Node_ptr_iterator::compiler_op_lt_iterator_ref_const_ba1c2(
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

    #[inline]
    pub unsafe fn compiler_op_ne_double_iterator_ref_ff693(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_Variable_Node_ptr_iterator::compiler_op_ne_iterator_ref_const_813d4(
            &raw const (*this).first_,
            &raw const (*other).first_,
        ) || PersistentMap_Variable_Node_ptr_iterator::compiler_op_ne_iterator_ref_const_813d4(
            &raw const (*this).second_,
            &raw const (*other).second_,
        )
    }
}

impl<Value: Copy, T: Copy>
    PersistentMap_double_iterator<
        *mut Node,
        Value,
        hash<*mut Node>,
        __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        T,
    >
{
    #[inline]
    pub unsafe fn compiler_ctor_iterator_iterator_16239(
        this: *mut Self,
        first: PersistentMap_iterator<
            *mut Node,
            Value,
            hash<*mut Node>,
            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >,
        second: PersistentMap_iterator<
            *mut Node,
            Value,
            hash<*mut Node>,
            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_iterator::<
            *mut Node,
            Value,
            hash<*mut Node>,
            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >::compiler_op_eq_iterator_ref_const_5fa31(&raw const (*this).first_, &raw const (*this).second_)
        {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_iterator::<
            *mut Node,
            Value,
            hash<*mut Node>,
            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >::compiler_op_lt_iterator_ref_const_b4e4b(
            &raw const (*this).first_, &raw const (*this).second_
        ) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_double_iterator_ref_f3a8f(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_iterator::<
            *mut Node,
            Value,
            hash<*mut Node>,
            __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >::compiler_op_ne_iterator_ref_const_75a25(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_iterator::<
                *mut Node,
                Value,
                hash<*mut Node>,
                __Cr___tree_node_c55ed<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                T,
            >::compiler_op_ne_iterator_ref_const_75a25(
                &raw const (*this).second_, &raw const (*other).second_
            )
    }
}

impl PersistentMap_71cd {
    pub unsafe fn Set_pair_Node_ptr_usize_BranchCondition(
        this: *mut Self,
        key: pair<*mut Node, usize>,
        mut new_value: BranchCondition,
    ) {
        Self::compiler_Modify_Lambda_pair_Node_ptr_usize_Lambda_407_ec4c6(
            this,
            key,
            PersistentMap_71cd_Set_Lambda { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn compiler_Modify_Lambda_pair_Node_ptr_usize_Lambda_407_ec4c6(
        this: *mut Self,
        mut key: pair<*mut Node, usize>,
        f: PersistentMap_71cd_Set_Lambda,
    ) {
        let key_hash = PersistentMap_71cd_HashValue::new(
            rt::zeroed!(hash_pair_Node_ptr_usize).call_pair_Node_ptr_usize_ref(&raw const key),
        );
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_71cd_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_cee4 = std::ptr::null_mut::<ZoneMap_cee4>();
        let old_value = Self::GetFocusedValue_pair_Node_ptr_usize_ref(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_71cd_Set_Lambda::call_BranchCondition_ptr(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<BranchCondition>::call_BranchCondition_ref(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<BranchCondition>),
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
            more = Zone::internal_New_Zone_ptr_102_01757::<
                pair<*mut Node, usize>,
                BranchCondition,
                less_pair_Node_ptr_usize,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_cee4::internal_op_assign_T_d17ef(more, (*old).more);
            } else {
                map_b2f2::erase_pair_Node_ptr_usize_ref(
                    more as *mut map_b2f2,
                    PersistentMap_71cd_KeyValue::key(&raw const (*old).key_value),
                );
                map_b2f2::__Cr_emplace_pair_Node_ptr_usize_ref_T_1185_7658d(
                    more as *mut map_b2f2,
                    PersistentMap_71cd_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_71cd_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_b2f2::erase_pair_Node_ptr_usize_ref(more as *mut map_b2f2, &raw const key);
            map_b2f2::__Cr_emplace_pair_Node_ptr_usize_ref_T_1185_9ad71(
                more as *mut map_b2f2,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_71cd_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const PersistentMap_71cd_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_71cd_FocusedTree,
            PersistentMap_71cd_FocusedTree {
                key_value: PersistentMap_71cd_KeyValue::compiler_new_T_T_67337(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_71cd_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_71cd_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_71cd_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_pair_Node_ptr_usize_NodeWithType {
    pub unsafe fn Set_pair_Node_ptr_usize_NodeWithType(
        this: *mut Self,
        key: pair<*mut Node, usize>,
        mut new_value: NodeWithType,
    ) {
        Self::compiler_Modify_Lambda_pair_Node_ptr_usize_Lambda_407_caa6b(
            this,
            key,
            PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda {
                new_value: &raw mut new_value,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn compiler_Modify_Lambda_pair_Node_ptr_usize_Lambda_407_caa6b(
        this: *mut Self,
        mut key: pair<*mut Node, usize>,
        f: PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda,
    ) {
        let key_hash = PersistentMap_pair_Node_ptr_usize_NodeWithType_HashValue::new(
            rt::zeroed!(hash_pair_Node_ptr_usize).call_pair_Node_ptr_usize_ref(&raw const key),
        );
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_pair_Node_ptr_usize_NodeWithType =
            std::ptr::null_mut::<ZoneMap_pair_Node_ptr_usize_NodeWithType>();
        let old_value = Self::GetFocusedValue_pair_Node_ptr_usize_ref(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<NodeWithType>::call_NodeWithType_ref(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<NodeWithType>),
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
            more = Zone::internal_New_Zone_ptr_102_01757::<
                pair<*mut Node, usize>,
                NodeWithType,
                less_pair_Node_ptr_usize,
            >((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_pair_Node_ptr_usize_NodeWithType::internal_op_assign_T_d17ef(more, (*old).more);
            } else {
                map_f200::erase_pair_Node_ptr_usize_ref(
                    more as *mut map_f200,
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::key(&raw const (*old).key_value),
                );
                map_f200::__Cr_emplace_pair_Node_ptr_usize_ref_T_1185_7658d(
                    more as *mut map_f200,
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_f200::erase_pair_Node_ptr_usize_ref(more as *mut map_f200, &raw const key);
            map_f200::__Cr_emplace_pair_Node_ptr_usize_ref_T_1185_9ad71(
                more as *mut map_f200,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree,
            PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
                key_value: PersistentMap_pair_Node_ptr_usize_NodeWithType_KeyValue::compiler_new_T_T_67337(
                    key,
                    &raw mut new_value,
                ),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree, 32>::op_index(
                    path, i as usize,
                );
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_Set_Lambda<Key, Value, Hasher> {
    pub new_value: *mut Value,
    pub _of: std::marker::PhantomData<(Key, Hasher)>,
}

pub type PersistentMap_Node_ptr_aaa8_Set_Lambda = PersistentMap_Set_Lambda<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    hash<*mut Node>,
>;

pub type PersistentMap_u32_289a_Set_Lambda =
    PersistentMap_Set_Lambda<u32, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>, hash<u32>>;

pub type PersistentMap_Node_ptr_FieldInfo_Set_Lambda =
    PersistentMap_Set_Lambda<*mut Node, CsaLoadElimination_FieldInfo, hash<*mut Node>>;

pub type PersistentMap_71cd_Set_Lambda =
    PersistentMap_Set_Lambda<pair<*mut Node, usize>, BranchCondition, hash_pair_Node_ptr_usize>;

pub type PersistentMap_i32_5ccd_Set_Lambda = PersistentMap_Set_Lambda<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    hash<i32>,
>;

pub type PersistentMap_Node_ptr_FieldOrElementValue_Set_Lambda =
    PersistentMap_Set_Lambda<*mut Node, WasmLoadElimination_FieldOrElementValue, hash<*mut Node>>;

pub type PersistentMap_pair_Node_ptr_usize_NodeWithType_Set_Lambda =
    PersistentMap_Set_Lambda<pair<*mut Node, usize>, NodeWithType, hash_pair_Node_ptr_usize>;

pub type PersistentMap_Variable_Node_ptr_Set_Lambda = PersistentMap_Set_Lambda<Variable, *mut Node, hash<Variable>>;

pub type PersistentMap_i32_i32_Set_Lambda = PersistentMap_Set_Lambda<i32, i32, hash<i32>>;

#[cfg(feature = "unittests")]
pub type PersistentMap_i32_u32_bad_hash_Set_Lambda =
    PersistentMap_Set_Lambda<i32, u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>;

impl<Key: Copy, Value: Copy, Hasher: Copy> PersistentMap_Set_Lambda<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut Value) { *value = *(*this).new_value; }
}

impl PersistentMap_71cd_Set_Lambda {
    #[inline]
    pub unsafe fn call_BranchCondition_ptr(this: *const Self, value: *mut BranchCondition) {
        BranchCondition::op_assign(value, (*this).new_value);
    }
}

impl PersistentMap_Node_ptr_FieldInfo_Set_Lambda {
    #[inline]
    pub unsafe fn call_FieldInfo_ptr(this: *const Self, value: *mut CsaLoadElimination_FieldInfo) {
        CsaLoadElimination_FieldInfo::op_assign(value, (*this).new_value);
    }
}
