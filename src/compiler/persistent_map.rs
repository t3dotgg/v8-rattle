// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::array::{array, array_32, array_32_2, array_32_3, array_32_4, array_32_5};
use crate::lib::functional::{LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorFieldInfo, LazySynthThreeWayComparatorFieldOrElementValue,
    LazySynthThreeWayComparatorMapValueCompare, LazySynthThreeWayComparatorNodePersistentMapNode,
    LazySynthThreeWayComparatorNodeVariable, MapBranchCondition, MapConstIteratorFieldInfo,
    MapConstIteratorFieldOrElementValue, MapConstIteratorNode, MapFieldInfo, MapFieldOrElementValue,
    MapNodePersistentMapI32, MapNodePersistentMapNodeFieldInfo, MapNodePersistentMapU32, MapNodeVariable,
    MapNodeWithType, MapPairZoneAllocator, MapValueCompareFieldInfoVoid, MapValueCompareFieldOrElementValueVoid,
    MapValueCompareNodePersistentMapVoidNode, MapValueCompareNodeVoidVariable, __map_const_iterator,
    __map_value_compare, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tree::{
    GetValue, TreeConstIteratorI32ValueTypeNode, TreeConstIteratorU32ValueType, TreeNodeFieldInfo,
    TreeNodeFieldOrElementValue, TreeNodeI32I32ValueType, TreeNodeNodePersistentMapI32,
    TreeNodeNodePersistentMapNodeFieldInfo, TreeNodeNodePersistentMapNodeFieldOrElementValue,
    TreeNodeNodePersistentMapU32, TreeNodeNodeVariable, __tree_const_iterator, __tree_node, __tree_node_2,
};
use crate::lib::tuple::{
    get_mut_1, get_mut_1_2, get_mut_2, get_mut_2_2, make_tuple, make_tuple_node, make_tuple_node_ref, tuple,
};
use crate::lib::utility::{__lazy_synth_three_way_comparator_2, pair};
use crate::opaque::__value_type;
use crate::src::base::hashing::{HashValueWithId, hash};
use crate::src::base::logging::unreachable;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::control_path_state::{Ne, Set};
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::node::Node;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::copies::lib::utility::eq_node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap, ZoneMapBranchCondition, ZoneMapLess, ZoneMapNodeFieldInfo, ZoneMapNodeFieldOrElementValue,
    ZoneMapNodeWithType,
};
use rt::offset_of;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::persistent_unittest::bad_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::TreeNodeU32I32;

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
pub struct PersistentMapI32<Value, Hasher = hash<Value>> {
    pub tree: *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
    pub def_value: Value,
    pub zone: *mut Zone,
    pub _of: std::marker::PhantomData<Hasher>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap<Key, Value> {
    pub tree: *const FocusedTree<Key, Value>,
    pub def_value: Value,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapNode {
    pub tree: *const FocusedTreeNode,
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
pub struct KeyValue<Key, Value, Hasher = hash<Key>> {
    pub base: pair<Key, Value>,
    pub _of: std::marker::PhantomData<Hasher>,
}

impl<Key: Copy, Value: Copy, Hasher: Copy> KeyValue<Key, Value, Hasher> {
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
pub struct ZipIterable<Key, Value, Hasher = hash<Key>, T = PersistentMap<Key, Value>> {
    pub a: T,
    pub b: T,
    pub _of: std::marker::PhantomData<(Key, Value, Hasher)>,
}

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy> ZipIterable<Key, Value, Hasher, T> {
    #[inline]
    pub unsafe fn begin<U: Copy, V: Copy, W: Copy>(this: *mut Self) -> double_iterator<Key, Value, Hasher, U, V>
    where
        PersistentMapIterator<Key, Value, Hasher, U, V>: Eq + Lt,
        T: Begin<Key, Value, Hasher, U, V, W>,
    {
        rt::local!(
            v = double_iterator::<Key, Value, Hasher, U, V>::construct(
                <T as Begin<Key, Value, Hasher, U, V, W>>::begin(&raw const (*this).a),
                <T as Begin<Key, Value, Hasher, U, V, W>>::begin(&raw const (*this).b)
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn end<U: Copy, V: Copy>(this: *mut Self) -> double_iterator<Key, Value, Hasher, U, V>
    where
        PersistentMapIterator<Key, Value, Hasher, U, V>: Eq + Lt,
        T: End<Key, Value, Hasher, U, V>,
    {
        rt::local!(
            v = double_iterator::<Key, Value, Hasher, U, V>::construct(
                <T as End<Key, Value, Hasher, U, V>>::end(&raw const (*this).a),
                <T as End<Key, Value, Hasher, U, V>>::end(&raw const (*this).b)
            )
        );
        *v
    }
}

pub const HASH_BITS: usize = 32;

impl<Key: Copy, Value: Copy> KeyValue<Key, Value> {
    #[inline]
    pub unsafe fn new_2(p1: Key, p2: *mut Value) -> Self {
        Self { base: pair::<Key, Value>::with_u1_2(p1, p2), _of: std::marker::PhantomData }
    }
}

impl PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const i32) -> *const PersistentMap<*mut Node, FieldOrElementValue> {
        let key_hash =
            <HashValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::new(rt::zeroed!(hash<i32>).call_i32(*key));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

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
        let mut begin = <ZipIterable<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::begin::<
            TreeNodeNodePersistentMapI32,
            ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        >(&raw mut range);
        let end = <ZipIterable<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::end::<
            TreeNodeNodePersistentMapI32,
            ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        >(&raw mut range);
        while <double_iterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::ne(&raw mut begin, &raw const end)
        {
            let mut triple =
                <double_iterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::deref_2(&raw mut begin);
            if PersistentMap::<*mut Node, FieldOrElementValue>::ne(
                get_mut_1::<
                    i32,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                >(&raw mut triple),
                get_mut_2_2::<
                    i32,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                >(&raw mut triple),
            ) {
                return false;
            }
            <double_iterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::inc::<
                PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            >(&raw mut begin);
        }
        true
    }

    /// Add or overwrite an existing key-value pair.
    pub unsafe fn set(this: *mut Self, key: i32, mut new_value: PersistentMap<*mut Node, FieldOrElementValue>) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut PersistentMap<*mut Node, FieldOrElementValue>| {
            *value = *new_value;
        });
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn modify(
        this: *mut Self,
        mut key: i32,
        f: impl Fn(*mut PersistentMap<*mut Node, FieldOrElementValue>) + Copy,
    ) {
        let key_hash =
            <HashValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::new(rt::zeroed!(hash<i32>).call_i32(key));
        rt::local!(path, array_32);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>> =
            std::ptr::null_mut::<ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !MayBeUnequalPersistentMap::<PersistentMap<*mut Node, FieldOrElementValue>>::call(
            &mut rt::zeroed!(MayBeUnequalPersistentMap<PersistentMap<*mut Node, FieldOrElementValue>>),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *<KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::key(&raw const (*old).key_value)
                    == key)
        {
            more = Zone::make_zone::<ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>>(
                (*this).zone,
                (*this).zone,
            );
            if !(*old).more.is_null() {
                <ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::assign(more, (*old).more);
            } else {
                MapNodePersistentMapI32::erase_k_2(
                    more as *mut MapNodePersistentMapI32,
                    <KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::key(&raw const (*old).key_value),
                );
                MapNodePersistentMapI32::emplace::<
                    *const i32,
                    *const PersistentMap<*mut Node, FieldOrElementValue>,
                    *const i32,
                    *const PersistentMap<*mut Node, FieldOrElementValue>,
                >(
                    more as *mut MapNodePersistentMapI32,
                    <KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::key(&raw const (*old).key_value),
                    <KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::value(&raw const (*old).key_value),
                );
            }
            MapNodePersistentMapI32::erase_k_2(more as *mut MapNodePersistentMapI32, &raw const key);
            MapNodePersistentMapI32::emplace::<
                *mut i32,
                *mut PersistentMap<*mut Node, FieldOrElementValue>,
                *mut i32,
                *mut PersistentMap<*mut Node, FieldOrElementValue>,
            >(more as *mut MapNodePersistentMapI32, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            FocusedTree::<
                i32,
                PersistentMap<*mut Node, FieldOrElementValue>,
                hash<i32>,
                ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            > {
                key_value: <KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::new_2(
                    key,
                    &raw mut new_value,
                ),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::path_mut(tree, i) =
                *array_32::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    /// Load value from the leaf node on the focused path of {tree}.
    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        key: *const i32,
    ) -> *const PersistentMap<*mut Node, FieldOrElementValue> {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapNodePersistentMapI32::find::<(), ()>((*tree).more as *const MapNodePersistentMapI32, key);
            if eq_tree_const_iterator::<i32, PersistentMap<*mut Node, FieldOrElementValue>, TreeNodeNodePersistentMapI32>(
                it,
                MapNodePersistentMapI32::end((*tree).more as *const MapNodePersistentMapI32),
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<TreeConstIteratorI32ValueTypeNode>::arrow(&raw const it)).second
            }
        } else if *key
            == *<KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::key(&raw const (*tree).key_value)
        {
            <KeyValue<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Value: Copy> PersistentMap<pair<*mut Node, usize>, Value> {
    #[inline]
    pub unsafe fn get(this: *const Self, key: *const pair<*mut Node, usize>) -> *const Value {
        let key_hash = <HashValue<pair<*mut Node, usize>, Value>>::new(
            rt::zeroed!(hash<pair<*mut Node, usize>>).call_4::<*mut Node, usize>(key),
        );
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<pair<*mut Node, usize>, Value>,
        key: *const pair<*mut Node, usize>,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapPairZoneAllocator::<
                pair<*mut Node, usize>,
                Value,
                less<pair<*mut Node, usize>>,
                __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
            >::find::<(), ()>(
                (*tree).more
                    as *const MapPairZoneAllocator<
                        pair<*mut Node, usize>,
                        Value,
                        less<pair<*mut Node, usize>>,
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
                    less<pair<*mut Node, usize>>,
                    __tree_node<__value_type<pair<*mut Node, usize>, Value>, pair<pair<*mut Node, usize>, Value>>,
                >::end(
                    (*tree).more
                        as *const MapPairZoneAllocator<
                            pair<*mut Node, usize>,
                            Value,
                            less<pair<*mut Node, usize>>,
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
        } else if eq_node(*key, *<KeyValue<pair<*mut Node, usize>, Value>>::key(&raw const (*tree).key_value)) {
            <KeyValue<pair<*mut Node, usize>, Value>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Key: Copy, Value: Copy> PersistentMap<Key, Value> {
    #[inline]
    pub unsafe fn get_2(this: *const Self, key: *const Key) -> *const Value
    where
        Key: HashValueWithId,
        Self: GetFocusedValue<Key, Value>,
    {
        let key_hash = <HashValue<Key, Value>>::new(rt::zeroed::<hash<Key>>().call(*key));
        let tree = Self::find_hash(this, key_hash);
        <Self as GetFocusedValue<Key, Value>>::get_focused_value(this, tree, key)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool
    where
        Self: EqNode,
    {
        !<Self as EqNode>::eq(this, other)
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(this: *const Self) -> PersistentMapIterator<Key, Value>
    where
        PersistentMapIterator<Key, Value>: BeginWithTree<Key, Value, ZoneMap<Key, Value, less<Key>>, T>,
    {
        if (*this).tree.is_null() {
            return Self::end(this);
        }
        <PersistentMapIterator<Key, Value> as BeginWithTree<Key, Value, ZoneMap<Key, Value, less<Key>>, T>>::begin(
            (*this).tree,
            (*this).def_value,
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMapIterator<Key, Value> {
        <PersistentMapIterator<Key, Value>>::end((*this).def_value)
    }

    #[inline]
    pub unsafe fn zip(this: *const Self, other: *const Self) -> ZipIterable<Key, Value> {
        ZipIterable::<Key, Value, hash<Key>, PersistentMap<Key, Value>> {
            a: *this,
            b: *other,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: Value) -> Self {
        Self::with_tree(std::ptr::null::<FocusedTree<Key, Value>>(), zone, def_value)
    }

    #[inline]
    pub unsafe fn with_tree(tree: *const FocusedTree<Key, Value>, zone: *mut Zone, def_value: Value) -> Self {
        Self { tree, def_value, zone }
    }

    /// Find the {FocusedTree} that contains a key-value pair with key hash {hash}.
    pub unsafe fn find_hash(this: *const Self, hash: HashValue<Key, Value>) -> *const FocusedTree<Key, Value> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                <FocusedTree<Key, Value>>::path(tree, level_)
            } else {
                std::ptr::null::<FocusedTree<Key, Value>>()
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
        hash: HashValue<Key, Value>,
        path: *mut array<*const FocusedTree<Key, Value>, 32>,
        length: *mut i32,
    ) -> *const FocusedTree<Key, Value> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                *array::<*const FocusedTree<Key, Value>, 32>::index_mut(path, level_ as usize) = if level_ < map_length
                {
                    <FocusedTree<Key, Value>>::path(tree, level_)
                } else {
                    std::ptr::null::<FocusedTree<Key, Value>>()
                };
                level_ = level_.wrapping_add(1);
            }
            *array::<*const FocusedTree<Key, Value>, 32>::index_mut(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                <FocusedTree<Key, Value>>::path(tree, level_)
            } else {
                std::ptr::null::<FocusedTree<Key, Value>>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *array::<*const FocusedTree<Key, Value>, 32>::index_mut(path, level_ as usize) =
                    <FocusedTree<Key, Value>>::path(tree, level_);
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
        tree: *const FocusedTree<Key, Value>,
        level_: i32,
        bit: PersistentMapBit,
    ) -> *const FocusedTree<Key, Value> {
        if (*tree).key_hash.index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            <FocusedTree<Key, Value>>::path(tree, level_)
        } else {
            std::ptr::null::<FocusedTree<Key, Value>>()
        }
    }

    /// Find the leftmost path in the tree, starting at the node at tree level
    /// {level} on the path of {start}. Output the level of the leaf to {level} and
    /// the path to {path}.
    pub unsafe fn find_leftmost(
        start: *const FocusedTree<Key, Value>,
        level_: *mut i32,
        path: *mut array<*const FocusedTree<Key, Value>, 32>,
    ) -> *const FocusedTree<Key, Value> {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *array::<*const FocusedTree<Key, Value>, 32>::index_mut(path, *level_ as usize) =
                    Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *array::<*const FocusedTree<Key, Value>, 32>::index_mut(path, *level_ as usize) =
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
        let key_hash = <HashValue<*mut Node, Value>>::new(rt::zeroed!(hash<*mut Node>).call_3::<Node>(*key));
        let tree = Self::find_hash(this, key_hash);
        Self::get_focused_value(this, tree, key)
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<*mut Node, Value>,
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
            >::find::<
                __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                LazySynthThreeWayComparatorMapValueCompare<
                    __map_value_compare<*mut Node, pair<*mut Node, Value>, LessVoid>,
                    *mut Node,
                    pair<*mut Node, Value>,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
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
                >::end(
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
        } else if *key == *<KeyValue<*mut Node, Value>>::key(&raw const (*tree).key_value) {
            <KeyValue<*mut Node, Value>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::ne(
            &raw const (*this).def_value,
            &raw const (*other).def_value,
        ) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <ZipIterable<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::begin::<
            TreeNodeNodePersistentMapU32,
            ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(&raw mut range);
        let end = <ZipIterable<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::end::<
            TreeNodeNodePersistentMapU32,
            ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(&raw mut range);
        while <double_iterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
            &raw mut begin,
            &raw const end,
        ) {
            let mut triple =
                <double_iterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref_2(&raw mut begin);
            if PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::ne(
                get_mut_2::<
                    u32,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    1,
                    8,
                >(&raw mut triple),
                get_mut_2::<
                    u32,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    2,
                    40,
                >(&raw mut triple),
            ) {
                return false;
            }
            <double_iterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >(&raw mut begin);
        }
        true
    }

    pub unsafe fn set(this: *mut Self, key: u32, mut new_value: PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>| {
            *value = *new_value;
        });
    }

    pub unsafe fn modify(
        this: *mut Self,
        mut key: u32,
        f: impl Fn(*mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) + Copy,
    ) {
        let key_hash = <HashValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::new(
            rt::zeroed!(hash<u32>).call(key),
        );
        rt::local!(path, array_32_4);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> =
            std::ptr::null_mut::<ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !MayBeUnequalPersistentMap::<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::call(
            &mut rt::zeroed!(MayBeUnequalPersistentMap<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *<KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                    &raw const (*old).key_value,
                ) == key)
        {
            more = Zone::make_zone::<ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>(
                (*this).zone,
                (*this).zone,
            );
            if !(*old).more.is_null() {
                <ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::assign(more, (*old).more);
            } else {
                MapNodePersistentMapU32::erase_k_2(
                    more as *mut MapNodePersistentMapU32,
                    <KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                        &raw const (*old).key_value,
                    ),
                );
                MapNodePersistentMapU32::emplace::<
                    *const u32,
                    *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    *const u32,
                    *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                >(
                    more as *mut MapNodePersistentMapU32,
                    <KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                        &raw const (*old).key_value,
                    ),
                    <KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::value(
                        &raw const (*old).key_value,
                    ),
                );
            }
            MapNodePersistentMapU32::erase_k_2(more as *mut MapNodePersistentMapU32, &raw const key);
            MapNodePersistentMapU32::emplace::<
                *mut u32,
                *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                *mut u32,
                *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
            >(more as *mut MapNodePersistentMapU32, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<
                *const FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >()));
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size)
                as *mut FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            FocusedTree::<
                u32,
                PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                hash<u32>,
                ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            > {
                key_value: <KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::new_2(
                    key,
                    &raw mut new_value,
                ),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>(
                ); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::path_mut(tree, i) =
                *array_32_4::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        key: *const u32,
    ) -> *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapNodePersistentMapU32::find::<(), ()>((*tree).more as *const MapNodePersistentMapU32, key);
            if eq_tree_const_iterator::<
                u32,
                PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                TreeNodeNodePersistentMapU32,
            >(it, MapNodePersistentMapU32::end((*tree).more as *const MapNodePersistentMapU32))
            {
                &raw const (*this).def_value
            } else {
                &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueType>::arrow(&raw const it)).second
            }
        } else if *key
            == *<KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                &raw const (*tree).key_value,
            )
        {
            <KeyValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if (*this).def_value.ne((*other).def_value) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <ZipIterable<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
            TreeNodeFieldInfo,
            ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>,
            (),
        >(&raw mut range);
        let end = <ZipIterable<*mut Node, CsaLoadEliminationFieldInfo>>::end::<
            TreeNodeFieldInfo,
            ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>,
        >(&raw mut range);
        while <double_iterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(&raw mut begin, &raw const end) {
            let mut triple = <double_iterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw mut begin);
            if (*get_mut_1::<*mut Node, CsaLoadEliminationFieldInfo, CsaLoadEliminationFieldInfo>(&raw mut triple)).ne(
                *get_mut_2_2::<*mut Node, CsaLoadEliminationFieldInfo, CsaLoadEliminationFieldInfo>(&raw mut triple),
            ) {
                return false;
            }
            <double_iterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc::<()>(&raw mut begin);
        }
        true
    }

    pub unsafe fn set(this: *mut Self, key: *mut Node, mut new_value: CsaLoadEliminationFieldInfo) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut CsaLoadEliminationFieldInfo| {
            CsaLoadEliminationFieldInfo::assign_move(value, new_value);
        });
    }

    pub unsafe fn modify(this: *mut Self, mut key: *mut Node, f: impl Fn(*mut CsaLoadEliminationFieldInfo) + Copy) {
        let key_hash =
            <HashValue<*mut Node, CsaLoadEliminationFieldInfo>>::new(rt::zeroed!(hash<*mut Node>).call_3::<Node>(key));
        rt::local!(path, array<*const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>> =
            std::ptr::null_mut::<ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<CsaLoadEliminationFieldInfo>::call_field_info(
            &mut rt::zeroed!(may_be_unequal<CsaLoadEliminationFieldInfo>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *<KeyValue<*mut Node, CsaLoadEliminationFieldInfo>>::key(&raw const (*old).key_value) == key)
        {
            more = Zone::make_zone::<ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>>(
                (*this).zone,
                (*this).zone,
            );
            if !(*old).more.is_null() {
                ZoneMap::<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>::assign(more, (*old).more);
            } else {
                MapFieldInfo::erase_k::<MapValueCompareFieldInfoVoid, *mut Node, LazySynthThreeWayComparatorFieldInfo>(
                    more as *mut MapFieldInfo,
                    <KeyValue<*mut Node, CsaLoadEliminationFieldInfo>>::key(&raw const (*old).key_value),
                );
                MapFieldInfo::emplace::<
                    *const *mut Node,
                    *const CsaLoadEliminationFieldInfo,
                    *const *mut Node,
                    *const CsaLoadEliminationFieldInfo,
                >(
                    more as *mut MapFieldInfo,
                    <KeyValue<*mut Node, CsaLoadEliminationFieldInfo>>::key(&raw const (*old).key_value),
                    <KeyValue<*mut Node, CsaLoadEliminationFieldInfo>>::value(&raw const (*old).key_value),
                );
            }
            MapFieldInfo::erase_k::<MapValueCompareFieldInfoVoid, *mut Node, LazySynthThreeWayComparatorFieldInfo>(
                more as *mut MapFieldInfo,
                &raw const key,
            );
            MapFieldInfo::emplace::<
                *mut *mut Node,
                *mut CsaLoadEliminationFieldInfo,
                *mut *mut Node,
                *mut CsaLoadEliminationFieldInfo,
            >(more as *mut MapFieldInfo, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>,
            FocusedTree::<
                *mut Node,
                CsaLoadEliminationFieldInfo,
                hash<*mut Node>,
                ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>,
            > {
                key_value: <KeyValue<*mut Node, CsaLoadEliminationFieldInfo>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>>::path_mut(tree, i) =
                *array::<*const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>, 32>::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::ne(
            &raw const (*this).def_value,
            &raw const (*other).def_value,
        ) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <ZipIterable<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::begin::<
            TreeNodeNodePersistentMapNodeFieldInfo,
            ZoneMapNodeFieldInfo,
            PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(&raw mut range);
        let end = <ZipIterable<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::end::<
            TreeNodeNodePersistentMapNodeFieldInfo,
            ZoneMapNodeFieldInfo,
        >(&raw mut range);
        while <double_iterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
            &raw mut begin,
            &raw const end,
        ) {
            let mut triple =
                <double_iterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref_2(
                    &raw mut begin,
                );
            if PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::ne(
                get_mut_1_2::<
                    *mut Node,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                >(&raw mut triple),
                get_mut_2::<
                    *mut Node,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    2,
                    40,
                >(&raw mut triple),
            ) {
                return false;
            }
            <double_iterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >(&raw mut begin);
        }
        true
    }

    pub unsafe fn set(
        this: *mut Self,
        key: *mut Node,
        mut new_value: PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>| {
            *value = *new_value;
        });
    }

    pub unsafe fn modify(
        this: *mut Self,
        mut key: *mut Node,
        f: impl Fn(*mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) + Copy,
    ) {
        let key_hash = <HashValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::new(
            rt::zeroed!(hash<*mut Node>).call_3::<Node>(key),
        );
        rt::local!(path, array_32_5);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapNodeFieldInfo = std::ptr::null_mut::<ZoneMapNodeFieldInfo>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !MayBeUnequalPersistentMap::<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::call(
            &mut rt::zeroed!(MayBeUnequalPersistentMap<PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *<KeyValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                    &raw const (*old).key_value,
                ) == key)
        {
            more = Zone::make_zone::<ZoneMapNodeFieldInfo>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapNodeFieldInfo::assign(more, (*old).more);
            } else {
                MapNodePersistentMapNodeFieldInfo::erase_k::<
                    MapValueCompareNodePersistentMapVoidNode,
                    *mut Node,
                    LazySynthThreeWayComparatorNodePersistentMapNode,
                >(
                    more as *mut MapNodePersistentMapNodeFieldInfo,
                    <KeyValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                        &raw const (*old).key_value,
                    ),
                );
                MapNodePersistentMapNodeFieldInfo::emplace::<
                    *const *mut Node,
                    *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                    *const *mut Node,
                    *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                >(
                    more as *mut MapNodePersistentMapNodeFieldInfo,
                    <KeyValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::key(
                        &raw const (*old).key_value,
                    ),
                    <KeyValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::value(
                        &raw const (*old).key_value,
                    ),
                );
            }
            MapNodePersistentMapNodeFieldInfo::erase_k::<
                MapValueCompareNodePersistentMapVoidNode,
                *mut Node,
                LazySynthThreeWayComparatorNodePersistentMapNode,
            >(more as *mut MapNodePersistentMapNodeFieldInfo, &raw const key);
            MapNodePersistentMapNodeFieldInfo::emplace::<
                *mut *mut Node,
                *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                *mut *mut Node,
                *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
            >(more as *mut MapNodePersistentMapNodeFieldInfo, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<
                *const FocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >()));
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size)
                as *mut FocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            FocusedTree::<
                *mut Node,
                PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
                hash<*mut Node>,
                ZoneMapNodeFieldInfo,
            > {
                key_value: <KeyValue<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::new_2(
                    key,
                    &raw mut new_value,
                ),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<
                    FocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
                >(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::path_mut(tree, i) =
                *array_32_5::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMapNode {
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
        let mut begin = ZipIterableNode::begin::<
            TreeNodeNodePersistentMapNodeFieldOrElementValue,
            ZoneMapNodeFieldOrElementValue,
            (),
        >(&raw mut range);
        let end = ZipIterableNode::end::<
            TreeNodeNodePersistentMapNodeFieldOrElementValue,
            ZoneMapNodeFieldOrElementValue,
        >(&raw mut range);
        while DoubleIteratorNode::ne(&raw mut begin, &raw const end) {
            let mut triple = DoubleIteratorNode::deref_2(&raw mut begin);
            if PersistentMap::<*mut Node, FieldOrElementValue>::ne(
                get_mut_1::<
                    *mut Node,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                >(&raw mut triple),
                get_mut_2_2::<
                    *mut Node,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                    PersistentMap<*mut Node, FieldOrElementValue>,
                >(&raw mut triple),
            ) {
                return false;
            }
            DoubleIteratorNode::inc::<Self>(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMapIteratorNode {
        if (*this).tree.is_null() {
            return Self::end(this);
        }
        PersistentMapIteratorNode::begin::<Self>((*this).tree, (*this).def_value)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMapIteratorNode {
        PersistentMapIteratorNode::end((*this).def_value)
    }

    #[inline]
    pub unsafe fn zip(this: *const Self, other: *const Self) -> ZipIterableNode {
        ZipIterableNode { a: *this, b: *other, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: PersistentMap<*mut Node, FieldOrElementValue>) -> Self {
        Self::with_tree(std::ptr::null::<FocusedTreeNode>(), zone, def_value)
    }

    #[inline]
    pub unsafe fn with_tree(
        tree: *const FocusedTreeNode,
        zone: *mut Zone,
        def_value: PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> Self {
        Self { tree, def_value, zone }
    }

    pub unsafe fn get_child(
        tree: *const FocusedTreeNode,
        level_: i32,
        bit: PersistentMapBit,
    ) -> *const FocusedTreeNode {
        if (*tree).key_hash.index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            FocusedTreeNode::path(tree, level_)
        } else {
            std::ptr::null::<FocusedTreeNode>()
        }
    }

    pub unsafe fn find_leftmost(
        start: *const FocusedTreeNode,
        level_: *mut i32,
        path: *mut array<*const FocusedTreeNode, 32>,
    ) -> *const FocusedTreeNode {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *array::<*const FocusedTreeNode, 32>::index_mut(path, *level_ as usize) =
                    Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *array::<*const FocusedTreeNode, 32>::index_mut(path, *level_ as usize) =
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

impl PersistentMap<*mut Node, FieldOrElementValue> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if (*this).def_value.ne((*other).def_value) {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <ZipIterable<*mut Node, FieldOrElementValue>>::begin::<
            TreeNodeFieldOrElementValue,
            ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>,
            (),
        >(&raw mut range);
        let end = <ZipIterable<*mut Node, FieldOrElementValue>>::end::<
            TreeNodeFieldOrElementValue,
            ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>,
        >(&raw mut range);
        while <double_iterator<*mut Node, FieldOrElementValue>>::ne(&raw mut begin, &raw const end) {
            let mut triple = <double_iterator<*mut Node, FieldOrElementValue>>::deref(&raw mut begin);
            if (*get_mut_1::<*mut Node, FieldOrElementValue, FieldOrElementValue>(&raw mut triple)).ne(*get_mut_2_2::<
                *mut Node,
                FieldOrElementValue,
                FieldOrElementValue,
            >(
                &raw mut triple,
            )) {
                return false;
            }
            <double_iterator<*mut Node, FieldOrElementValue>>::inc::<()>(&raw mut begin);
        }
        true
    }

    pub unsafe fn set(this: *mut Self, key: *mut Node, mut new_value: FieldOrElementValue) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut FieldOrElementValue| {
            *value = *new_value;
        });
    }

    pub unsafe fn modify(this: *mut Self, mut key: *mut Node, f: impl Fn(*mut FieldOrElementValue) + Copy) {
        let key_hash =
            <HashValue<*mut Node, FieldOrElementValue>>::new(rt::zeroed!(hash<*mut Node>).call_3::<Node>(key));
        rt::local!(path, array<*const FocusedTree<*mut Node, FieldOrElementValue>, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>> =
            std::ptr::null_mut::<ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<FieldOrElementValue>::call_field_or_element_value(
            &mut rt::zeroed!(may_be_unequal<FieldOrElementValue>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *<KeyValue<*mut Node, FieldOrElementValue>>::key(&raw const (*old).key_value) == key)
        {
            more =
                Zone::make_zone::<ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMap::<*mut Node, FieldOrElementValue, less<*mut Node>>::assign(more, (*old).more);
            } else {
                MapFieldOrElementValue::erase_k::<
                    MapValueCompareFieldOrElementValueVoid,
                    *mut Node,
                    LazySynthThreeWayComparatorFieldOrElementValue,
                >(
                    more as *mut MapFieldOrElementValue,
                    <KeyValue<*mut Node, FieldOrElementValue>>::key(&raw const (*old).key_value),
                );
                MapFieldOrElementValue::emplace::<
                    *const *mut Node,
                    *const FieldOrElementValue,
                    *const *mut Node,
                    *const FieldOrElementValue,
                >(
                    more as *mut MapFieldOrElementValue,
                    <KeyValue<*mut Node, FieldOrElementValue>>::key(&raw const (*old).key_value),
                    <KeyValue<*mut Node, FieldOrElementValue>>::value(&raw const (*old).key_value),
                );
            }
            MapFieldOrElementValue::erase_k::<
                MapValueCompareFieldOrElementValueVoid,
                *mut Node,
                LazySynthThreeWayComparatorFieldOrElementValue,
            >(more as *mut MapFieldOrElementValue, &raw const key);
            MapFieldOrElementValue::emplace::<
                *mut *mut Node,
                *mut FieldOrElementValue,
                *mut *mut Node,
                *mut FieldOrElementValue,
            >(more as *mut MapFieldOrElementValue, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<*mut Node, FieldOrElementValue>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const FocusedTree<*mut Node, FieldOrElementValue>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTree<*mut Node, FieldOrElementValue>,
            FocusedTree::<
                *mut Node,
                FieldOrElementValue,
                hash<*mut Node>,
                ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>,
            > {
                key_value: <KeyValue<*mut Node, FieldOrElementValue>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<*mut Node, FieldOrElementValue>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<*mut Node, FieldOrElementValue>>::path_mut(tree, i) =
                *array::<*const FocusedTree<*mut Node, FieldOrElementValue>, 32>::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMap<Variable, *mut Node> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).tree == (*other).tree {
            return true;
        }
        if (*this).def_value != (*other).def_value {
            return false;
        }
        let mut range = Self::zip(this, other);
        let mut begin = <ZipIterable<Variable, *mut Node>>::begin::<
            TreeNodeNodeVariable,
            ZoneMap<Variable, *mut Node, less<Variable>>,
            (),
        >(&raw mut range);
        let end = <ZipIterable<Variable, *mut Node>>::end::<
            TreeNodeNodeVariable,
            ZoneMap<Variable, *mut Node, less<Variable>>,
        >(&raw mut range);
        while <double_iterator<Variable, *mut Node>>::ne(&raw mut begin, &raw const end) {
            let mut triple = <double_iterator<Variable, *mut Node>>::deref(&raw mut begin);
            if *get_mut_1::<Variable, *mut Node, *mut Node>(&raw mut triple)
                != *get_mut_2_2::<Variable, *mut Node, *mut Node>(&raw mut triple)
            {
                return false;
            }
            <double_iterator<Variable, *mut Node>>::inc::<()>(&raw mut begin);
        }
        true
    }

    pub unsafe fn set(this: *mut Self, key: Variable, mut new_value: *mut Node) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut *mut Node| {
            *value = *new_value;
        });
    }

    pub unsafe fn modify(this: *mut Self, mut key: Variable, f: impl Fn(*mut *mut Node) + Copy) {
        let key_hash = <HashValue<Variable, *mut Node>>::new(rt::zeroed!(hash<Variable>).call(key));
        rt::local!(path, array<*const FocusedTree<Variable, *mut Node>, 32>);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap<Variable, *mut Node, less<Variable>> =
            std::ptr::null_mut::<ZoneMap<Variable, *mut Node, less<Variable>>>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<*mut Node>::call_node(&mut rt::zeroed!(may_be_unequal<*mut Node>), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && (*<KeyValue<Variable, *mut Node>>::key(&raw const (*old).key_value)).eq(key))
        {
            more = Zone::make_zone::<ZoneMap<Variable, *mut Node, less<Variable>>>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMap::<Variable, *mut Node, less<Variable>>::assign(more, (*old).more);
            } else {
                MapNodeVariable::erase_k::<
                    MapValueCompareNodeVoidVariable,
                    Variable,
                    LazySynthThreeWayComparatorNodeVariable,
                >(
                    more as *mut MapNodeVariable, <KeyValue<Variable, *mut Node>>::key(&raw const (*old).key_value)
                );
                MapNodeVariable::emplace::<*const Variable, *const *mut Node, *const Variable, *const *mut Node>(
                    more as *mut MapNodeVariable,
                    <KeyValue<Variable, *mut Node>>::key(&raw const (*old).key_value),
                    <KeyValue<Variable, *mut Node>>::value(&raw const (*old).key_value),
                );
            }
            MapNodeVariable::erase_k::<
                MapValueCompareNodeVoidVariable,
                Variable,
                LazySynthThreeWayComparatorNodeVariable,
            >(more as *mut MapNodeVariable, &raw const key);
            MapNodeVariable::emplace::<*mut Variable, *mut *mut Node, *mut Variable, *mut *mut Node>(
                more as *mut MapNodeVariable,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<FocusedTree<Variable, *mut Node>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<*const FocusedTree<Variable, *mut Node>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTree<Variable, *mut Node>,
            FocusedTree::<Variable, *mut Node, hash<Variable>, ZoneMap<Variable, *mut Node, less<Variable>>> {
                key_value: <KeyValue<Variable, *mut Node>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<Variable, *mut Node>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<Variable, *mut Node>>::path_mut(tree, i) =
                *array::<*const FocusedTree<Variable, *mut Node>, 32>::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<Variable, *mut Node>,
        key: *const Variable,
    ) -> *const *mut Node {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapNodeVariable::find::<(), ()>((*tree).more as *const MapNodeVariable, key);
            if eq_tree_const_iterator::<Variable, *mut Node, TreeNodeNodeVariable>(
                it,
                MapNodeVariable::end((*tree).more as *const MapNodeVariable),
            ) {
                &raw const (*this).def_value
            } else {
                &raw const (*MapConstIteratorNode::arrow(&raw const it)).second
            }
        } else if (*key).eq(*<KeyValue<Variable, *mut Node>>::key(&raw const (*tree).key_value)) {
            <KeyValue<Variable, *mut Node>>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }
}

impl<Value: Copy, Hasher: Copy> PersistentMapI32<Value, Hasher> {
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
        >: BeginWithTreeI32<Value, Hasher>,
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
        > as BeginWithTreeI32<Value, Hasher>>::begin((*this).tree, (*this).def_value)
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
        Self::with_tree(std::ptr::null::<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>(), zone, def_value)
    }

    #[inline]
    pub unsafe fn with_tree(
        tree: *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        zone: *mut Zone,
        def_value: Value,
    ) -> Self {
        Self { tree, def_value, zone, _of: std::marker::PhantomData }
    }

    pub unsafe fn find_hash(
        this: *const Self,
        hash: HashValue<i32, Value, Hasher>,
    ) -> *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                FocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path(tree, level_)
            } else {
                std::ptr::null::<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }

    pub unsafe fn find_hash_with_path(
        this: *const Self,
        hash: HashValue<i32, Value, Hasher>,
        path: *mut array<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>,
        length: *mut i32,
    ) -> *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        let mut tree = (*this).tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while matches!(hash.bitxor((*tree).key_hash).index(level_), PersistentMapBit::Left) {
                *array::<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index_mut(
                    path,
                    level_ as usize,
                ) = if level_ < map_length {
                    FocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path(tree, level_)
                } else {
                    std::ptr::null::<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
                };
                level_ = level_.wrapping_add(1);
            }
            *array::<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index_mut(
                path,
                level_ as usize,
            ) = tree;
            tree = if level_ < (*tree).length as i32 {
                FocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path(tree, level_)
            } else {
                std::ptr::null::<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *array::<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index_mut(
                    path,
                    level_ as usize,
                ) = FocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path(tree, level_);
                level_ += 1;
            }
        }
        *length = level_;
        tree
    }

    pub unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        key: *const i32,
    ) -> *const Value {
        if tree.is_null() {
            return &raw const (*this).def_value;
        }
        if !(*tree).more.is_null() {
            let it = MapPairZoneAllocator::<
                i32,
                Value,
                less<i32>,
                __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            >::find::<(), ()>(
                (*tree).more
                    as *const MapPairZoneAllocator<
                        i32,
                        Value,
                        less<i32>,
                        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
                    >,
                key,
            );
            if eq_tree_const_iterator::<i32, Value, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>(it, MapPairZoneAllocator::<i32, Value, less<i32>, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>::end((*tree).more as *const MapPairZoneAllocator<i32, Value, less<i32>, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>)) { &raw const (*this).def_value } else { &raw const (*__map_const_iterator::<__tree_const_iterator<__value_type<i32, Value>, *mut __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>>::arrow(&raw const it)).second }
        } else if *key == *KeyValue::<i32, Value, Hasher>::key(&raw const (*tree).key_value) {
            KeyValue::<i32, Value, Hasher>::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value
        }
    }

    pub unsafe fn get_child(
        tree: *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        level_: i32,
        bit: PersistentMapBit,
    ) -> *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        if (*tree).key_hash.index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            FocusedTree::<i32, Value, Hasher, ZoneMapLess<i32, Value>>::path(tree, level_)
        } else {
            std::ptr::null::<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>()
        }
    }

    pub unsafe fn find_leftmost(
        start: *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>,
        level_: *mut i32,
        path: *mut array<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>,
    ) -> *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>> {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *array::<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index_mut(
                    path,
                    *level_ as usize,
                ) = Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *array::<*const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, 32>::index_mut(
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

pub trait GetFocusedValue<Key, Value>: Sized {
    unsafe fn get_focused_value(
        this: *const Self,
        tree: *const FocusedTree<Key, Value>,
        key: *const Key,
    ) -> *const Value;
}

rt::forward!(PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> as EqNode: eq(this: *const Self, other: *const Self) -> bool = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::eq);
rt::forward!(PersistentMap<*mut Node, FieldOrElementValue> as EqNode: eq(this: *const Self, other: *const Self) -> bool = PersistentMap::<*mut Node, FieldOrElementValue>::eq);
rt::forward!(PersistentMap<Variable, *mut Node> as EqNode: eq(this: *const Self, other: *const Self) -> bool = PersistentMap::<Variable, *mut Node>::eq);

pub trait EqNode: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

pub trait BeginWithTreeI32<Value, Hasher>: Sized {
    unsafe fn begin(tree: *const FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>, def_value: Value) -> Self;
}

pub trait BeginWithTree<Key, Value, T, U>: Sized {
    unsafe fn begin(tree: *const FocusedTree<Key, Value, hash<Key>, T>, def_value: Value) -> Self;
}

impl<Value: Copy, Hasher: Copy>
    Begin<i32, Value, Hasher, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>, ZoneMapLess<i32, Value>, ()>
    for PersistentMapI32<Value, Hasher>
where
    PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    >: BeginWithTreeI32<Value, Hasher>,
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
        PersistentMapI32::<Value, Hasher>::begin(this)
    }
}

impl<Key: Copy, Value: Copy, T: Copy>
    Begin<
        Key,
        Value,
        hash<Key>,
        __tree_node<__value_type<Key, Value>, pair<Key, Value>>,
        ZoneMap<Key, Value, less<Key>>,
        T,
    > for PersistentMap<Key, Value>
where
    PersistentMapIterator<Key, Value>: BeginWithTree<Key, Value, ZoneMap<Key, Value, less<Key>>, T>,
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> PersistentMapIterator<Key, Value> {
        PersistentMap::<Key, Value>::begin::<T>(this)
    }
}

rt::forward!(PersistentMapNode as Begin<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>, hash<*mut Node>, TreeNodeNodePersistentMapNodeFieldOrElementValue, ZoneMapNodeFieldOrElementValue, ()>: begin(this: *const Self) -> PersistentMapIteratorNode = Self::begin);

impl<Value: Copy, Hasher: Copy>
    End<i32, Value, Hasher, __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>, ZoneMapLess<i32, Value>>
    for PersistentMapI32<Value, Hasher>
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
        PersistentMapI32::<Value, Hasher>::end(this)
    }
}

impl<Key: Copy, Value: Copy>
    End<Key, Value, hash<Key>, __tree_node<__value_type<Key, Value>, pair<Key, Value>>, ZoneMap<Key, Value, less<Key>>>
    for PersistentMap<Key, Value>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> PersistentMapIterator<Key, Value> { PersistentMap::<Key, Value>::end(this) }
}

rt::forward!(PersistentMapNode as End<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>, hash<*mut Node>, TreeNodeNodePersistentMapNodeFieldOrElementValue, ZoneMapNodeFieldOrElementValue>: end(this: *const Self) -> PersistentMapIteratorNode = Self::end);

#[cfg(feature = "unittests")]
pub type ZipIterableI32 = ZipIterable<i32, u32, bad_hash, PersistentMapI32<u32, bad_hash>>;

pub type ZipIterableNode =
    ZipIterable<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>, hash<*mut Node>, PersistentMapNode>;

pub trait Begin<Key, Value, Hasher, T, U, V>: Sized {
    unsafe fn begin(this: *const Self) -> PersistentMapIterator<Key, Value, Hasher, T, U>;
}

pub trait End<Key, Value, Hasher, T, U>: Sized {
    unsafe fn end(this: *const Self) -> PersistentMapIterator<Key, Value, Hasher, T, U>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MayBeUnequalPersistentMap<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> MayBeUnequalPersistentMap<PersistentMap<*mut Node, T>> {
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
pub struct FocusedTree<Key, Value, Hasher = hash<Key>, T = ZoneMap<Key, Value, less<Key>>> {
    pub key_value: KeyValue<Key, Value, Hasher>,
    /// The depth of the focused path, that is, the number of pointers stored in
    /// this structure.
    pub length: i8,
    pub key_hash: HashValue<Key, Value, Hasher>,
    /// Out-of-line storage for hash collisions.
    pub more: *const T,
    /// {path_array} has to be the last member: To store an array inline, we
    /// over-allocate memory for this structure and access memory beyond
    /// {path_array}. This corresponds to a flexible array member as defined in
    /// C99.
    pub path_array: [*const FocusedTree<Key, Value, Hasher, T>; 1],
    pub _of: std::marker::PhantomData<Hasher>,
}

pub type FocusedTreeI32 = FocusedTree<i32, i32, hash<i32>, ZoneMapLess<i32, i32>>;

#[cfg(feature = "unittests")]
pub type FocusedTreeU32 = FocusedTree<i32, u32, bad_hash, ZoneMapLess<i32, u32>>;

pub type FocusedTreeNode = FocusedTree<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    ZoneMapNodeFieldOrElementValue,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy> FocusedTree<Key, Value, Hasher, T> {
    #[inline]
    pub unsafe fn path_mut(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(core::mem::offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }

    #[inline]
    pub unsafe fn path(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(core::mem::offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashValue<Key, Value, Hasher = hash<Key>> {
    pub bits: u32,
    pub _of: std::marker::PhantomData<(Key, Value, Hasher)>,
}

impl<Key: Copy, Value: Copy, Hasher: Copy> HashValue<Key, Value, Hasher> {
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
    pub current: *const FocusedTree<Key, Value, Hasher, U>,
    pub path: array<*const FocusedTree<Key, Value, Hasher, U>, 32>,
    pub def_value: Value,
    pub _of: std::marker::PhantomData<(Hasher, T)>,
}

pub type PersistentMapIteratorI32 =
    PersistentMapIterator<i32, i32, hash<i32>, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>;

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
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).level_ = (*other).level_;
        (*this).more_iter = (*other).more_iter;
        (*this).current = (*other).current;
        (*this).path = (*other).path;
        (*this).def_value = (*other).def_value;
        this
    }
}

#[cfg(feature = "unittests")]
pub type PersistentMapIteratorU32 = PersistentMapIterator<i32, u32, bad_hash, TreeNodeU32I32, ZoneMapLess<i32, u32>>;

pub type PersistentMapIteratorNode = PersistentMapIterator<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    TreeNodeNodePersistentMapNodeFieldOrElementValue,
    ZoneMapNodeFieldOrElementValue,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapIterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> pair<Key, Value>
    where
        T: GetValue<pair<Key, Value>>,
    {
        if !(*(*this).current).more.is_null() {
            pair::<Key, Value>::from_pair_copy_2(*__map_const_iterator::<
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
        (*this).current = std::ptr::null::<FocusedTree<Key, Value, Hasher, U>>();
        (*this).def_value = def_value;
    }
}

impl<Key: Copy, Value: Copy, T: Copy>
    PersistentMapIterator<Key, Value, hash<Key>, __tree_node<__value_type<Key, Value>, pair<Key, Value>>, T>
{
    #[inline]
    pub unsafe fn deref(this: *const Self) -> pair<Key, Value> {
        if !(*(*this).current).more.is_null() {
            pair::<Key, Value>::from_pair_copy_3(__map_const_iterator::<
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
        PersistentMap<*mut Node, T>: EqNode,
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
                    >::end(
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
            while matches!((*(*this).current).key_hash.index((*this).level_), PersistentMapBit::Right)
                || (*array::<*const FocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>, 32>::index_mut(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *array::<
                *const FocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>,
                32,
            >::index_mut(&raw mut (*this).path, (*this).level_ as usize);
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
                >::begin(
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
        tree: *const FocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>,
        def_value: PersistentMap<*mut Node, T>,
    ) -> Self
    where
        V: FindLeftmost<Key, PersistentMap<*mut Node, T>, U>,
        PersistentMap<*mut Node, T>: EqNode,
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
            >::begin(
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
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                MapConstIteratorFieldInfo::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<*mut Node, CsaLoadEliminationFieldInfo, TreeNodeFieldInfo>(
                    (*this).more_iter,
                    MapFieldInfo::end((*(*this).current).more as *const MapFieldInfo),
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
                || (*array::<*const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>, 32>::index_mut(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *array::<*const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>, 32>::index_mut(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter = MapFieldInfo::begin((*(*this).current).more as *const MapFieldInfo);
            }
            if Self::deref(this).second.ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin(
        tree: *const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>,
        def_value: CsaLoadEliminationFieldInfo,
    ) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::find_leftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path,
        );
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapFieldInfo::begin((*(*i).current).more as *const MapFieldInfo);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::deref(i).second.ne(def_value) {
            Self::inc(i);
        }
        *i
    }
}

impl PersistentMapIterator<*mut Node, FieldOrElementValue> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                MapConstIteratorFieldOrElementValue::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<*mut Node, FieldOrElementValue, TreeNodeFieldOrElementValue>(
                    (*this).more_iter,
                    MapFieldOrElementValue::end((*(*this).current).more as *const MapFieldOrElementValue),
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
                || (*array::<*const FocusedTree<*mut Node, FieldOrElementValue>, 32>::index_mut(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *array::<*const FocusedTree<*mut Node, FieldOrElementValue>, 32>::index_mut(
                &raw mut (*this).path,
                (*this).level_ as usize,
            );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap::<*mut Node, FieldOrElementValue>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter =
                    MapFieldOrElementValue::begin((*(*this).current).more as *const MapFieldOrElementValue);
            }
            if Self::deref_2(this).second.ne(*Self::def_value(this)) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin(
        tree: *const FocusedTree<*mut Node, FieldOrElementValue>,
        def_value: FieldOrElementValue,
    ) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current = PersistentMap::<*mut Node, FieldOrElementValue>::find_leftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path,
        );
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapFieldOrElementValue::begin((*(*i).current).more as *const MapFieldOrElementValue);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && !Self::deref_2(i).second.ne(def_value) {
            Self::inc(i);
        }
        *i
    }
}

impl PersistentMapIterator<Variable, *mut Node> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current).more.is_null() {
                MapConstIteratorNode::inc(&raw mut (*this).more_iter);
                if ne_tree_const_iterator::<Variable, *mut Node, TreeNodeNodeVariable>(
                    (*this).more_iter,
                    MapNodeVariable::end((*(*this).current).more as *const MapNodeVariable),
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
                || (*array::<*const FocusedTree<Variable, *mut Node>, 32>::index_mut(
                    &raw mut (*this).path,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    *this = Self::end((*this).def_value);
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *array::<*const FocusedTree<Variable, *mut Node>, 32>::index_mut(
                &raw mut (*this).path,
                (*this).level_ as usize,
            );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current = PersistentMap::<Variable, *mut Node>::find_leftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path,
            );
            if !(*(*this).current).more.is_null() {
                (*this).more_iter = MapNodeVariable::begin((*(*this).current).more as *const MapNodeVariable);
            }
            if Self::deref_2(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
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
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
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
    pub unsafe fn begin(tree: *const FocusedTree<Variable, *mut Node>, def_value: *mut Node) -> Self {
        rt::local!(i = Self::construct(def_value));
        (*i).current =
            PersistentMap::<Variable, *mut Node>::find_leftmost(tree, &raw mut (*i).level_, &raw mut (*i).path);
        if !(*(*i).current).more.is_null() {
            (*i).more_iter = MapNodeVariable::begin((*(*i).current).more as *const MapNodeVariable);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::deref_2(i).second == def_value {
            Self::inc(i);
        }
        *i
    }
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapIterator<i32, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool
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
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool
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

impl PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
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
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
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

rt::forward!(PersistentMapIteratorI32 as Deref<i32, i32>: deref(this: *const Self) -> pair<i32, i32> = Self::deref_2);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapIteratorU32 as Deref<i32, u32>: deref(this: *const Self) -> pair<i32, u32> = Self::deref_2);
rt::forward!(PersistentMapIterator<*mut Node, FieldOrElementValue> as Deref<*mut Node, FieldOrElementValue>: deref(this: *const Self) -> pair<*mut Node, FieldOrElementValue> = <PersistentMapIterator<*mut Node, FieldOrElementValue>>::deref_2);
rt::forward!(PersistentMapIterator<Variable, *mut Node> as Deref<Variable, *mut Node>: deref(this: *const Self) -> pair<Variable, *mut Node> = <PersistentMapIterator<Variable, *mut Node>>::deref_2);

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

rt::forward!(PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo> as Deref<*mut Node, CsaLoadEliminationFieldInfo>: deref(this: *const Self) -> pair<*mut Node, CsaLoadEliminationFieldInfo> = <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref);

pub trait FindLeftmost<Key, Value, T>: Sized {
    unsafe fn find_leftmost(
        start: *const FocusedTree<Key, Value, hash<Key>, T>,
        level_: *mut i32,
        path: *mut array<*const FocusedTree<Key, Value, hash<Key>, T>, 32>,
    ) -> *const FocusedTree<Key, Value, hash<Key>, T>;
}

#[cfg(feature = "unittests")]
rt::forward!(PersistentMapIteratorU32 as Inc<()>: inc(this: *mut Self) -> *mut Self = Self::inc);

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
    PersistentMap<*mut Node, T>: EqNode,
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

rt::forward!(PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo> as Inc<()>: inc(this: *mut Self) -> *mut Self = <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc);
rt::forward!(PersistentMapIterator<*mut Node, FieldOrElementValue> as Inc<()>: inc(this: *mut Self) -> *mut Self = <PersistentMapIterator<*mut Node, FieldOrElementValue>>::inc);
rt::forward!(PersistentMapIterator<Variable, *mut Node> as Inc<()>: inc(this: *mut Self) -> *mut Self = <PersistentMapIterator<Variable, *mut Node>>::inc);

pub trait Deref<Key, Value>: Sized {
    unsafe fn deref(this: *const Self) -> pair<Key, Value>;
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> Eq for PersistentMapIterator<i32, Value, Hasher, T, U>
where
    Self: Deref<i32, Value>,
{
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        PersistentMapIterator::<i32, Value, Hasher, T, U>::eq(this, other)
    }
}

rt::forward!(PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> as Eq: eq(this: *const Self, other: *const Self) -> bool = <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::eq);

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

rt::forward!(PersistentMapIterator<Variable, *mut Node> as Eq: eq(this: *const Self, other: *const Self) -> bool = <PersistentMapIterator<Variable, *mut Node>>::eq);

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> Lt for PersistentMapIterator<i32, Value, Hasher, T, U>
where
    Self: Deref<i32, Value>,
{
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        PersistentMapIterator::<i32, Value, Hasher, T, U>::lt(this, other)
    }
}

rt::forward!(PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> as Lt: lt(this: *const Self, other: *const Self) -> bool = <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::lt);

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

rt::forward!(PersistentMapIterator<Variable, *mut Node> as Lt: lt(this: *const Self, other: *const Self) -> bool = <PersistentMapIterator<Variable, *mut Node>>::lt);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapIteratorI32 as BeginWithTreeI32<i32, hash<i32>>: begin(tree: *const FocusedTreeI32, def_value: i32) -> Self = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapIteratorU32 as BeginWithTreeI32<u32, bad_hash>: begin(tree: *const FocusedTreeU32, def_value: u32) -> Self = Self::begin);

impl<Key: Copy, T: Copy, U: Copy, V: Copy> BeginWithTree<Key, PersistentMap<*mut Node, T>, U, V>
    for PersistentMapIterator<
        Key,
        PersistentMap<*mut Node, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
        U,
    >
where
    V: FindLeftmost<Key, PersistentMap<*mut Node, T>, U>,
    PersistentMap<*mut Node, T>: EqNode,
{
    #[inline(always)]
    unsafe fn begin(
        tree: *const FocusedTree<Key, PersistentMap<*mut Node, T>, hash<Key>, U>,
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

rt::forward!(PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo> as BeginWithTree<*mut Node, CsaLoadEliminationFieldInfo, ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>, ()>: begin(tree: *const FocusedTree<*mut Node, CsaLoadEliminationFieldInfo>, def_value: CsaLoadEliminationFieldInfo) -> Self = <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::begin);
rt::forward!(PersistentMapIterator<*mut Node, FieldOrElementValue> as BeginWithTree<*mut Node, FieldOrElementValue, ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>, ()>: begin(tree: *const FocusedTree<*mut Node, FieldOrElementValue>, def_value: FieldOrElementValue) -> Self = <PersistentMapIterator<*mut Node, FieldOrElementValue>>::begin);
rt::forward!(PersistentMapIterator<Variable, *mut Node> as BeginWithTree<Variable, *mut Node, ZoneMap<Variable, *mut Node, less<Variable>>, ()>: begin(tree: *const FocusedTree<Variable, *mut Node>, def_value: *mut Node) -> Self = <PersistentMapIterator<Variable, *mut Node>>::begin);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct double_iterator<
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
pub type DoubleIteratorI32 = double_iterator<i32, u32, bad_hash, TreeNodeU32I32, ZoneMapLess<i32, u32>>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> double_iterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).first = (*other).first;
        (*this).second = (*other).second;
        (*this).first_current = (*other).first_current;
        (*this).second_current = (*other).second_current;
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> tuple<Key, Value, Value>
    where
        PersistentMapIterator<Key, Value, Hasher, T, U>: Deref<Key, Value>,
    {
        if (*this).first_current {
            let pair =
                <PersistentMapIterator<Key, Value, Hasher, T, U> as Deref<Key, Value>>::deref(&raw const (*this).first);
            make_tuple::<Key, Value, Value>(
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
            make_tuple::<Key, Value, Value>(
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

pub type DoubleIteratorNode = double_iterator<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    hash<*mut Node>,
    TreeNodeNodePersistentMapNodeFieldOrElementValue,
    ZoneMapNodeFieldOrElementValue,
>;

impl<Key: Copy, T: Copy, U: Copy>
    double_iterator<
        Key,
        PersistentMap<*mut Node, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
        U,
    >
{
    #[inline]
    pub unsafe fn deref_2(this: *mut Self) -> tuple<Key, PersistentMap<*mut Node, T>, PersistentMap<*mut Node, T>> {
        if (*this).first_current {
            let mut pair = PersistentMapIterator::<
                Key,
                PersistentMap<*mut Node, T>,
                hash<Key>,
                __tree_node<__value_type<Key, PersistentMap<*mut Node, T>>, pair<Key, PersistentMap<*mut Node, T>>>,
                U,
            >::deref(&raw const (*this).first);
            make_tuple_node_ref::<Key, T>(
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
            make_tuple_node::<Key, T>(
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

pub trait Inc<T>: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait Lt: Sized {
    unsafe fn lt(this: *const Self, other: *const Self) -> bool;
}

impl PersistentMap<pair<*mut Node, usize>, BranchCondition> {
    pub unsafe fn set(this: *mut Self, key: pair<*mut Node, usize>, mut new_value: BranchCondition) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut BranchCondition| {
            BranchCondition::assign_move(value, new_value);
        });
    }

    pub unsafe fn modify(this: *mut Self, mut key: pair<*mut Node, usize>, f: impl Fn(*mut BranchCondition) + Copy) {
        let key_hash = <HashValue<pair<*mut Node, usize>, BranchCondition>>::new(
            rt::zeroed!(hash<pair<*mut Node, usize>>).call_4::<*mut Node, usize>(&raw const key),
        );
        rt::local!(path, array_32_2);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapBranchCondition = std::ptr::null_mut::<ZoneMapBranchCondition>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<BranchCondition>::call(
            &mut rt::zeroed!(may_be_unequal<BranchCondition>),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && eq_node(*<KeyValue<pair<*mut Node, usize>, BranchCondition>>::key(&raw const (*old).key_value), key))
        {
            more = Zone::make_zone::<ZoneMapBranchCondition>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapBranchCondition::assign(more, (*old).more);
            } else {
                MapBranchCondition::erase_k_2(
                    more as *mut MapBranchCondition,
                    <KeyValue<pair<*mut Node, usize>, BranchCondition>>::key(&raw const (*old).key_value),
                );
                MapBranchCondition::emplace::<
                    *const pair<*mut Node, usize>,
                    *const BranchCondition,
                    *const pair<*mut Node, usize>,
                    *const BranchCondition,
                >(
                    more as *mut MapBranchCondition,
                    <KeyValue<pair<*mut Node, usize>, BranchCondition>>::key(&raw const (*old).key_value),
                    <KeyValue<pair<*mut Node, usize>, BranchCondition>>::value(&raw const (*old).key_value),
                );
            }
            MapBranchCondition::erase_k_2(more as *mut MapBranchCondition, &raw const key);
            MapBranchCondition::emplace::<
                *mut pair<*mut Node, usize>,
                *mut BranchCondition,
                *mut pair<*mut Node, usize>,
                *mut BranchCondition,
            >(more as *mut MapBranchCondition, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<pair<*mut Node, usize>, BranchCondition>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const FocusedTree<pair<*mut Node, usize>, BranchCondition>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTree<pair<*mut Node, usize>, BranchCondition>,
            FocusedTree::<
                pair<*mut Node, usize>,
                BranchCondition,
                hash<pair<*mut Node, usize>>,
                ZoneMapBranchCondition,
            > {
                key_value: <KeyValue<pair<*mut Node, usize>, BranchCondition>>::new_2(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<pair<*mut Node, usize>, BranchCondition>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<pair<*mut Node, usize>, BranchCondition>>::path_mut(tree, i) =
                *array_32_2::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

impl PersistentMap<pair<*mut Node, usize>, NodeWithType> {
    pub unsafe fn set(this: *mut Self, key: pair<*mut Node, usize>, mut new_value: NodeWithType) {
        let new_value = &raw mut new_value;
        Self::modify(this, key, move |value: *mut NodeWithType| {
            *value = *new_value;
        });
    }

    pub unsafe fn modify(this: *mut Self, mut key: pair<*mut Node, usize>, f: impl Fn(*mut NodeWithType) + Copy) {
        let key_hash = <HashValue<pair<*mut Node, usize>, NodeWithType>>::new(
            rt::zeroed!(hash<pair<*mut Node, usize>>).call_4::<*mut Node, usize>(&raw const key),
        );
        rt::local!(path, array_32_3);
        let mut length: i32 = 0;
        let old = Self::find_hash_with_path(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMapNodeWithType = std::ptr::null_mut::<ZoneMapNodeWithType>();
        let old_value = Self::get_focused_value(this, old, &raw const key);
        let mut new_value = *old_value;
        f(&raw mut new_value);
        if !may_be_unequal::<NodeWithType>::call(
            &mut rt::zeroed!(may_be_unequal<NodeWithType>),
            old_value,
            &raw const new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && eq_node(*<KeyValue<pair<*mut Node, usize>, NodeWithType>>::key(&raw const (*old).key_value), key))
        {
            more = Zone::make_zone::<ZoneMapNodeWithType>((*this).zone, (*this).zone);
            if !(*old).more.is_null() {
                ZoneMapNodeWithType::assign(more, (*old).more);
            } else {
                MapNodeWithType::erase_k_2(
                    more as *mut MapNodeWithType,
                    <KeyValue<pair<*mut Node, usize>, NodeWithType>>::key(&raw const (*old).key_value),
                );
                MapNodeWithType::emplace::<
                    *const pair<*mut Node, usize>,
                    *const NodeWithType,
                    *const pair<*mut Node, usize>,
                    *const NodeWithType,
                >(
                    more as *mut MapNodeWithType,
                    <KeyValue<pair<*mut Node, usize>, NodeWithType>>::key(&raw const (*old).key_value),
                    <KeyValue<pair<*mut Node, usize>, NodeWithType>>::value(&raw const (*old).key_value),
                );
            }
            MapNodeWithType::erase_k_2(more as *mut MapNodeWithType, &raw const key);
            MapNodeWithType::emplace::<
                *mut pair<*mut Node, usize>,
                *mut NodeWithType,
                *mut pair<*mut Node, usize>,
                *mut NodeWithType,
            >(more as *mut MapNodeWithType, &raw mut key, &raw mut new_value);
        }
        let size: usize = size_of::<FocusedTree<pair<*mut Node, usize>, NodeWithType>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const FocusedTree<pair<*mut Node, usize>, NodeWithType>>()),
        );
        let tree = rt::new_at(
            Zone::allocate((*this).zone, size) as *mut FocusedTree<pair<*mut Node, usize>, NodeWithType>,
            FocusedTree::<pair<*mut Node, usize>, NodeWithType, hash<pair<*mut Node, usize>>, ZoneMapNodeWithType> {
                key_value: <KeyValue<pair<*mut Node, usize>, NodeWithType>>::new_2(key, &raw mut new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<FocusedTree<pair<*mut Node, usize>, NodeWithType>>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *<FocusedTree<pair<*mut Node, usize>, NodeWithType>>::path_mut(tree, i) =
                *array_32_3::index_mut(path, i as usize);
            i += 1;
        }
        *this = Self::with_tree(tree, (*this).zone, (*this).def_value);
    }
}

rt::forward!(PersistentMap<pair<*mut Node, usize>, BranchCondition> as Set<BranchCondition>: set(this: *mut Self, key: pair<*mut Node, usize>, new_value: BranchCondition) = PersistentMap::<pair<*mut Node, usize>, BranchCondition>::set);
rt::forward!(PersistentMap<pair<*mut Node, usize>, NodeWithType> as Set<NodeWithType>: set(this: *mut Self, key: pair<*mut Node, usize>, new_value: NodeWithType) = PersistentMap::<pair<*mut Node, usize>, NodeWithType>::set);
rt::forward!(PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> as GetFocusedValue<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: get_focused_value(this: *const Self, tree: *const FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>, key: *const u32) -> *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo> = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_focused_value);
rt::forward!(PersistentMap<Variable, *mut Node> as GetFocusedValue<Variable, *mut Node>: get_focused_value(this: *const Self, tree: *const FocusedTree<Variable, *mut Node>, key: *const Variable) -> *const *mut Node = PersistentMap::<Variable, *mut Node>::get_focused_value);

impl<Key: Copy, Value: Copy> FindLeftmost<Key, Value, ZoneMap<Key, Value, less<Key>>> for PersistentMap<Key, Value> {
    #[inline(always)]
    unsafe fn find_leftmost(
        start: *const FocusedTree<Key, Value>,
        level_: *mut i32,
        path: *mut array<*const FocusedTree<Key, Value>, 32>,
    ) -> *const FocusedTree<Key, Value> {
        PersistentMap::<Key, Value>::find_leftmost(start, level_, path)
    }
}

rt::forward!(PersistentMapNode as FindLeftmost<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>, ZoneMapNodeFieldOrElementValue>: find_leftmost(start: *const FocusedTreeNode, level_: *mut i32, path: *mut array<*const FocusedTreeNode, 32>) -> *const FocusedTreeNode = Self::find_leftmost);
