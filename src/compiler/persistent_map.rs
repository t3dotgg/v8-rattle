// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::utility;
use crate::lib::array::{ArrayFocusedTree, ArrayFocusedTree_2, ArrayFocusedTree_3, array};
use crate::lib::functional::{LessNode, LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorNodePtrPersistentMapNode, MapFieldInfo, MapFieldOrElementValue,
    MapNodePtrPersistentMapI32, MapNodePtrPersistentMapNodeFieldInfo, MapNodePtrPersistentMapU32, MapNodePtrVariable,
    MapPairZoneAllocator, MapValueCompareNodePtrPersistentMapVoidNode, __lazy_synth_three_way_comparator,
    __map_const_iterator, __map_value_compare, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::{Construct, allocator_traits, unique_ptr_2};
use crate::lib::tree::{
    CopyConstructTree, FindEqual, GetValue, TreeConstIteratorI32ValueTypeNode,
    TreeConstIteratorNodePtrValueTypeFieldInfo, TreeConstIteratorNodePtrValueTypeFieldOrElementValue,
    TreeConstIteratorU32ValueTypeNode, TreeConstIteratorVariableValueType, TreeNodeFieldInfo,
    TreeNodeFieldOrElementValue, TreeNodeI32I32, TreeNodeNodePtrVariable, TreeNodePtrPersistentMapI32,
    TreeNodePtrPersistentMapU32, TreeNodeU32I32, __tree_2, __tree_const_iterator, __tree_node, __tree_node_2,
    __tree_node_destructor,
};
use crate::lib::tuple::{
    get_1_2, get_2_2, make_tuple_12, make_tuple_node_ptr_persistent_map, make_tuple_node_ptr_persistent_map_ref,
    tuple_3,
};
use crate::lib::utility::{PairI32ConstNode, PairNodePtrFieldOrElementValue, PairU32ConstNode, pair};
use crate::opaque::{
    ValueTypeNodePtrPersistentMapI32, ValueTypeNodePtrPersistentMapNodeFieldOrElementValue,
    ValueTypeNodePtrPersistentMapU32, __value_type,
};
use crate::src::base::hashing::{HashNode, HashValue, hash};
use crate::src::base::logging::unreachable;
use crate::src::compiler::branch_elimination::{AssignMove, BranchCondition, Ne};
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::node::Node;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::copies::lib::utility::eq_node_ptr;
use crate::src::copies::zone::zone_containers::ZoneMapNodePtrPersistentMapNodeFieldOrElementValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    ZoneMap, ZoneMapFieldInfo, ZoneMapFieldOrElementValue, ZoneMapLess, ZoneMapNodePtrPersistentMapI32,
    ZoneMapNodePtrPersistentMapNodeFieldInfo, ZoneMapNodePtrPersistentMapU32, ZoneMapNodePtrVariable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::persistent_unittest::bad_hash;
use rt::offset_of;

/// A fast and possibly incomplete equality check. If it returns false, the
/// values are certainly not equal, otherwise we do not know. The template is
/// intended to be specialized for types with expensive equality checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> may_be_unequal<T> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: *const T, b: *const T) -> bool
    where
        T: Ne,
    {
        <T as Ne>::ne(a, b)
    }
}

impl may_be_unequal<CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn call_field_info(
        this: *mut Self,
        a: CsaLoadEliminationFieldInfo,
        b: CsaLoadEliminationFieldInfo,
    ) -> bool {
        a.ne(b)
    }
}

impl may_be_unequal<*mut Node> {
    #[inline]
    pub unsafe fn call_node(this: *mut Self, a: *mut Node, b: *mut Node) -> bool { a != b }
}

impl may_be_unequal<FieldOrElementValue> {
    #[inline]
    pub unsafe fn call_field_or_element_value(this: *mut Self, a: FieldOrElementValue, b: FieldOrElementValue) -> bool {
        a.ne(b)
    }
}

pub trait Call_2<T>: Sized {
    unsafe fn call(this: *mut Self, a: T, b: T) -> bool;
}

impl Call_2<CsaLoadEliminationFieldInfo> for may_be_unequal<CsaLoadEliminationFieldInfo> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: CsaLoadEliminationFieldInfo, b: CsaLoadEliminationFieldInfo) -> bool {
        may_be_unequal::<CsaLoadEliminationFieldInfo>::call_field_info(this, a, b)
    }
}

impl Call_2<FieldOrElementValue> for may_be_unequal<FieldOrElementValue> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, a: FieldOrElementValue, b: FieldOrElementValue) -> bool {
        may_be_unequal::<FieldOrElementValue>::call_field_or_element_value(this, a, b)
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
pub struct PersistentMap_2<Value, Hasher = hash<Value>> {
    pub tree: *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
    pub def_value: Value,
    pub zone: *mut Zone,
    pub _of: std::marker::PhantomData<Hasher>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap<Key, Value> {
    pub tree: *const PersistentMapFocusedTree<Key, Value>,
    pub def_value: Value,
    pub zone: *mut Zone,
}

pub type PersistentMapI32 = PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapNodePtrPairHashBranchCondition = PersistentMap<pair<*mut Node, usize>, BranchCondition>;

pub type PersistentMapNodePtrPairHashNodeWithType = PersistentMap<pair<*mut Node, usize>, NodeWithType>;

pub type PersistentMapU32 = PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapNodePtrHashFieldInfo =
    PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapNodePtrHashFieldOrElementValue {
    pub tree: *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue,
    pub def_value: PersistentMap<*mut Node, FieldOrElementValue>,
    pub zone: *mut Zone,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PersistentMapBit {
    Left = 0,
    Right = 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapKeyValue<Key, Value, Hasher = hash<Key>> {
    pub base: pair<Key, Value>,
    pub _of: std::marker::PhantomData<Hasher>,
}

impl<Key: Copy, Value: Copy, Hasher: Copy> PersistentMapKeyValue<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const Key { &raw const (*this).base.first }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const Value { &raw const (*this).base.second }

    #[inline]
    pub unsafe fn new(p1: Key, p2: Value) -> Self {
        Self { base: pair::<Key, Value>::with_u1(p1, p2), _of: std::marker::PhantomData }
    }
}

/// An iterable to iterate over the two maps in lockstep.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapZipIterable<Key, Value, Hasher = hash<Key>, T = PersistentMap<Key, Value>> {
    pub a: T,
    pub b: T,
    pub _of: std::marker::PhantomData<(Key, Value, Hasher)>,
}

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy> PersistentMapZipIterable<Key, Value, Hasher, T> {
    #[inline]
    pub unsafe fn begin<U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
    ) -> PersistentMapDoubleIterator<Key, Value, Hasher, U, V>
    where
        PersistentMapIterator<Key, Value, Hasher, U, V>: Eq + Lt,
        T: Begin_2<Key, Value, Hasher, U, V, W>,
    {
        rt::local!(
            v = PersistentMapDoubleIterator::<Key, Value, Hasher, U, V>::construct(
                <T as Begin_2<Key, Value, Hasher, U, V, W>>::begin(&raw const (*this).a),
                <T as Begin_2<Key, Value, Hasher, U, V, W>>::begin(&raw const (*this).b)
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn end<U: Copy, V: Copy>(this: *mut Self) -> PersistentMapDoubleIterator<Key, Value, Hasher, U, V>
    where
        PersistentMapIterator<Key, Value, Hasher, U, V>: Eq + Lt,
        T: End<Key, Value, Hasher, U, V>,
    {
        rt::local!(
            v = PersistentMapDoubleIterator::<Key, Value, Hasher, U, V>::construct(
                <T as End<Key, Value, Hasher, U, V>>::end(&raw const (*this).a),
                <T as End<Key, Value, Hasher, U, V>>::end(&raw const (*this).b)
            )
        );
        *v
    }
}

pub const HASH_BITS: usize = 32;

impl<Key: Copy, Value: Copy> PersistentMapKeyValue<Key, Value> {
    #[inline]
    pub unsafe fn new_2(p1: Key, p2: *mut Value) -> Self {
        Self { base: pair::<Key, Value>::with_u1_2(p1, p2), _of: std::marker::PhantomData }
    }
}

impl PersistentMapI32 {
    #[inline]
    pub unsafe fn get_i32(this: *const Self, key: *const i32) -> *const PersistentMap<*mut Node, FieldOrElementValue> {
        let key_hash = PersistentMapHashValueI32::new(rt::zeroed!(hash<i32>).call_i32(*key));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value_i32(this, tree, key)
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn modify_i32(this: *mut Self, mut key: i32, f: PersistentMapSetClosureI32) {
        let key_hash = PersistentMapHashValueI32::new(rt::zeroed!(hash<i32>).call_i32(key));
        rt::local!(path, array<*const PersistentMapFocusedTreeNodeI32, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapNodePtrPersistentMapI32 = std::ptr::null_mut::<ZoneMapNodePtrPersistentMapI32>();
        let old_value = Self::get_focused_value_i32(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMapSetClosureI32::call(&raw const f, &raw mut new_value);
        if !MayBeUnequalFieldOrElementValue::call(
            &mut rt::zeroed!(MayBeUnequalFieldOrElementValue),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMapKeyValueI32::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapNodePtrPersistentMapI32>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapNodePtrPersistentMapI32::assign::<TreeNodePtrPersistentMapI32>(more, (*old).more);
            } else {
                MapNodePtrPersistentMapI32::erase_k::<(), ()>(
                    more as *mut MapNodePtrPersistentMapI32,
                    PersistentMapKeyValueI32::key(&raw const (*old).key_value),
                );
                MapNodePtrPersistentMapI32::emplace_3::<(), ()>(
                    more as *mut MapNodePtrPersistentMapI32,
                    PersistentMapKeyValueI32::key(&raw const (*old).key_value),
                    PersistentMapKeyValueI32::value(&raw const (*old).key_value),
                );
            }
            MapNodePtrPersistentMapI32::erase_k::<(), ()>(more as *mut MapNodePtrPersistentMapI32, &raw const key);
            MapNodePtrPersistentMapI32::emplace_ref::<*mut PersistentMap<*mut Node, FieldOrElementValue>, (), ()>(
                more as *mut MapNodePtrPersistentMapI32,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTreeNodeI32>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const PersistentMapFocusedTreeNodeI32>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTreeNodeI32,
            PersistentMapFocusedTreeNodeI32 {
                key_value: PersistentMapKeyValueI32::new_2(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTreeNodeI32>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMapFocusedTreeNodeI32::path(tree, i) =
                *array::<*const PersistentMapFocusedTreeNodeI32, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    /// Load value from the leaf node on the focused path of {tree}.
    pub unsafe fn get_focused_value_i32(
        this: *const Self,
        tree: *const PersistentMapFocusedTreeNodeI32,
        key: *const i32,
    ) -> *const PersistentMap<*mut Node, FieldOrElementValue> {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapNodePtrPersistentMapI32::find_const::<(), ()>(
                (*tree).more as *const MapNodePtrPersistentMapI32,
                key,
            );
            if eq_tree_const_iterator::<
                i32,
                PersistentMap<*mut Node, FieldOrElementValue>,
                __tree_node<ValueTypeNodePtrPersistentMapI32, PairI32ConstNode>,
            >(
                it, MapNodePtrPersistentMapI32::end_const((*tree).more as *const MapNodePtrPersistentMapI32)
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<TreeConstIteratorI32ValueTypeNode>::arrow(&raw const it)).second
            }
        } else if *key == *PersistentMapKeyValueI32::key(&raw const (*tree).key_value) {
            PersistentMapKeyValueI32::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Value: Copy> PersistentMap<pair<*mut Node, usize>, Value> {
    #[inline]
    pub unsafe fn get_node(this: *const Self, key: *const pair<*mut Node, usize>) -> *const Value {
        let key_hash = <PersistentMapHashValue<pair<*mut Node, usize>, Value>>::new(
            rt::zeroed!(HashNode).call_3::<*mut Node, usize>(key),
        );
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value_focused_tree(this, tree, key)
    }

    pub unsafe fn modify(
        this: *mut Self,
        mut key: pair<*mut Node, usize>,
        f: PersistentMapSetClosure<pair<*mut Node, usize>, Value>,
    ) where
        unique_ptr_2<
            __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >,
            >,
        >: rt::Destroy,
        PersistentMapSetClosure<pair<*mut Node, usize>, Value>: Call<Value>,
        Value: Ne,
        __tree_2<
            __value_type<pair<*mut Node, usize>, Value>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, Value>, LessNode>,
            ZoneAllocator<pair<pair<*mut Node, usize>, Value>>,
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >,
        >: CopyConstructTree<
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                (),
            >,
        allocator_traits<
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >,
        >: Construct<
                *mut ZoneAllocator<
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >,
                pair<pair<*mut Node, usize>, Value>,
                pair<*mut Node, usize>,
                *const Value,
                *const pair<*mut Node, usize>,
                *const Value,
            > + Construct<
                *mut ZoneAllocator<
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >,
                pair<pair<*mut Node, usize>, Value>,
                pair<*mut Node, usize>,
                *mut Value,
                *mut pair<*mut Node, usize>,
                *mut Value,
            >,
    {
        let key_hash = <PersistentMapHashValue<pair<*mut Node, usize>, Value>>::new(
            rt::zeroed!(HashNode).call_3::<*mut Node, usize>(&raw const key),
        );
        rt::local!(path, array<*const PersistentMapFocusedTree<pair<*mut Node, usize>, Value>, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<pair<*mut Node, usize>, Value, LessNode> =
            std::ptr::null_mut::<ZoneMap<pair<*mut Node, usize>, Value, LessNode>>();
        let old_value = Self::get_focused_value_focused_tree(this, old, &raw const key);
        let mut new_value = *old_value;
        <PersistentMapSetClosure<pair<*mut Node, usize>, Value> as Call<Value>>::call(&raw const f, &raw mut new_value);
        if !may_be_unequal::<Value>::call(&mut rt::zeroed::<may_be_unequal<Value>>(), old_value, &raw const new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && eq_node_ptr(
                    *<PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::key(&raw const (*old).key_value),
                    key,
                ))
        {
            more = Zone::make_zone::<ZoneMap<pair<*mut Node, usize>, Value, LessNode>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMap::<pair<*mut Node, usize>, Value, LessNode>::assign::<()>(more, (*old).more);
            } else {
                MapPairZoneAllocator::<
                    pair<*mut Node, usize>,
                    Value,
                    LessNode,
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >::erase_k::<(), ()>(
                    more as *mut MapPairZoneAllocator<
                        pair<*mut Node, usize>,
                        Value,
                        LessNode,
                        __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                    >,
                    <PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::key(&raw const (*old).key_value),
                );
                MapPairZoneAllocator::<
                    pair<*mut Node, usize>,
                    Value,
                    LessNode,
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >::emplace_3::<(), ()>(
                    more as *mut MapPairZoneAllocator<
                        pair<*mut Node, usize>,
                        Value,
                        LessNode,
                        __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                    >,
                    <PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::key(&raw const (*old).key_value),
                    <PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::value(&raw const (*old).key_value),
                );
            }
            MapPairZoneAllocator::<
                pair<*mut Node, usize>,
                Value,
                LessNode,
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >::erase_k::<(), ()>(
                more as *mut MapPairZoneAllocator<
                    pair<*mut Node, usize>,
                    Value,
                    LessNode,
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >,
                &raw const key,
            );
            MapPairZoneAllocator::<
                pair<*mut Node, usize>,
                Value,
                LessNode,
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >::emplace_ref::<*mut Value, (), ()>(
                more as *mut MapPairZoneAllocator<
                    pair<*mut Node, usize>,
                    Value,
                    LessNode,
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTree<pair<*mut Node, usize>, Value>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMapFocusedTree<pair<*mut Node, usize>, Value>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTree<pair<*mut Node, usize>, Value>,
            PersistentMapFocusedTree::<
                pair<*mut Node, usize>,
                Value,
                HashNode,
                ZoneMap<pair<*mut Node, usize>, Value, LessNode>,
            > {
                key_value: <PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::new_2(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTree<pair<*mut Node, usize>, Value>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<PersistentMapFocusedTree<pair<*mut Node, usize>, Value>>::path(tree, i) =
                *array::<*const PersistentMapFocusedTree<pair<*mut Node, usize>, Value>, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    pub unsafe fn get_focused_value_focused_tree(
        this: *const Self,
        tree: *const PersistentMapFocusedTree<pair<*mut Node, usize>, Value>,
        key: *const pair<*mut Node, usize>,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapPairZoneAllocator::<
                pair<*mut Node, usize>,
                Value,
                LessNode,
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >::find_const::<(), ()>(
                (*tree).more
                    as *const MapPairZoneAllocator<
                        pair<*mut Node, usize>,
                        Value,
                        LessNode,
                        __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                    >,
                key,
            );
            if eq_tree_const_iterator::<
                pair<*mut Node, usize>,
                Value,
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >(
                it,
                MapPairZoneAllocator::<
                    pair<*mut Node, usize>,
                    Value,
                    LessNode,
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >::end_const(
                    (*tree).more
                        as *const MapPairZoneAllocator<
                            pair<*mut Node, usize>,
                            Value,
                            LessNode,
                            __tree_node<
                                __value_type<pair<*mut Node, usize>, Value>,
                                pair<pair<*mut Node, usize>, Value>,
                            >,
                        >,
                ),
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<pair<*mut Node, usize>, Value>,
                        *mut __tree_node<
                            __value_type<pair<*mut Node, usize>, Value>,
                            pair<pair<*mut Node, usize>, Value>,
                        >,
                    >,
                >::arrow(&raw const it))
                .second
            }
        } else if eq_node_ptr(
            *key,
            *<PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::key(&raw const (*tree).key_value),
        ) {
            <PersistentMapKeyValue<pair<*mut Node, usize>, Value>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Key: Copy, Value: Copy> PersistentMap<Key, Value> {
    #[inline]
    pub unsafe fn get_2(this: *const Self, key: *const Key) -> *const Value
    where
        Key: HashValue,
        Self: GetFocusedValue<Key, Value>,
    {
        let key_hash = <PersistentMapHashValue<Key, Value>>::new(rt::zeroed::<hash<Key>>().call(*key));
        let tree = Self::find_hash(this, key_hash);
        <Self as GetFocusedValue<Key, Value>>::get_focused_value(this, tree, key)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool
    where
        Self: Eq_2,
    {
        !<Self as Eq_2>::eq(this, other)
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(this: *const Self) -> PersistentMapIterator<Key, Value>
    where
        PersistentMapIterator<Key, Value>: Begin<Key, Value, ZoneMap<Key, Value, less<Key>>, T>,
    {
        if (*this).tree.is_null() {
            return Self::end(this);
        }
        <PersistentMapIterator<Key, Value> as Begin<Key, Value, ZoneMap<Key, Value, less<Key>>, T>>::begin(
            (*this).tree,
            (*this).def_value,
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMapIterator<Key, Value> {
        <PersistentMapIterator<Key, Value>>::end((*this).def_value)
    }

    #[inline]
    pub unsafe fn zip(this: *const Self, other: *const Self) -> PersistentMapZipIterable<Key, Value> {
        PersistentMapZipIterable::<Key, Value, hash<Key>, PersistentMap<Key, Value>> {
            a: *this,
            b: *other,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: Value) -> Self {
        Self::with_tree(std::ptr::null::<PersistentMapFocusedTree<Key, Value>>(), zone, def_value)
    }

    #[inline]
    pub unsafe fn with_tree(
        tree: *const PersistentMapFocusedTree<Key, Value>,
        zone: *mut Zone,
        def_value: Value,
    ) -> Self {
        Self { tree, def_value, zone }
    }

    /// Add or overwrite an existing key-value pair.
    pub unsafe fn set(this: *mut Self, key: Key, mut new_value: Value)
    where
        Self: Modify<Key, Value, PersistentMapSetClosure<Key, Value>>,
    {
        <Self as Modify<Key, Value, PersistentMapSetClosure<Key, Value>>>::modify(
            this,
            key,
            PersistentMapSetClosure::<Key, Value, hash<Key>> {
                new_value: &raw mut new_value,
                _of: std::marker::PhantomData,
            },
        );
    }

    /// Find the {FocusedTree} that contains a key-value pair with key hash {hash}.
    pub unsafe fn find_hash(
        this: *const Self,
        hash: PersistentMapHashValue<Key, Value>,
    ) -> *const PersistentMapFocusedTree<Key, Value> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                <PersistentMapFocusedTree<Key, Value>>::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMapFocusedTree<Key, Value>>()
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
    pub unsafe fn find_hash_with_path(
        this: *const Self,
        hash: PersistentMapHashValue<Key, Value>,
        path: *mut array<*const PersistentMapFocusedTree<Key, Value>, 32>,
        length: *mut i32,
    ) -> *const PersistentMapFocusedTree<Key, Value> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                *array::<*const PersistentMapFocusedTree<Key, Value>, 32>::index(path, level_ as usize) =
                    if level_ < map_length {
                        <PersistentMapFocusedTree<Key, Value>>::path_const(tree, level_)
                    } else {
                        std::ptr::null::<PersistentMapFocusedTree<Key, Value>>()
                    };
                level_ = level_.wrapping_add(1);
            }
            *array::<*const PersistentMapFocusedTree<Key, Value>, 32>::index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                <PersistentMapFocusedTree<Key, Value>>::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMapFocusedTree<Key, Value>>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *array::<*const PersistentMapFocusedTree<Key, Value>, 32>::index(path, level_ as usize) =
                    <PersistentMapFocusedTree<Key, Value>>::path_const(tree, level_);
                level_ += 1;
            }
        }
        *length = level_;
        tree
    }

    /// Return the {FocusedTree} representing the left (bit==kLeft) or right
    /// (bit==kRight) child of the node on the path of {tree} at tree level
    /// {level}.
    pub unsafe fn get_child(
        tree: *const PersistentMapFocusedTree<Key, Value>,
        level_: i32,
        bit: PersistentMapBit,
    ) -> *const PersistentMapFocusedTree<Key, Value> {
        if (*tree).key_hash.index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            <PersistentMapFocusedTree<Key, Value>>::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMapFocusedTree<Key, Value>>()
        }
    }

    /// Find the leftmost path in the tree, starting at the node at tree level
    /// {level} on the path of {start}. Output the level of the leaf to {level} and
    /// the path to {path}.
    pub unsafe fn find_leftmost(
        start: *const PersistentMapFocusedTree<Key, Value>,
        level_: *mut i32,
        path: *mut array<*const PersistentMapFocusedTree<Key, Value>, 32>,
    ) -> *const PersistentMapFocusedTree<Key, Value> {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *array::<*const PersistentMapFocusedTree<Key, Value>, 32>::index(path, *level_ as usize) =
                    Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *array::<*const PersistentMapFocusedTree<Key, Value>, 32>::index(path, *level_ as usize) =
                        Self::get_child(current, *level_, PersistentMapBit::Left);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    unreachable!();
                }
            }
        }
        current
    }
}

impl<Value: Copy> PersistentMap<*mut Node, Value> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const *mut Node) -> *const Value {
        let key_hash =
            <PersistentMapHashValue<*mut Node, Value>>::new(rt::zeroed!(hash<*mut Node>).call_2::<Node>(*key));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    pub unsafe fn modify_node_set_closure(
        this: *mut Self,
        mut key: *mut Node,
        f: PersistentMapSetClosure<*mut Node, Value>,
    ) where
        unique_ptr_2<
            __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>>,
        >: rt::Destroy,
        PersistentMapSetClosure<*mut Node, Value>: Call<Value>,
        may_be_unequal<Value>: Call_2<Value>,
        __tree_2<
            __value_type<*mut Node, Value>,
            __map_value_compare<*mut Node, pair<*mut Node, Value>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, Value>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>,
        >: CopyConstructTree<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>, ()>,
        allocator_traits<ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>>: Construct<
                *mut ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>,
                pair<*mut Node, Value>,
                *mut Node,
                Value,
                *const *mut Node,
                *const Value,
            > + Construct<
                *mut ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>,
                pair<*mut Node, Value>,
                *mut Node,
                Value,
                *mut *mut Node,
                *mut Value,
            >,
    {
        let key_hash =
            <PersistentMapHashValue<*mut Node, Value>>::new(rt::zeroed!(hash<*mut Node>).call_2::<Node>(key));
        rt::local!(path, array<*const PersistentMapFocusedTree<*mut Node, Value>, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<*mut Node, Value, less<*mut Node>> =
            std::ptr::null_mut::<ZoneMap<*mut Node, Value, less<*mut Node>>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        <PersistentMapSetClosure<*mut Node, Value> as Call<Value>>::call(&raw const f, &raw mut new_value);
        if !<may_be_unequal<Value> as Call_2<Value>>::call(
            &mut rt::zeroed::<may_be_unequal<Value>>(),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *<PersistentMapKeyValue<*mut Node, Value>>::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMap<*mut Node, Value, less<*mut Node>>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMap::<*mut Node, Value, less<*mut Node>>::assign::<()>(more, (*old).more);
            } else {
                MapPairZoneAllocator::<
                    *mut Node,
                    Value,
                    less<*mut Node>,
                    __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                >::erase_k::<
                    __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                    __lazy_synth_three_way_comparator<
                        __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                        *mut Node,
                        pair<*mut Node, Value>,
                        utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                    >,
                >(
                    more as *mut MapPairZoneAllocator<
                        *mut Node,
                        Value,
                        less<*mut Node>,
                        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                    >,
                    <PersistentMapKeyValue<*mut Node, Value>>::key(&raw const (*old).key_value),
                );
                MapPairZoneAllocator::<
                    *mut Node,
                    Value,
                    less<*mut Node>,
                    __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                >::emplace::<
                    *const *mut Node,
                    *const Value,
                    *const *mut Node,
                    *const Value,
                    __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                    __lazy_synth_three_way_comparator<
                        __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                        *mut Node,
                        pair<*mut Node, Value>,
                        utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                    >,
                >(
                    more as *mut MapPairZoneAllocator<
                        *mut Node,
                        Value,
                        less<*mut Node>,
                        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                    >,
                    <PersistentMapKeyValue<*mut Node, Value>>::key(&raw const (*old).key_value),
                    <PersistentMapKeyValue<*mut Node, Value>>::value(&raw const (*old).key_value),
                );
            }
            MapPairZoneAllocator::<
                *mut Node,
                Value,
                less<*mut Node>,
                __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            >::erase_k::<
                __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                    *mut Node,
                    pair<*mut Node, Value>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                >,
            >(
                more as *mut MapPairZoneAllocator<
                    *mut Node,
                    Value,
                    less<*mut Node>,
                    __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                >,
                &raw const key,
            );
            MapPairZoneAllocator::<
                *mut Node,
                Value,
                less<*mut Node>,
                __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            >::emplace::<
                *mut *mut Node,
                *mut Value,
                *mut *mut Node,
                *mut Value,
                __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                    *mut Node,
                    pair<*mut Node, Value>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                >,
            >(
                more as *mut MapPairZoneAllocator<
                    *mut Node,
                    Value,
                    less<*mut Node>,
                    __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                >,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTree<*mut Node, Value>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMapFocusedTree<*mut Node, Value>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTree<*mut Node, Value>,
            PersistentMapFocusedTree::<*mut Node, Value, hash<*mut Node>, ZoneMap<*mut Node, Value, less<*mut Node>>> {
                key_value: <PersistentMapKeyValue<*mut Node, Value>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTree<*mut Node, Value>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<PersistentMapFocusedTree<*mut Node, Value>>::path(tree, i) =
                *array::<*const PersistentMapFocusedTree<*mut Node, Value>, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const PersistentMapFocusedTree<*mut Node, Value>,
        key: *const *mut Node,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapPairZoneAllocator::<
                *mut Node,
                Value,
                less<*mut Node>,
                __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            >::find_const::<
                __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                    *mut Node,
                    pair<*mut Node, Value>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                >,
            >(
                (*tree).more
                    as *const MapPairZoneAllocator<
                        *mut Node,
                        Value,
                        less<*mut Node>,
                        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                    >,
                key,
            );
            if eq_tree_const_iterator::<
                *mut Node,
                Value,
                __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            >(
                it,
                MapPairZoneAllocator::<
                    *mut Node,
                    Value,
                    less<*mut Node>,
                    __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                >::end_const(
                    (*tree).more
                        as *const MapPairZoneAllocator<
                            *mut Node,
                            Value,
                            less<*mut Node>,
                            __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                        >,
                ),
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<*mut Node, Value>,
                        *mut __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
                    >,
                >::arrow(&raw const it))
                .second
            }
        } else if *key == *<PersistentMapKeyValue<*mut Node, Value>>::key(&raw const (*tree).key_value) {
            <PersistentMapKeyValue<*mut Node, Value>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Key: Copy, T: Copy> PersistentMap<Key, PersistentMap<*mut Node, T>> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool
    where
        PersistentMap<*mut Node, T>: Eq_2,
        PersistentMapIterator<Key, PersistentMap<*mut Node, T>>: Eq + Lt,
    {
        if (*this).tree == (*other).tree {
            return true;
        }
        if PersistentMap::<*mut Node, T>::ne(&raw const (*this).def_value, &raw const (*other).def_value) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <PersistentMapZipIterable<Key, PersistentMap<*mut Node, T>>>::begin::<
            __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
            ZoneMap<Key, PersistentMap<*mut Node, T>, less<Key>>,
            PersistentMap<Key, PersistentMap<*mut Node, T>>,
        >(&raw mut range);
        let end = <PersistentMapZipIterable<Key, PersistentMap<*mut Node, T>>>::end::<
            __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
            ZoneMap<Key, PersistentMap<*mut Node, T>, less<Key>>,
        >(&raw mut range);
        while <PersistentMapDoubleIterator<Key, PersistentMap<*mut Node, T>>>::ne(&raw mut begin, &raw const end) {
            let mut triple = <PersistentMapDoubleIterator<Key, PersistentMap<*mut Node, T>>>::deref_2(&raw mut begin);
            if PersistentMap::<*mut Node, T>::ne(
                get_1_2::<Key, PersistentMap<*mut Node, T>, PersistentMap<*mut Node, T>>(&raw mut triple),
                get_2_2::<Key, PersistentMap<*mut Node, T>, PersistentMap<*mut Node, T>>(&raw mut triple),
            ) {
                return false;
            }
            <PersistentMapDoubleIterator<Key, PersistentMap<*mut Node, T>>>::inc::<
                PersistentMap<Key, PersistentMap<*mut Node, T>>,
            >(&raw mut begin);
        }
        true
    }
}

impl PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn eq_field_info(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if (*this).def_value.ne((*other).def_value) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <PersistentMapZipIterable<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
            TreeNodeFieldInfo,
            ZoneMapFieldInfo,
            (),
        >(&raw mut range);
        let end = <PersistentMapZipIterable<*mut Node, CsaLoadEliminationFieldInfo>>::end::<
            TreeNodeFieldInfo,
            ZoneMapFieldInfo,
        >(&raw mut range);
        while <PersistentMapDoubleIterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(&raw mut begin, &raw const end)
        {
            let mut triple =
                <PersistentMapDoubleIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw mut begin);
            if (*get_1_2::<*mut Node, CsaLoadEliminationFieldInfo, CsaLoadEliminationFieldInfo>(&raw mut triple))
                .ne(*get_2_2::<*mut Node, CsaLoadEliminationFieldInfo, CsaLoadEliminationFieldInfo>(&raw mut triple))
            {
                return false;
            }
            <PersistentMapDoubleIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc::<()>(&raw mut begin);
        }
        true
    }
}

impl PersistentMapNodePtrHashFieldOrElementValue {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if PersistentMap::<*mut Node, FieldOrElementValue>::ne(
            &raw const (*this).def_value,
            &raw const (*other).def_value,
        ) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = PersistentMapZipIterableNodeFieldOrElementValue::begin::<
            __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
            ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
            (),
        >(&raw mut range);
        let end = PersistentMapZipIterableNodeFieldOrElementValue::end::<
            __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
            ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
        >(&raw mut range);
        while PersistentMapDoubleIteratorNodeFieldOrElementValue::ne(&raw mut begin, &raw const end) {
            let mut triple = PersistentMapDoubleIteratorNodeFieldOrElementValue::deref_2(&raw mut begin);
            if PersistentMap::<*mut Node, FieldOrElementValue>::ne(
                get_1_2::<
                    *mut Node,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                >(&raw mut triple),
                get_2_2::<
                    *mut Node,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                >(&raw mut triple),
            ) {
                return false;
            }
            PersistentMapDoubleIteratorNodeFieldOrElementValue::inc::<Self>(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMapIteratorNodeFieldOrElementValue {
        if (*this).tree.is_null() {
            return Self::end(this);
        }
        PersistentMapIteratorNodeFieldOrElementValue::begin::<Self>((*this).tree, (*this).def_value)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMapIteratorNodeFieldOrElementValue {
        PersistentMapIteratorNodeFieldOrElementValue::end((*this).def_value)
    }

    #[inline]
    pub unsafe fn zip(this: *const Self, other: *const Self) -> PersistentMapZipIterableNodeFieldOrElementValue {
        PersistentMapZipIterableNodeFieldOrElementValue { a: *this, b: *other, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: PersistentMap<*mut Node, FieldOrElementValue>) -> Self {
        Self::with_tree(std::ptr::null::<PersistentMapFocusedTreeNodeNodeFieldOrElementValue>(), zone, def_value)
    }

    #[inline]
    pub unsafe fn with_tree(
        tree: *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue,
        zone: *mut Zone,
        def_value: PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> Self {
        Self { tree, def_value, zone }
    }

    pub unsafe fn get_child(
        tree: *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue,
        level_: i32,
        bit: PersistentMapBit,
    ) -> *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue {
        if (*tree).key_hash.index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMapFocusedTreeNodeNodeFieldOrElementValue::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMapFocusedTreeNodeNodeFieldOrElementValue>()
        }
    }

    pub unsafe fn find_leftmost(
        start: *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue,
        level_: *mut i32,
        path: *mut array<*const PersistentMapFocusedTreeNodeNodeFieldOrElementValue, 32>,
    ) -> *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *array::<*const PersistentMapFocusedTreeNodeNodeFieldOrElementValue, 32>::index(
                    path,
                    *level_ as usize,
                ) = Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *array::<*const PersistentMapFocusedTreeNodeNodeFieldOrElementValue, 32>::index(
                        path,
                        *level_ as usize,
                    ) = Self::get_child(current, *level_, PersistentMapBit::Left);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    unreachable!();
                }
            }
        }
        current
    }
}

impl PersistentMap<*mut Node, FieldOrElementValue> {
    #[inline]
    pub unsafe fn eq_field_or_element_value(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if (*this).def_value.ne((*other).def_value) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <PersistentMapZipIterable<*mut Node, FieldOrElementValue>>::begin::<
            TreeNodeFieldOrElementValue,
            ZoneMapFieldOrElementValue,
            (),
        >(&raw mut range);
        let end = <PersistentMapZipIterable<*mut Node, FieldOrElementValue>>::end::<
            TreeNodeFieldOrElementValue,
            ZoneMapFieldOrElementValue,
        >(&raw mut range);
        while <PersistentMapDoubleIterator<*mut Node, FieldOrElementValue>>::ne(&raw mut begin, &raw const end) {
            let mut triple = <PersistentMapDoubleIterator<*mut Node, FieldOrElementValue>>::deref(&raw mut begin);
            if (*get_1_2::<*mut Node, FieldOrElementValue, FieldOrElementValue>(&raw mut triple)).ne(*get_2_2::<
                *mut Node,
                FieldOrElementValue,
                FieldOrElementValue,
            >(
                &raw mut triple
            )) {
                return false;
            }
            <PersistentMapDoubleIterator<*mut Node, FieldOrElementValue>>::inc::<()>(&raw mut begin);
        }
        true
    }
}

impl PersistentMap<Variable, *mut Node> {
    #[inline]
    pub unsafe fn eq_node(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if (*this).def_value != (*other).def_value {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <PersistentMapZipIterable<Variable, *mut Node>>::begin::<
            TreeNodeNodePtrVariable,
            ZoneMapNodePtrVariable,
            (),
        >(&raw mut range);
        let end = <PersistentMapZipIterable<Variable, *mut Node>>::end::<TreeNodeNodePtrVariable, ZoneMapNodePtrVariable>(
            &raw mut range,
        );
        while <PersistentMapDoubleIterator<Variable, *mut Node>>::ne(&raw mut begin, &raw const end) {
            let mut triple = <PersistentMapDoubleIterator<Variable, *mut Node>>::deref(&raw mut begin);
            if *get_1_2::<Variable, *mut Node, *mut Node>(&raw mut triple)
                != *get_2_2::<Variable, *mut Node, *mut Node>(&raw mut triple)
            {
                return false;
            }
            <PersistentMapDoubleIterator<Variable, *mut Node>>::inc::<()>(&raw mut begin);
        }
        true
    }

    pub unsafe fn modify_variable(this: *mut Self, mut key: Variable, f: PersistentMapSetClosure<Variable, *mut Node>) {
        let key_hash = <PersistentMapHashValue<Variable, *mut Node>>::new(rt::zeroed!(hash<Variable>).call(key));
        rt::local!(path, ArrayFocusedTree_3);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapNodePtrVariable = std::ptr::null_mut::<ZoneMapNodePtrVariable>();
        let old_value = Self::get_focused_value_variable(this, old, &raw const key);
        let mut new_value = *old_value;
        <PersistentMapSetClosure<Variable, *mut Node>>::call(&raw const f, &raw mut new_value);
        if !may_be_unequal::<*mut Node>::call_node(&mut rt::zeroed!(may_be_unequal<*mut Node>), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && (*<PersistentMapKeyValue<Variable, *mut Node>>::key(&raw const (*old).key_value)).eq(key))
        {
            more = Zone::make_zone::<ZoneMapNodePtrVariable>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapNodePtrVariable::assign::<()>(more, (*old).more);
            } else {
                MapNodePtrVariable::erase_k::<(), ()>(
                    more as *mut MapNodePtrVariable,
                    <PersistentMapKeyValue<Variable, *mut Node>>::key(&raw const (*old).key_value),
                );
                MapNodePtrVariable::emplace::<
                    *const Variable,
                    *const *mut Node,
                    *const Variable,
                    *const *mut Node,
                    (),
                    (),
                >(
                    more as *mut MapNodePtrVariable,
                    <PersistentMapKeyValue<Variable, *mut Node>>::key(&raw const (*old).key_value),
                    <PersistentMapKeyValue<Variable, *mut Node>>::value(&raw const (*old).key_value),
                );
            }
            MapNodePtrVariable::erase_k::<(), ()>(more as *mut MapNodePtrVariable, &raw const key);
            MapNodePtrVariable::emplace::<*mut Variable, *mut *mut Node, *mut Variable, *mut *mut Node, (), ()>(
                more as *mut MapNodePtrVariable,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTree<Variable, *mut Node>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMapFocusedTree<Variable, *mut Node>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTree<Variable, *mut Node>,
            PersistentMapFocusedTree::<Variable, *mut Node, hash<Variable>, ZoneMapNodePtrVariable> {
                key_value: <PersistentMapKeyValue<Variable, *mut Node>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTree<Variable, *mut Node>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<PersistentMapFocusedTree<Variable, *mut Node>>::path(tree, i) =
                *ArrayFocusedTree_3::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    pub unsafe fn get_focused_value_variable(
        this: *const Self,
        tree: *const PersistentMapFocusedTree<Variable, *mut Node>,
        key: *const Variable,
    ) -> *const *mut Node {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapNodePtrVariable::find_const::<(), ()>((*tree).more as *const MapNodePtrVariable, key);
            if eq_tree_const_iterator::<Variable, *mut Node, TreeNodeNodePtrVariable>(
                it,
                MapNodePtrVariable::end_const((*tree).more as *const MapNodePtrVariable),
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<TreeConstIteratorVariableValueType>::arrow(&raw const it)).second
            }
        } else if (*key).eq(*<PersistentMapKeyValue<Variable, *mut Node>>::key(&raw const (*tree).key_value)) {
            <PersistentMapKeyValue<Variable, *mut Node>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Value: Copy, Hasher: Copy> PersistentMap_2<Value, Hasher> {
    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    >
    where
        PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >: Begin_3<Value, Hasher>,
    {
        if (*this).tree.is_null() {
            return Self::end(this);
        }
        <PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        > as Begin_3<Value, Hasher>>::begin((*this).tree, (*this).def_value)
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    > {
        PersistentMapIterator::<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >::end((*this).def_value)
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: Value) -> Self {
        Self::with_tree(
            std::ptr::null::<PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>(),
            zone,
            def_value,
        )
    }

    #[inline]
    pub unsafe fn with_tree(
        tree: *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        zone: *mut Zone,
        def_value: Value,
    ) -> Self {
        Self { tree, def_value, zone, _of: std::marker::PhantomData }
    }

    pub unsafe fn set(this: *mut Self, key: i32, mut new_value: Value)
    where
        Self: Modify_2<Value, Hasher, PersistentMapSetClosure<i32, Value, Hasher>>,
    {
        <Self as Modify_2<Value, Hasher, PersistentMapSetClosure<i32, Value, Hasher>>>::modify(
            this,
            key,
            PersistentMapSetClosure::<i32, Value, Hasher> {
                new_value: &raw mut new_value,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn find_hash(
        this: *const Self,
        hash: PersistentMapHashValue<i32, Value, Hasher>,
    ) -> *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMapFocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }

    pub unsafe fn find_hash_with_path(
        this: *const Self,
        hash: PersistentMapHashValue<i32, Value, Hasher>,
        path: *mut array<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>,
        length: *mut i32,
    ) -> *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                *array::<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index(
                    path,
                    level_ as usize,
                ) = if level_ < map_length {
                    PersistentMapFocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
                };
                level_ = level_.wrapping_add(1);
            }
            *array::<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index(
                path,
                level_ as usize,
            ) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMapFocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *array::<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index(
                    path,
                    level_ as usize,
                ) = PersistentMapFocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path_const(tree, level_);
                level_ += 1;
            }
        }
        *length = level_;
        tree
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        key: *const i32,
    ) -> *const Value
    where
        __tree_2<
            __value_type<i32, Value>,
            __map_value_compare<i32, pair<i32, Value>, less<i32>>,
            ZoneAllocator<pair<i32, Value>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>,
        >: FindEqual<i32, (), ()>,
    {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapPairZoneAllocator::<
                i32,
                Value,
                less<i32>,
                __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            >::find_const::<(), ()>(
                (*tree).more
                    as *const MapPairZoneAllocator<
                        i32,
                        Value,
                        less<i32>,
                        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
                    >,
                key,
            );
            if eq_tree_const_iterator::<i32, Value, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>(it, MapPairZoneAllocator::<i32, Value, less<i32>, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>::end_const((*tree).more as *const MapPairZoneAllocator<i32, Value, less<i32>, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>)) { &raw const (*this).def_value } else { &raw const (*__map_const_iterator::<__tree_const_iterator<__value_type<i32, Value>, *mut __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>>::arrow(&raw const it)).second }
        } else if *key == *PersistentMapKeyValue::<i32, Value, Hasher>::key(&raw const (*tree).key_value) {
            PersistentMapKeyValue::<i32, Value, Hasher>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }

    pub unsafe fn get_child(
        tree: *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        level_: i32,
        bit: PersistentMapBit,
    ) -> *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        if (*tree).key_hash.index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMapFocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
        }
    }

    pub unsafe fn find_leftmost(
        start: *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        level_: *mut i32,
        path: *mut array<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>,
    ) -> *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *array::<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index(
                    path,
                    *level_ as usize,
                ) = Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *array::<*const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index(
                        path,
                        *level_ as usize,
                    ) = Self::get_child(current, *level_, PersistentMapBit::Left);
                    current = right_child;
                    *level_ = (*level_).wrapping_add(1);
                } else {
                    unreachable!();
                }
            }
        }
        current
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapSetClosure<Key, Value, Hasher = hash<Key>> {
    pub new_value: *mut Value,
    pub _of: std::marker::PhantomData<(Key, Hasher)>,
}

#[cfg(feature = "unittests")]
pub type PersistentMapKeyValueBadHash = PersistentMapKeyValue<i32, u32, bad_hash>;

pub type PersistentMapKeyValueI32 = PersistentMapKeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapKeyValueNodePtrPairHashBranchCondition =
    PersistentMapKeyValue<pair<*mut Node, usize>, BranchCondition>;

pub type PersistentMapKeyValueNodePtrPairHashNodeWithType = PersistentMapKeyValue<pair<*mut Node, usize>, NodeWithType>;

pub type PersistentMapKeyValueU32 = PersistentMapKeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapKeyValueNodePtrHashFieldInfo =
    PersistentMapKeyValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapKeyValueNodePtrHashFieldOrElementValue =
    PersistentMapKeyValue<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>;

pub trait Eq_2: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

impl Eq_2 for PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::eq_field_info(this, other)
    }
}

impl Eq_2 for PersistentMap<*mut Node, FieldOrElementValue> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        PersistentMap::<*mut Node, FieldOrElementValue>::eq_field_or_element_value(this, other)
    }
}

impl Eq_2 for PersistentMap<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        PersistentMap::<Variable, *mut Node>::eq_node(this, other)
    }
}

pub trait Begin_2<Key, Value, Hasher, T, U, V>: Sized {
    unsafe fn begin(this: *const Self) -> PersistentMapIterator<Key, Value, Hasher, T, U>;
}

impl<Value: Copy, Hasher: Copy>
    Begin_2<i32, Value, Hasher, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>, ZoneMapLess<i32, Value>, ()>
    for PersistentMap_2<Value, Hasher>
where
    PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    >: Begin_3<Value, Hasher>,
{
    #[inline(always)]
    unsafe fn begin(
        this: *const Self,
    ) -> PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    > {
        PersistentMap_2::<Value, Hasher>::begin(this)
    }
}

impl<Key: Copy, Value: Copy, T: Copy>
    Begin_2<
        Key,
        Value,
        hash<Key>,
        __tree_node<__value_type<Key, Value>, pair<Key, Value>>,
        ZoneMap<Key, Value, less<Key>>,
        T,
    > for PersistentMap<Key, Value>
where
    PersistentMapIterator<Key, Value>: Begin<Key, Value, ZoneMap<Key, Value, less<Key>>, T>,
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> PersistentMapIterator<Key, Value> {
        PersistentMap::<Key, Value>::begin::<T>(this)
    }
}

impl
    Begin_2<
        *mut Node,
        PersistentMap<*mut Node, FieldOrElementValue>,
        hash<*mut Node>,
        __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
        ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
        (),
    > for PersistentMapNodePtrHashFieldOrElementValue
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> PersistentMapIteratorNodeFieldOrElementValue {
        PersistentMapNodePtrHashFieldOrElementValue::begin(this)
    }
}

pub trait End<Key, Value, Hasher, T, U>: Sized {
    unsafe fn end(this: *const Self) -> PersistentMapIterator<Key, Value, Hasher, T, U>;
}

impl<Value: Copy, Hasher: Copy>
    End<i32, Value, Hasher, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>, ZoneMapLess<i32, Value>>
    for PersistentMap_2<Value, Hasher>
{
    #[inline(always)]
    unsafe fn end(
        this: *const Self,
    ) -> PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    > {
        PersistentMap_2::<Value, Hasher>::end(this)
    }
}

impl<Key: Copy, Value: Copy>
    End<Key, Value, hash<Key>, __tree_node<__value_type<Key, Value>, pair<Key, Value>>, ZoneMap<Key, Value, less<Key>>>
    for PersistentMap<Key, Value>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> PersistentMapIterator<Key, Value> { PersistentMap::<Key, Value>::end(this) }
}

impl
    End<
        *mut Node,
        PersistentMap<*mut Node, FieldOrElementValue>,
        hash<*mut Node>,
        __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
        ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
    > for PersistentMapNodePtrHashFieldOrElementValue
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> PersistentMapIteratorNodeFieldOrElementValue {
        PersistentMapNodePtrHashFieldOrElementValue::end(this)
    }
}

#[cfg(feature = "unittests")]
pub type PersistentMapZipIterableBadHash = PersistentMapZipIterable<i32, u32, bad_hash, PersistentMap_2<u32, bad_hash>>;

pub type PersistentMapZipIterableI32 = PersistentMapZipIterable<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapZipIterableU32 =
    PersistentMapZipIterable<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapZipIterableNodeFieldInfo =
    PersistentMapZipIterable<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapZipIterableNodeFieldOrElementValue = PersistentMapZipIterable<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    PersistentMapNodePtrHashFieldOrElementValue,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_2<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type MayBeUnequalFieldInfo = may_be_unequal_2<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type MayBeUnequalFieldOrElementValue = may_be_unequal_2<PersistentMap<*mut Node, FieldOrElementValue>>;

impl<T: Copy> may_be_unequal_2<PersistentMap<*mut Node, T>> {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        a: *const PersistentMap<*mut Node, T>,
        b: *const PersistentMap<*mut Node, T>,
    ) -> bool {
        (*a).tree != (*b).tree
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
/// {PersistentMap.tree} always references the root, while a pointer from a
/// focused node of another {FocusedTree} always references to one tree level
/// lower than before.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapFocusedTree<Key, Value, Hasher = hash<Key>, T = ZoneMap<Key, Value, less<Key>>> {
    pub key_value: PersistentMapKeyValue<Key, Value, Hasher>,
    /// The depth of the focused path, that is, the number of pointers stored in
    /// this structure.
    pub length: i8,
    pub key_hash: PersistentMapHashValue<Key, Value, Hasher>,
    /// Out-of-line storage for hash collisions.
    pub more: *const T,
    /// {path_array} has to be the last member: To store an array inline, we
    /// over-allocate memory for this structure and access memory beyond
    /// {path_array}. This corresponds to a flexible array member as defined in
    /// C99.
    pub path_array: [*const PersistentMapFocusedTree<Key, Value, Hasher, T>; 1],
    pub _of: std::marker::PhantomData<Hasher>,
}

pub type PersistentMapFocusedTreeI32 = PersistentMapFocusedTree<i32, i32, hash<i32>, ZoneMapLess<i32, i32>>;

#[cfg(feature = "unittests")]
pub type PersistentMapFocusedTreeU32 = PersistentMapFocusedTree<i32, u32, bad_hash, ZoneMapLess<i32, u32>>;

pub type PersistentMapFocusedTreeNodeI32 = PersistentMapFocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapFocusedTreeBranchCondition = PersistentMapFocusedTree<pair<*mut Node, usize>, BranchCondition>;

pub type PersistentMapFocusedTreeNodeWithType = PersistentMapFocusedTree<pair<*mut Node, usize>, NodeWithType>;

pub type PersistentMapFocusedTreeNodeU32 =
    PersistentMapFocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapFocusedTreeNodeNodeFieldInfo =
    PersistentMapFocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapFocusedTreeNodeNodeFieldOrElementValue = PersistentMapFocusedTree<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy> PersistentMapFocusedTree<Key, Value, Hasher, T> {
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
pub struct PersistentMapHashValue<Key, Value, Hasher = hash<Key>> {
    pub bits: u32,
    pub _of: std::marker::PhantomData<(Key, Value, Hasher)>,
}

#[cfg(feature = "unittests")]
pub type PersistentMapHashValueBadHash = PersistentMapHashValue<i32, u32, bad_hash>;

pub type PersistentMapHashValueI32 = PersistentMapHashValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapHashValueNodePtrPairHashBranchCondition =
    PersistentMapHashValue<pair<*mut Node, usize>, BranchCondition>;

pub type PersistentMapHashValueNodePtrPairHashNodeWithType =
    PersistentMapHashValue<pair<*mut Node, usize>, NodeWithType>;

pub type PersistentMapHashValueU32 = PersistentMapHashValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapHashValueNodePtrHashFieldInfo =
    PersistentMapHashValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapHashValueNodePtrHashFieldOrElementValue =
    PersistentMapHashValue<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>;

impl<Key: Copy, Value: Copy, Hasher: Copy> PersistentMapHashValue<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits: hash as u32, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn index(self, pos: i32) -> PersistentMapBit {
        if (self.bits & 1u32.wrapping_shl(HASH_BITS.wrapping_sub(pos as usize).wrapping_sub(1) as u32)) != 0 {
            PersistentMapBit::Right
        } else {
            PersistentMapBit::Left
        }
    }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.bits < other.bits }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.bits == other.bits }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.bits != other.bits }

    #[inline]
    pub unsafe fn bitxor(self, other: Self) -> Self { Self::new((self.bits ^ other.bits) as usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapIterator<
    Key,
    Value,
    Hasher = hash<Key>,
    T = __tree_node<__value_type<Key, Value>, pair<Key, Value>>,
    U = ZoneMap<Key, Value, less<Key>>,
> {
    pub level_: i32,
    pub more_iter: __map_const_iterator<__tree_const_iterator<__value_type<Key, Value>, *mut T>>,
    pub current: *const PersistentMapFocusedTree<Key, Value, Hasher, U>,
    pub path: array<*const PersistentMapFocusedTree<Key, Value, Hasher, U>, 32>,
    pub def_value: Value,
    pub _of: std::marker::PhantomData<(Hasher, T)>,
}

pub type PersistentMapIteratorI32I32 =
    PersistentMapIterator<i32, i32, hash<i32>, TreeNodeI32I32, ZoneMapLess<i32, i32>>;

impl<Value: Copy, Hasher: Copy>
    PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    >
{
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).level_ = (*p1).level_;
        (*this).more_iter = (*p1).more_iter;
        (*this).current = (*p1).current;
        (*this).path = (*p1).path;
        (*this).def_value = (*p1).def_value;
        this
    }
}

#[cfg(feature = "unittests")]
pub type PersistentMapIteratorBadHash =
    PersistentMapIterator<i32, u32, bad_hash, TreeNodeU32I32, ZoneMapLess<i32, u32>>;

pub type PersistentMapIteratorI32Node = PersistentMapIterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapIteratorU32 = PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapIteratorNodeFieldInfo =
    PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapIteratorNodeFieldOrElementValue = PersistentMapIterator<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
    ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapIterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> pair<Key, Value>
    where
        T: GetValue<pair<Key, Value>>,
    {
        if !(*(*this).current).more.is_null() {
            pair::<Key, Value>::from_pair_2(*__map_const_iterator::<
                __tree_const_iterator<__value_type<Key, Value>, *mut T>,
            >::deref(&raw const (*this).more_iter))
        } else {
            (*(*this).current).key_value.base
        }
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool
    where
        Self: Eq,
    {
        !<Self as Eq>::eq(this, other)
    }

    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current.is_null() }

    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const Value { &raw const (*this).def_value }

    #[inline]
    pub unsafe fn end(def_value: Value) -> Self {
        rt::local!(v = Self::construct(def_value));
        *v
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, def_value: Value) {
        (*this).level_ = 0;
        (*this).more_iter = __map_const_iterator::<__tree_const_iterator<__value_type<Key, Value>, *mut T>>::new();
        (*this).current = std::ptr::null::<PersistentMapFocusedTree<Key, Value, Hasher, U>>();
        (*this).def_value = def_value;
    }
}

impl<Key: Copy, Value: Copy, T: Copy>
    PersistentMapIterator<Key, Value, hash<Key>, __tree_node<__value_type<Key, Value>, pair<Key, Value>>, T>
{
    #[inline]
    pub unsafe fn deref(this: *const Self) -> pair<Key, Value> {
        if !(*(*this).current).more.is_null() {
            pair::<Key, Value>::from_pair_3(__map_const_iterator::<
                __tree_const_iterator<
                    __value_type<Key, Value>,
                    *mut __tree_node<__value_type<Key, Value>, pair<Key, Value>>,
                >,
            >::deref(&raw const (*this).more_iter))
        } else {
            (*(*this).current).key_value.base
        }
    }
}

impl<Key: Copy, T: Copy, U: Copy>
    PersistentMapIterator<
        Key,
        PersistentMap<*mut Node, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
        U,
    >
{
    #[inline]
    pub unsafe fn inc<V: Copy>(this: *mut Self) -> *mut Self
    where
        V: FindLeftmost<Key, PersistentMap<*mut Node, T>, U>,
        PersistentMap<*mut Node, T>: Eq_2,
    {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                __map_const_iterator::<
                    __tree_const_iterator<
                        __value_type<Key, PersistentMap<*mut Node, T>>,
                        *mut __tree_node<
                            __value_type<Key, PersistentMap<*mut Node, T>>,
                            pair<Key, PersistentMap<*mut Node, T>>,
                        >,
                    >,
                >::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<
                    Key,
                    PersistentMap<*mut Node, T>,
                    __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
                >(
                    (*this).more_iter,
                    MapPairZoneAllocator::<
                        Key,
                        PersistentMap<*mut Node, T>,
                        less<Key>,
                        __tree_node<
                            __value_type<Key, PersistentMap<*mut Node, T>>,
                            pair<Key, PersistentMap<*mut Node, T>>,
                        >,
                    >::end_const(
                        (*(*this).current).more
                            as *const MapPairZoneAllocator<
                                Key,
                                PersistentMap<*mut Node, T>,
                                less<Key>,
                                __tree_node<
                                    __value_type<Key, PersistentMap<*mut Node, T>>,
                                    pair<Key, PersistentMap<*mut Node, T>>,
                                >,
                            >,
                    ),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right) || (*array::<*const PersistentMapFocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>, 32>::index(&raw mut (*this).path, (*this).level_ as usize)).is_null() {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *array::<
                *const PersistentMapFocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>,
                32,
            >::index(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = <V as FindLeftmost<Key, PersistentMap<*mut Node, T>, U>>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter = MapPairZoneAllocator::<
                    Key,
                    PersistentMap<*mut Node, T>,
                    less<Key>,
                    __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
                >::begin_const(
                    (*(*this).current).more
                        as *const MapPairZoneAllocator<
                            Key,
                            PersistentMap<*mut Node, T>,
                            less<Key>,
                            __tree_node<
                                __value_type<Key, PersistentMap<*mut Node, T>>,
                                pair<Key, PersistentMap<*mut Node, T>>,
                            >,
                        >,
                );
            }
            if PersistentMap::<*mut Node, T>::ne(&Self::deref(this).second, Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin<V: Copy>(
        tree: *const PersistentMapFocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>,
        def_value: PersistentMap<*mut Node, T>,
    ) -> Self
    where
        V: FindLeftmost<Key, PersistentMap<*mut Node, T>, U>,
        PersistentMap<*mut Node, T>: Eq_2,
    {
        rt::local!(i = Self::construct(def_value));
        (*i).current = <V as FindLeftmost<Key, PersistentMap<*mut Node, T>, U>>::find_leftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path,
        );
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapPairZoneAllocator::<
                Key,
                PersistentMap<*mut Node, T>,
                less<Key>,
                __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
            >::begin_const(
                (*(*i).current).more
                    as *const MapPairZoneAllocator<
                        Key,
                        PersistentMap<*mut Node, T>,
                        less<Key>,
                        __tree_node<
                            __value_type<Key, PersistentMap<*mut Node, T>>,
                            pair<Key, PersistentMap<*mut Node, T>>,
                        >,
                    >,
            );
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !PersistentMap::<*mut Node, T>::ne(&Self::deref(i).second, &raw const def_value) {
            Self::inc::<V>(i);
        }
        *i
    }
}

impl PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn inc_field_info(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo>::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<*mut Node, CsaLoadEliminationFieldInfo, TreeNodeFieldInfo>(
                    (*this).more_iter,
                    MapFieldInfo::end_const((*(*this).current).more as *const MapFieldInfo),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right)
                || (*ArrayFocusedTree::index(&raw mut (*this).path, (*this).level_ as usize)).is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *ArrayFocusedTree::index(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter = MapFieldInfo::begin_const((*(*this).current).more as *const MapFieldInfo);
            }
            if Self::deref(this).second.ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin_field_info(
        tree: *const PersistentMapFocusedTree<*mut Node, CsaLoadEliminationFieldInfo>,
        def_value: CsaLoadEliminationFieldInfo,
    ) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::find_leftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path,
        );
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapFieldInfo::begin_const((*(*i).current).more as *const MapFieldInfo);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::deref(i).second.ne(def_value) {
            Self::inc_field_info(i);
        }
        *i
    }
}

impl PersistentMapIterator<*mut Node, FieldOrElementValue> {
    #[inline]
    pub unsafe fn inc_field_or_element_value(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldOrElementValue>::inc(
                    &raw mut (*this).more_iter,
                );
                if ne_tree_const_iterator::<*mut Node, FieldOrElementValue, TreeNodeFieldOrElementValue>(
                    (*this).more_iter,
                    MapFieldOrElementValue::end_const((*(*this).current).more as *const MapFieldOrElementValue),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right)
                || (*ArrayFocusedTree_2::index(&raw mut (*this).path, (*this).level_ as usize)).is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *ArrayFocusedTree_2::index(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap::<*mut Node, FieldOrElementValue>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter =
                    MapFieldOrElementValue::begin_const((*(*this).current).more as *const MapFieldOrElementValue);
            }
            if Self::deref_2(this).second.ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin_field_or_element_value(
        tree: *const PersistentMapFocusedTree<*mut Node, FieldOrElementValue>,
        def_value: FieldOrElementValue,
    ) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = PersistentMap::<*mut Node, FieldOrElementValue>::find_leftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path,
        );
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapFieldOrElementValue::begin_const((*(*i).current).more as *const MapFieldOrElementValue);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::deref_2(i).second.ne(def_value) {
            Self::inc_field_or_element_value(i);
        }
        *i
    }
}

impl PersistentMapIterator<Variable, *mut Node> {
    #[inline]
    pub unsafe fn inc_node(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                __map_const_iterator::<TreeConstIteratorVariableValueType>::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<Variable, *mut Node, TreeNodeNodePtrVariable>(
                    (*this).more_iter,
                    MapNodePtrVariable::end_const((*(*this).current).more as *const MapNodePtrVariable),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                *this = Self::end((*this).def_value);
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right)
                || (*ArrayFocusedTree_3::index(&raw mut (*this).path, (*this).level_ as usize)).is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *ArrayFocusedTree_3::index(&raw mut (*this).path, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap::<Variable, *mut Node>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter =
                    MapNodePtrVariable::begin_const((*(*this).current).more as *const MapNodePtrVariable);
            }
            if Self::deref_2(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn eq_variable(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current).key_hash.ne((*(*other).current).key_hash) {
            false
        } else {
            Self::deref_2(this).first.eq(Self::deref_2(other).first)
        }
    }

    #[inline]
    pub unsafe fn lt_variable(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current).key_hash.eq((*(*other).current).key_hash) {
            Self::deref_2(this).first.lt(Self::deref_2(other).first)
        } else {
            (*(*this).current).key_hash.lt((*(*other).current).key_hash)
        }
    }

    #[inline]
    pub unsafe fn begin_node(tree: *const PersistentMapFocusedTree<Variable, *mut Node>, def_value: *mut Node) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current =
            PersistentMap::<Variable, *mut Node>::find_leftmost(tree, &raw mut (*i).level_, &raw mut (*i).path);
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapNodePtrVariable::begin_const((*(*i).current).more as *const MapNodePtrVariable);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::deref_2(i).second == def_value {
            Self::inc_node(i);
        }
        *i
    }
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapIterator<i32, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn eq_persistent_map_iterator(this: *const Self, other: *const Self) -> bool
    where
        Self: Deref<i32, Value>,
    {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current).key_hash.ne((*(*other).current).key_hash) {
            false
        } else {
            <Self as Deref<i32, Value>>::deref(this).first == <Self as Deref<i32, Value>>::deref(other).first
        }
    }

    #[inline]
    pub unsafe fn lt_persistent_map_iterator(this: *const Self, other: *const Self) -> bool
    where
        Self: Deref<i32, Value>,
    {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current).key_hash.eq((*(*other).current).key_hash) {
            <Self as Deref<i32, Value>>::deref(this).first < <Self as Deref<i32, Value>>::deref(other).first
        } else {
            (*(*this).current).key_hash.lt((*(*other).current).key_hash)
        }
    }
}

impl PersistentMapIteratorU32 {
    #[inline]
    pub unsafe fn eq_u32(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current).key_hash.ne((*(*other).current).key_hash) {
            false
        } else {
            Self::deref(this).first == Self::deref(other).first
        }
    }

    #[inline]
    pub unsafe fn lt_u32(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current).key_hash.eq((*(*other).current).key_hash) {
            Self::deref(this).first < Self::deref(other).first
        } else {
            (*(*this).current).key_hash.lt((*(*other).current).key_hash)
        }
    }
}

impl<Value: Copy, T: Copy>
    PersistentMapIterator<
        *mut Node,
        Value,
        hash<*mut Node>,
        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        T,
    >
{
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool
    where
        Self: Deref<*mut Node, Value>,
    {
        if Self::is_end(this) {
            return Self::is_end(other);
        }
        if Self::is_end(other) {
            return false;
        }
        if (*(*this).current).key_hash.ne((*(*other).current).key_hash) {
            false
        } else {
            <Self as Deref<*mut Node, Value>>::deref(this).first
                == <Self as Deref<*mut Node, Value>>::deref(other).first
        }
    }

    #[inline]
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool
    where
        Self: Deref<*mut Node, Value>,
    {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current).key_hash.eq((*(*other).current).key_hash) {
            <Self as Deref<*mut Node, Value>>::deref(this).first < <Self as Deref<*mut Node, Value>>::deref(other).first
        } else {
            (*(*this).current).key_hash.lt((*(*other).current).key_hash)
        }
    }
}

pub trait Deref<Key, Value>: Sized {
    unsafe fn deref(this: *const Self) -> pair<Key, Value>;
}

impl Deref<i32, i32> for PersistentMapIteratorI32I32 {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> pair<i32, i32> { PersistentMapIteratorI32I32::deref_2(this) }
}

#[cfg(feature = "unittests")]
impl Deref<i32, u32> for PersistentMapIteratorBadHash {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> pair<i32, u32> { PersistentMapIteratorBadHash::deref_2(this) }
}

impl Deref<*mut Node, FieldOrElementValue> for PersistentMapIterator<*mut Node, FieldOrElementValue> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> pair<*mut Node, FieldOrElementValue> {
        <PersistentMapIterator<*mut Node, FieldOrElementValue>>::deref_2(this)
    }
}

impl Deref<Variable, *mut Node> for PersistentMapIterator<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> pair<Variable, *mut Node> {
        <PersistentMapIterator<Variable, *mut Node>>::deref_2(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Deref<T, PersistentMap<*mut Node, U>>
    for PersistentMapIterator<
        T,
        PersistentMap<*mut Node, U>,
        hash<T>,
        __tree_node<__value_type<T, PersistentMap<*mut Node, U>>, pair<T, PersistentMap<*mut Node, U>>>,
        V,
    >
{
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> pair<T, PersistentMap<*mut Node, U>> {
        PersistentMapIterator::<
            T,
            PersistentMap<*mut Node, U>,
            hash<T>,
            __tree_node<__value_type<T, PersistentMap<*mut Node, U>>, pair<T, PersistentMap<*mut Node, U>>>,
            V,
        >::deref(this)
    }
}

impl Deref<*mut Node, CsaLoadEliminationFieldInfo> for PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> pair<*mut Node, CsaLoadEliminationFieldInfo> {
        <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(this)
    }
}

pub trait Inc<T>: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

#[cfg(feature = "unittests")]
impl Inc<()> for PersistentMapIteratorBadHash {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { PersistentMapIteratorBadHash::inc_u32(this) }
}

impl<Key: Copy, T: Copy, U: Copy, V: Copy> Inc<V>
    for PersistentMapIterator<
        Key,
        PersistentMap<*mut Node, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
        U,
    >
where
    V: FindLeftmost<Key, PersistentMap<*mut Node, T>, U>,
    PersistentMap<*mut Node, T>: Eq_2,
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        PersistentMapIterator::<
            Key,
            PersistentMap<*mut Node, T>,
            hash<Key>,
            __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
            U,
        >::inc::<V>(this)
    }
}

impl Inc<()> for PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc_field_info(this)
    }
}

impl Inc<()> for PersistentMapIterator<*mut Node, FieldOrElementValue> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        <PersistentMapIterator<*mut Node, FieldOrElementValue>>::inc_field_or_element_value(this)
    }
}

impl Inc<()> for PersistentMapIterator<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { <PersistentMapIterator<Variable, *mut Node>>::inc_node(this) }
}

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> Eq for PersistentMapIterator<i32, Value, Hasher, T, U>
where
    Self: Deref<i32, Value>,
{
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        PersistentMapIterator::<i32, Value, Hasher, T, U>::eq_persistent_map_iterator(this, other)
    }
}

impl Eq for PersistentMapIteratorU32 {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { PersistentMapIteratorU32::eq_u32(this, other) }
}

impl<Value: Copy, T: Copy> Eq
    for PersistentMapIterator<
        *mut Node,
        Value,
        hash<*mut Node>,
        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        T,
    >
where
    Self: Deref<*mut Node, Value>,
{
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        PersistentMapIterator::<
            *mut Node,
            Value,
            hash<*mut Node>,
            __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >::eq(this, other)
    }
}

impl Eq for PersistentMapIterator<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        <PersistentMapIterator<Variable, *mut Node>>::eq_variable(this, other)
    }
}

pub trait Lt: Sized {
    unsafe fn lt(this: *const Self, other: *const Self) -> bool;
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> Lt for PersistentMapIterator<i32, Value, Hasher, T, U>
where
    Self: Deref<i32, Value>,
{
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        PersistentMapIterator::<i32, Value, Hasher, T, U>::lt_persistent_map_iterator(this, other)
    }
}

impl Lt for PersistentMapIteratorU32 {
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool { PersistentMapIteratorU32::lt_u32(this, other) }
}

impl<Value: Copy, T: Copy> Lt
    for PersistentMapIterator<
        *mut Node,
        Value,
        hash<*mut Node>,
        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        T,
    >
where
    Self: Deref<*mut Node, Value>,
{
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        PersistentMapIterator::<
            *mut Node,
            Value,
            hash<*mut Node>,
            __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
            T,
        >::lt(this, other)
    }
}

impl Lt for PersistentMapIterator<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        <PersistentMapIterator<Variable, *mut Node>>::lt_variable(this, other)
    }
}

pub trait Begin_3<Value, Hasher>: Sized {
    unsafe fn begin(
        tree: *const PersistentMapFocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        def_value: Value,
    ) -> Self;
}

pub trait Begin<Key, Value, T, U>: Sized {
    unsafe fn begin(tree: *const PersistentMapFocusedTree<Key, Value, hash<Key>, T>, def_value: Value) -> Self;
}

#[cfg(feature = "unittests")]
impl Begin_3<i32, hash<i32>> for PersistentMapIteratorI32I32 {
    #[inline(always)]
    unsafe fn begin(tree: *const PersistentMapFocusedTreeI32, def_value: i32) -> Self {
        PersistentMapIteratorI32I32::begin_i32(tree, def_value)
    }
}

#[cfg(feature = "unittests")]
impl Begin_3<u32, bad_hash> for PersistentMapIteratorBadHash {
    #[inline(always)]
    unsafe fn begin(tree: *const PersistentMapFocusedTreeU32, def_value: u32) -> Self {
        PersistentMapIteratorBadHash::begin_u32(tree, def_value)
    }
}

impl<Key: Copy, T: Copy, U: Copy, V: Copy> Begin<Key, PersistentMap<*mut Node, T>, U, V>
    for PersistentMapIterator<
        Key,
        PersistentMap<*mut Node, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
        U,
    >
where
    V: FindLeftmost<Key, PersistentMap<*mut Node, T>, U>,
    PersistentMap<*mut Node, T>: Eq_2,
{
    #[inline(always)]
    unsafe fn begin(
        tree: *const PersistentMapFocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>,
        def_value: PersistentMap<*mut Node, T>,
    ) -> Self {
        PersistentMapIterator::<
            Key,
            PersistentMap<*mut Node, T>,
            hash<Key>,
            __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
            U,
        >::begin::<V>(tree, def_value)
    }
}

impl Begin<*mut Node, CsaLoadEliminationFieldInfo, ZoneMapFieldInfo, ()>
    for PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>
{
    #[inline(always)]
    unsafe fn begin(
        tree: *const PersistentMapFocusedTree<*mut Node, CsaLoadEliminationFieldInfo>,
        def_value: CsaLoadEliminationFieldInfo,
    ) -> Self {
        <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::begin_field_info(tree, def_value)
    }
}

impl Begin<*mut Node, FieldOrElementValue, ZoneMapFieldOrElementValue, ()>
    for PersistentMapIterator<*mut Node, FieldOrElementValue>
{
    #[inline(always)]
    unsafe fn begin(
        tree: *const PersistentMapFocusedTree<*mut Node, FieldOrElementValue>,
        def_value: FieldOrElementValue,
    ) -> Self {
        <PersistentMapIterator<*mut Node, FieldOrElementValue>>::begin_field_or_element_value(tree, def_value)
    }
}

impl Begin<Variable, *mut Node, ZoneMapNodePtrVariable, ()> for PersistentMapIterator<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn begin(tree: *const PersistentMapFocusedTree<Variable, *mut Node>, def_value: *mut Node) -> Self {
        <PersistentMapIterator<Variable, *mut Node>>::begin_node(tree, def_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapDoubleIterator<
    Key,
    Value,
    Hasher = hash<Key>,
    T = __tree_node<__value_type<Key, Value>, pair<Key, Value>>,
    U = ZoneMap<Key, Value, less<Key>>,
> {
    pub first: PersistentMapIterator<Key, Value, Hasher, T, U>,
    pub second: PersistentMapIterator<Key, Value, Hasher, T, U>,
    pub first_current: bool,
    pub second_current: bool,
    pub _of: std::marker::PhantomData<(Hasher, T)>,
}

#[cfg(feature = "unittests")]
pub type PersistentMapDoubleIteratorBadHash =
    PersistentMapDoubleIterator<i32, u32, bad_hash, TreeNodeU32I32, ZoneMapLess<i32, u32>>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapDoubleIterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first = (*p1).first;
        (*this).second = (*p1).second;
        (*this).first_current = (*p1).first_current;
        (*this).second_current = (*p1).second_current;
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> tuple_3<Key, Value, Value>
    where
        PersistentMapIterator<Key, Value, Hasher, T, U>: Deref<Key, Value>,
    {
        if (*this).first_current {
            let pair =
                <PersistentMapIterator<Key, Value, Hasher, T, U> as Deref<Key, Value>>::deref(&raw const (*this).first);
            make_tuple_12::<Key, Value, Value>(
                pair.first,
                pair.second,
                if (*this).second_current {
                    <PersistentMapIterator<Key, Value, Hasher, T, U> as Deref<Key, Value>>::deref(
                        &raw const (*this).second,
                    )
                    .second
                } else {
                    *PersistentMapIterator::<Key, Value, Hasher, T, U>::def_value(&raw mut (*this).second)
                },
            )
        } else {
            let pair = <PersistentMapIterator<Key, Value, Hasher, T, U> as Deref<Key, Value>>::deref(
                &raw const (*this).second,
            );
            make_tuple_12::<Key, Value, Value>(
                pair.first,
                *PersistentMapIterator::<Key, Value, Hasher, T, U>::def_value(&raw mut (*this).first),
                pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn inc<V: Copy>(this: *mut Self) -> *mut Self
    where
        PersistentMapIterator<Key, Value, Hasher, T, U>: Inc<V> + Eq + Lt,
    {
        if (*this).first_current {
            <PersistentMapIterator<Key, Value, Hasher, T, U> as Inc<V>>::inc(&raw mut (*this).first);
        }
        if (*this).second_current {
            <PersistentMapIterator<Key, Value, Hasher, T, U> as Inc<V>>::inc(&raw mut (*this).second);
        }
        {
            rt::local!(t = Self::construct((*this).first, (*this).second));
            Self::assign_move(this, t)
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        first: PersistentMapIterator<Key, Value, Hasher, T, U>,
        second: PersistentMapIterator<Key, Value, Hasher, T, U>,
    ) where
        PersistentMapIterator<Key, Value, Hasher, T, U>: Eq + Lt,
    {
        (*this).first = first;
        (*this).second = second;
        if <PersistentMapIterator<Key, Value, Hasher, T, U> as Eq>::eq(
            &raw const (*this).first,
            &raw const (*this).second,
        ) {
            (*this).second_current = true;
            (*this).first_current = true;
        } else if <PersistentMapIterator<Key, Value, Hasher, T, U> as Lt>::lt(
            &raw const (*this).first,
            &raw const (*this).second,
        ) {
            (*this).first_current = true;
            (*this).second_current = false;
        } else {
            (*this).first_current = false;
            (*this).second_current = true;
        }
    }

    #[inline]
    pub unsafe fn ne(this: *mut Self, other: *const Self) -> bool
    where
        PersistentMapIterator<Key, Value, Hasher, T, U>: Eq,
    {
        PersistentMapIterator::<Key, Value, Hasher, T, U>::ne(&raw const (*this).first, &raw const (*other).first)
            || PersistentMapIterator::<Key, Value, Hasher, T, U>::ne(
                &raw const (*this).second,
                &raw const (*other).second,
            )
    }
}

pub type PersistentMapDoubleIteratorI32 =
    PersistentMapDoubleIterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapDoubleIteratorU32 =
    PersistentMapDoubleIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapDoubleIteratorNodeFieldInfo =
    PersistentMapDoubleIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapDoubleIteratorNodeFieldOrElementValue = PersistentMapDoubleIterator<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
    ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
>;

impl<Key: Copy, T: Copy, U: Copy>
    PersistentMapDoubleIterator<
        Key,
        PersistentMap<*mut Node, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
        U,
    >
{
    #[inline]
    pub unsafe fn deref_2(this: *mut Self) -> tuple_3<Key, PersistentMap<*mut Node, T>, PersistentMap<*mut Node, T>> {
        if (*this).first_current {
            let mut pair = PersistentMapIterator::<
                Key,
                PersistentMap<*mut Node, T>,
                hash<Key>,
                __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
                U,
            >::deref(&raw const (*this).first);
            make_tuple_node_ptr_persistent_map_ref::<Key, T>(
                pair.first,
                &raw mut pair.second,
                &if (*this).second_current {
                    PersistentMapIterator::<
                        Key,
                        PersistentMap<*mut Node, T>,
                        hash<Key>,
                        __tree_node<
                            __value_type<Key, PersistentMap<*mut Node, T>>,
                            pair<Key, PersistentMap<*mut Node, T>>,
                        >,
                        U,
                    >::deref(&raw const (*this).second)
                    .second
                } else {
                    *PersistentMapIterator::<
                        Key,
                        PersistentMap<*mut Node, T>,
                        hash<Key>,
                        __tree_node<
                            __value_type<Key, PersistentMap<*mut Node, T>>,
                            pair<Key, PersistentMap<*mut Node, T>>,
                        >,
                        U,
                    >::def_value(&raw mut (*this).second)
                },
            )
        } else {
            let mut pair = PersistentMapIterator::<
                Key,
                PersistentMap<*mut Node, T>,
                hash<Key>,
                __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
                U,
            >::deref(&raw const (*this).second);
            make_tuple_node_ptr_persistent_map::<Key, T>(
                pair.first,
                PersistentMapIterator::<
                    Key,
                    PersistentMap<*mut Node, T>,
                    hash<Key>,
                    __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
                    U,
                >::def_value(&raw mut (*this).first),
                &raw mut pair.second,
            )
        }
    }
}

impl PersistentMapNodePtrHashFieldInfo {
    pub unsafe fn set_node(
        this: *mut Self,
        key: *mut Node,
        mut new_value: PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) {
        Self::modify_node_node(
            this,
            key,
            PersistentMapSetClosureNodePtrHash { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn modify_node_node(this: *mut Self, mut key: *mut Node, f: PersistentMapSetClosureNodePtrHash) {
        let key_hash =
            PersistentMapHashValueNodePtrHashFieldInfo::new(rt::zeroed!(hash<*mut Node>).call_2::<Node>(key));
        rt::local!(path, array<*const PersistentMapFocusedTreeNodeNodeFieldInfo, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapNodePtrPersistentMapNodeFieldInfo =
            std::ptr::null_mut::<ZoneMapNodePtrPersistentMapNodeFieldInfo>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMapSetClosureNodePtrHash::call(&raw const f, &raw mut new_value);
        if !MayBeUnequalFieldInfo::call(&mut rt::zeroed!(MayBeUnequalFieldInfo), old_value, &raw const new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMapKeyValueNodePtrHashFieldInfo::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapNodePtrPersistentMapNodeFieldInfo>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapNodePtrPersistentMapNodeFieldInfo::assign::<()>(more, (*old).more);
            } else {
                MapNodePtrPersistentMapNodeFieldInfo::erase_k::<
                    MapValueCompareNodePtrPersistentMapVoidNode,
                    LazySynthThreeWayComparatorNodePtrPersistentMapNode,
                >(
                    more as *mut MapNodePtrPersistentMapNodeFieldInfo,
                    PersistentMapKeyValueNodePtrHashFieldInfo::key(&raw const (*old).key_value),
                );
                MapNodePtrPersistentMapNodeFieldInfo::emplace_3::<
                    MapValueCompareNodePtrPersistentMapVoidNode,
                    LazySynthThreeWayComparatorNodePtrPersistentMapNode,
                >(
                    more as *mut MapNodePtrPersistentMapNodeFieldInfo,
                    PersistentMapKeyValueNodePtrHashFieldInfo::key(&raw const (*old).key_value),
                    PersistentMapKeyValueNodePtrHashFieldInfo::value(&raw const (*old).key_value),
                );
            }
            MapNodePtrPersistentMapNodeFieldInfo::erase_k::<
                MapValueCompareNodePtrPersistentMapVoidNode,
                LazySynthThreeWayComparatorNodePtrPersistentMapNode,
            >(more as *mut MapNodePtrPersistentMapNodeFieldInfo, &raw const key);
            MapNodePtrPersistentMapNodeFieldInfo::emplace_ref::<
                *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                MapValueCompareNodePtrPersistentMapVoidNode,
                LazySynthThreeWayComparatorNodePtrPersistentMapNode,
            >(more as *mut MapNodePtrPersistentMapNodeFieldInfo, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<PersistentMapFocusedTreeNodeNodeFieldInfo>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMapFocusedTreeNodeNodeFieldInfo>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTreeNodeNodeFieldInfo,
            PersistentMapFocusedTreeNodeNodeFieldInfo {
                key_value: PersistentMapKeyValueNodePtrHashFieldInfo::new_2(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTreeNodeNodeFieldInfo>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMapFocusedTreeNodeNodeFieldInfo::path(tree, i) =
                *array::<*const PersistentMapFocusedTreeNodeNodeFieldInfo, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl<Key: Copy, Value: Copy, Hasher: Copy> PersistentMapSetClosure<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut Value) { *value = *(*this).new_value; }
}

impl<Key: Copy, Value: Copy> PersistentMapSetClosure<Key, Value> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, value: *mut Value)
    where
        Value: AssignMove,
    {
        <Value as AssignMove>::assign_move(value, (*this).new_value);
    }
}

pub type PersistentMapSetClosureNodePtrHash =
    PersistentMapSetClosure<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapSetClosureU32 =
    PersistentMapSetClosure<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type PersistentMapSetClosureNodePtrPairHashBranchCondition =
    PersistentMapSetClosure<pair<*mut Node, usize>, BranchCondition>;

pub type PersistentMapSetClosureI32 = PersistentMapSetClosure<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

pub type PersistentMapSetClosureNodePtrPairHashNodeWithType =
    PersistentMapSetClosure<pair<*mut Node, usize>, NodeWithType>;

#[cfg(feature = "unittests")]
pub type PersistentMapSetClosureBadHash = PersistentMapSetClosure<i32, u32, bad_hash>;

pub trait Call<Value>: Sized {
    unsafe fn call(this: *const Self, value: *mut Value);
}

impl<T: Copy, U: Copy> Call<T> for PersistentMapSetClosure<i32, T, U> {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut T) { PersistentMapSetClosure::<i32, T, U>::call(this, value) }
}

impl Call<NodeWithType> for PersistentMapSetClosureNodePtrPairHashNodeWithType {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut NodeWithType) {
        PersistentMapSetClosureNodePtrPairHashNodeWithType::call(this, value)
    }
}

impl Call<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> for PersistentMapSetClosureU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) {
        PersistentMapSetClosureU32::call(this, value)
    }
}

impl Call<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> for PersistentMapSetClosureNodePtrHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) {
        PersistentMapSetClosureNodePtrHash::call(this, value)
    }
}

impl Call<FieldOrElementValue> for PersistentMapSetClosure<*mut Node, FieldOrElementValue> {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut FieldOrElementValue) {
        <PersistentMapSetClosure<*mut Node, FieldOrElementValue>>::call(this, value)
    }
}

impl Call<*mut Node> for PersistentMapSetClosure<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut *mut Node) {
        <PersistentMapSetClosure<Variable, *mut Node>>::call(this, value)
    }
}

impl Call<BranchCondition> for PersistentMapSetClosureNodePtrPairHashBranchCondition {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut BranchCondition) {
        PersistentMapSetClosureNodePtrPairHashBranchCondition::call_2(this, value)
    }
}

impl Call<CsaLoadEliminationFieldInfo> for PersistentMapSetClosure<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut CsaLoadEliminationFieldInfo) {
        <PersistentMapSetClosure<*mut Node, CsaLoadEliminationFieldInfo>>::call_2(this, value)
    }
}

pub trait Modify_2<Value, Hasher, F>: Sized {
    unsafe fn modify(this: *mut Self, key: i32, f: F);
}

pub trait Modify<Key, Value, F>: Sized {
    unsafe fn modify(this: *mut Self, key: Key, f: F);
}

impl PersistentMapU32 {
    pub unsafe fn modify_u32(this: *mut Self, mut key: u32, f: PersistentMapSetClosureU32) {
        let key_hash = PersistentMapHashValueU32::new(rt::zeroed!(hash<u32>).call(key));
        rt::local!(path, array<*const PersistentMapFocusedTreeNodeU32, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapNodePtrPersistentMapU32 = std::ptr::null_mut::<ZoneMapNodePtrPersistentMapU32>();
        let old_value = Self::get_focused_value_u32(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMapSetClosureU32::call(&raw const f, &raw mut new_value);
        if !MayBeUnequalFieldInfo::call(&mut rt::zeroed!(MayBeUnequalFieldInfo), old_value, &raw const new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMapKeyValueU32::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMapNodePtrPersistentMapU32>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapNodePtrPersistentMapU32::assign::<TreeNodePtrPersistentMapU32>(more, (*old).more);
            } else {
                MapNodePtrPersistentMapU32::erase_k::<(), ()>(
                    more as *mut MapNodePtrPersistentMapU32,
                    PersistentMapKeyValueU32::key(&raw const (*old).key_value),
                );
                MapNodePtrPersistentMapU32::emplace_3::<(), ()>(
                    more as *mut MapNodePtrPersistentMapU32,
                    PersistentMapKeyValueU32::key(&raw const (*old).key_value),
                    PersistentMapKeyValueU32::value(&raw const (*old).key_value),
                );
            }
            MapNodePtrPersistentMapU32::erase_k::<(), ()>(more as *mut MapNodePtrPersistentMapU32, &raw const key);
            MapNodePtrPersistentMapU32::emplace_ref::<*mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, (), ()>(
                more as *mut MapNodePtrPersistentMapU32,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMapFocusedTreeNodeU32>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const PersistentMapFocusedTreeNodeU32>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut PersistentMapFocusedTreeNodeU32,
            PersistentMapFocusedTreeNodeU32 {
                key_value: PersistentMapKeyValueU32::new_2(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMapFocusedTreeNodeU32>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMapFocusedTreeNodeU32::path(tree, i) =
                *array::<*const PersistentMapFocusedTreeNodeU32, 32>::index(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    pub unsafe fn get_focused_value_u32(
        this: *const Self,
        tree: *const PersistentMapFocusedTreeNodeU32,
        key: *const u32,
    ) -> *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapNodePtrPersistentMapU32::find_const::<(), ()>(
                (*tree).more as *const MapNodePtrPersistentMapU32,
                key,
            );
            if eq_tree_const_iterator::<
                u32,
                PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                __tree_node<ValueTypeNodePtrPersistentMapU32, PairU32ConstNode>,
            >(
                it, MapNodePtrPersistentMapU32::end_const((*tree).more as *const MapNodePtrPersistentMapU32)
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeNode>::arrow(&raw const it)).second
            }
        } else if *key == *PersistentMapKeyValueU32::key(&raw const (*tree).key_value) {
            PersistentMapKeyValueU32::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

#[cfg(feature = "unittests")]
impl Modify_2<i32, hash<i32>, PersistentMapSetClosure<i32, i32>> for PersistentMap_2<i32> {
    #[inline(always)]
    unsafe fn modify(this: *mut Self, key: i32, f: PersistentMapSetClosure<i32, i32>) {
        <PersistentMap_2<i32>>::modify(this, key, f)
    }
}

#[cfg(feature = "unittests")]
impl Modify_2<u32, bad_hash, PersistentMapSetClosureBadHash> for PersistentMap_2<u32, bad_hash> {
    #[inline(always)]
    unsafe fn modify(this: *mut Self, key: i32, f: PersistentMapSetClosureBadHash) {
        PersistentMap_2::<u32, bad_hash>::modify(this, key, f)
    }
}

impl Modify<i32, PersistentMap<*mut Node, FieldOrElementValue>, PersistentMapSetClosureI32> for PersistentMapI32 {
    #[inline(always)]
    unsafe fn modify(this: *mut Self, key: i32, f: PersistentMapSetClosureI32) {
        PersistentMapI32::modify_i32(this, key, f)
    }
}

impl<Value: Copy> Modify<pair<*mut Node, usize>, Value, PersistentMapSetClosure<pair<*mut Node, usize>, Value>>
    for PersistentMap<pair<*mut Node, usize>, Value>
where
    unique_ptr_2<
        __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
        __tree_node_destructor<
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >,
        >,
    >: rt::Destroy,
    PersistentMapSetClosure<pair<*mut Node, usize>, Value>: Call<Value>,
    Value: Ne,
    __tree_2<
        __value_type<pair<*mut Node, usize>, Value>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, Value>, LessNode>,
        ZoneAllocator<pair<pair<*mut Node, usize>, Value>>,
        ZoneAllocator<__tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>>,
    >: CopyConstructTree<
            __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            (),
        >,
    allocator_traits<
        ZoneAllocator<__tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>>,
    >: Construct<
            *mut ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >,
            pair<pair<*mut Node, usize>, Value>,
            pair<*mut Node, usize>,
            *const Value,
            *const pair<*mut Node, usize>,
            *const Value,
        > + Construct<
            *mut ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >,
            pair<pair<*mut Node, usize>, Value>,
            pair<*mut Node, usize>,
            *mut Value,
            *mut pair<*mut Node, usize>,
            *mut Value,
        >,
{
    #[inline(always)]
    unsafe fn modify(
        this: *mut Self,
        key: pair<*mut Node, usize>,
        f: PersistentMapSetClosure<pair<*mut Node, usize>, Value>,
    ) {
        PersistentMap::<pair<*mut Node, usize>, Value>::modify(this, key, f)
    }
}

impl Modify<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, PersistentMapSetClosureU32>
    for PersistentMapU32
{
    #[inline(always)]
    unsafe fn modify(this: *mut Self, key: u32, f: PersistentMapSetClosureU32) {
        PersistentMapU32::modify_u32(this, key, f)
    }
}

impl<Value: Copy> Modify<*mut Node, Value, PersistentMapSetClosure<*mut Node, Value>>
    for PersistentMap<*mut Node, Value>
where
    unique_ptr_2<
        __tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>>,
    >: rt::Destroy,
    PersistentMapSetClosure<*mut Node, Value>: Call<Value>,
    may_be_unequal<Value>: Call_2<Value>,
    __tree_2<
        __value_type<*mut Node, Value>,
        __map_value_compare<*mut Node, pair<*mut Node, Value>, less<*mut Node>>,
        ZoneAllocator<pair<*mut Node, Value>>,
        ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>,
    >: CopyConstructTree<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>, ()>,
    allocator_traits<ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>>: Construct<
            *mut ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>,
            pair<*mut Node, Value>,
            *mut Node,
            Value,
            *const *mut Node,
            *const Value,
        > + Construct<
            *mut ZoneAllocator<__tree_node<__value_type<*mut Node, Value>, pair<*mut Node, Value>>>,
            pair<*mut Node, Value>,
            *mut Node,
            Value,
            *mut *mut Node,
            *mut Value,
        >,
{
    #[inline(always)]
    unsafe fn modify(this: *mut Self, key: *mut Node, f: PersistentMapSetClosure<*mut Node, Value>) {
        PersistentMap::<*mut Node, Value>::modify_node_set_closure(this, key, f)
    }
}

impl Modify<Variable, *mut Node, PersistentMapSetClosure<Variable, *mut Node>> for PersistentMap<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn modify(this: *mut Self, key: Variable, f: PersistentMapSetClosure<Variable, *mut Node>) {
        PersistentMap::<Variable, *mut Node>::modify_variable(this, key, f)
    }
}

pub trait GetFocusedValue<Key, Value>: Sized {
    unsafe fn get_focused_value(
        this: *const Self,
        tree: *const PersistentMapFocusedTree<Key, Value>,
        key: *const Key,
    ) -> *const Value;
}

impl GetFocusedValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> for PersistentMapU32 {
    #[inline(always)]
    unsafe fn get_focused_value(
        this: *const Self,
        tree: *const PersistentMapFocusedTreeNodeU32,
        key: *const u32,
    ) -> *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> {
        PersistentMapU32::get_focused_value_u32(this, tree, key)
    }
}

impl GetFocusedValue<Variable, *mut Node> for PersistentMap<Variable, *mut Node> {
    #[inline(always)]
    unsafe fn get_focused_value(
        this: *const Self,
        tree: *const PersistentMapFocusedTree<Variable, *mut Node>,
        key: *const Variable,
    ) -> *const *mut Node {
        PersistentMap::<Variable, *mut Node>::get_focused_value_variable(this, tree, key)
    }
}

pub trait FindLeftmost<Key, Value, T>: Sized {
    unsafe fn find_leftmost(
        start: *const PersistentMapFocusedTree<Key, Value, hash<Key>, T>,
        level_: *mut i32,
        path: *mut array<*const PersistentMapFocusedTree<Key, Value, hash<Key>, T>, 32>,
    ) -> *const PersistentMapFocusedTree<Key, Value, hash<Key>, T>;
}

impl<Key: Copy, Value: Copy> FindLeftmost<Key, Value, ZoneMap<Key, Value, less<Key>>> for PersistentMap<Key, Value> {
    #[inline(always)]
    unsafe fn find_leftmost(
        start: *const PersistentMapFocusedTree<Key, Value>,
        level_: *mut i32,
        path: *mut array<*const PersistentMapFocusedTree<Key, Value>, 32>,
    ) -> *const PersistentMapFocusedTree<Key, Value> {
        PersistentMap::<Key, Value>::find_leftmost(start, level_, path)
    }
}

impl
    FindLeftmost<
        *mut Node,
        PersistentMap<*mut Node, FieldOrElementValue>,
        ZoneMapNodePtrPersistentMapNodeFieldOrElementValue,
    > for PersistentMapNodePtrHashFieldOrElementValue
{
    #[inline(always)]
    unsafe fn find_leftmost(
        start: *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue,
        level_: *mut i32,
        path: *mut array<*const PersistentMapFocusedTreeNodeNodeFieldOrElementValue, 32>,
    ) -> *const PersistentMapFocusedTreeNodeNodeFieldOrElementValue {
        PersistentMapNodePtrHashFieldOrElementValue::find_leftmost(start, level_, path)
    }
}
