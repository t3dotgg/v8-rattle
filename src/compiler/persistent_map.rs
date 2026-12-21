// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use std::marker::PhantomData;
use crate::lib::array::{array, array_32, array_32_4, array_32_5};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    MapNodePersistentMapNodeFieldInfo, MapPairZoneAllocator, __map_const_iterator, __map_value_compare,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::unique_ptr_2;
use crate::lib::tree::{
    CopyConstructTree, FindEqualAstRawString, TreeNodeI32I32ValueType,
    TreeNodeNodePersistentMapNodeFieldOrElementValue, TreeNodeU32I32, __tree_2, __tree_const_iterator, __tree_node,
    __tree_node_2, __tree_node_destructor,
};
use crate::lib::tuple::{make_tuple_with_3_args, tuple};
use crate::lib::utility::pair;
use crate::opaque::__value_type;
use crate::src::base::hashing::{HashValueWithId, hash};
use crate::src::base::iterator::New;
use crate::src::base::logging::unreachable;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::node::Node;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::copies::lib::utility::eq_node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneMap, ZoneMapLess, ZoneMapNodeFieldInfo, ZoneMapNodeFieldOrElementValue};
use crate::test_::unittests::compiler::persistent_unittest::{
    PersistentMapTestForEachDifferenceTestTestBodyBadHash, PersistentMapTestIterationOrderTestTestBodyBadHash,
    PersistentMapTestZipTestTestBodyBadHash,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// A fast and possibly incomplete equality check. If it returns false, the
/// values are certainly not equal, otherwise we do not know. The template is
/// intended to be specialized for types with expensive equality checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl may_be_unequal<BranchCondition> {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<BranchCondition>, b: Ptr<BranchCondition>) -> bool { (*a).ne(b) }
}

impl may_be_unequal<CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn call(&self, a: CsaLoadEliminationFieldInfo, b: CsaLoadEliminationFieldInfo) -> bool { a.ne(b) }
}

impl may_be_unequal<Ptr<Node>> {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<Node>, b: Ptr<Node>) -> bool { a != b }
}

impl may_be_unequal<NodeWithType> {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<NodeWithType>, b: Ptr<NodeWithType>) -> bool { (*a).ne(b) }
}

impl may_be_unequal<FieldOrElementValue> {
    #[inline]
    pub unsafe fn call(&self, a: FieldOrElementValue, b: FieldOrElementValue) -> bool { a.ne(b) }
}

rt::forward!(may_be_unequal<BranchCondition> as Call<BranchCondition>: call(&self, a: Ptr<BranchCondition>, b: Ptr<BranchCondition>) -> bool = Self::call);
rt::forward!(may_be_unequal<CsaLoadEliminationFieldInfo> as CallFieldInfo<CsaLoadEliminationFieldInfo>: call(&self, a: CsaLoadEliminationFieldInfo, b: CsaLoadEliminationFieldInfo) -> bool = Self::call);
rt::forward!(may_be_unequal<NodeWithType> as Call<NodeWithType>: call(&self, a: Ptr<NodeWithType>, b: Ptr<NodeWithType>) -> bool = Self::call);
rt::forward!(may_be_unequal<FieldOrElementValue> as CallFieldInfo<FieldOrElementValue>: call(&self, a: FieldOrElementValue, b: FieldOrElementValue) -> bool = Self::call);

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
/// - ForEachDifference, equality check: O(n), but what the maps share since one
///   was a copy of the other is skipped, so O(d log n) for d changes since then
/// TODO(turbofan): Cache map transitions to avoid re-allocation of the same map.
/// TODO(turbofan): Implement an O(1) equality check based on hash consing or
///              something similar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapI32<Value, Hasher = hash<Value>> {
    pub tree: Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>,
    pub def_value: Value,
    pub zone: Ptr<Zone>,
    pub _of: PhantomData<Hasher>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap<Key, Value> {
    pub tree: Ptr<FocusedTree<Key, Value>>,
    pub def_value: Value,
    pub zone: Ptr<Zone>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapNode {
    pub tree: Ptr<FocusedTreeNode>,
    pub def_value: PersistentMap<Ptr<Node>, FieldOrElementValue>,
    pub zone: Ptr<Zone>,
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
    pub _of: PhantomData<Hasher>,
}

rt::derives!([Key: Copy, Value: Copy, Hasher: Copy] KeyValue<Key, Value, Hasher>, base: pair<Key, Value>);

impl<Key: Copy, Value: Copy, Hasher: Copy> KeyValue<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn key(&self) -> Ptr<Key> { self.first.p() }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<Value> { self.second.p() }

    #[inline]
    pub unsafe fn new<T: Copy>(p1: Key, p2: T) -> Self
    where
        pair<Key, Value>: New<Key, T, Key, Value>,
    {
        Self { base: <pair<Key, Value> as New<Key, T, Key, Value>>::new(p1, p2), _of: PhantomData }
    }
}

/// An iterable to iterate over the two maps in lockstep.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZipIterable<Value, Hasher> {
    pub a: PersistentMapI32<Value, Hasher>,
    pub b: PersistentMapI32<Value, Hasher>,
    pub _of: PhantomData<Hasher>,
}

impl<Value: Copy, Hasher: Copy> ZipIterable<Value, Hasher> {
    #[inline]
    pub unsafe fn begin(&self) -> double_iterator<Value, Hasher>
    where
        PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >: Deref<i32, Value> + BeginI32<Value, Hasher>,
    {
        rt::local!(v = double_iterator::<Value, Hasher>::construct(self.a.begin(), self.b.begin()));
        *v
    }

    #[inline]
    pub unsafe fn end(&self) -> double_iterator<Value, Hasher>
    where
        PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >: Deref<i32, Value>,
    {
        rt::local!(v = double_iterator::<Value, Hasher>::construct(self.a.end(), self.b.end()));
        *v
    }
}

/// The order in which the iterators produce the keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationOrder<Key, Value, Hasher = hash<Key>> {
    pub _empty: u8,
    pub _of: PhantomData<(Key, Value, Hasher)>,
}

impl IterationOrder<Variable, Ptr<Node>> {
    #[inline]
    pub unsafe fn call(self, a: Ptr<Variable>, b: Ptr<Variable>) -> bool {
        let hash_a = <HashValue<Variable, Ptr<Node>>>::new(rt::zeroed!(hash<Variable>).call(*a));
        let hash_b = <HashValue<Variable, Ptr<Node>>>::new(rt::zeroed!(hash<Variable>).call(*b));
        if hash_a.eq(hash_b) { (*a).lt(*b) } else { hash_a.lt(hash_b) }
    }
}

pub const HASH_BITS: usize = 32;

impl PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>> {
    #[inline]
    pub unsafe fn get(&self, key: Ptr<i32>) -> Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>> {
        let key_hash =
            <HashValue<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>::new(rt::zeroed!(hash<i32>).call_i32(*key));
        let tree = self.find_hash(key_hash);
        self.get_focused_value(tree, key)
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn modify(&self, mut key: i32, f: impl Fn(Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>) + Copy) {
        let key_hash =
            <HashValue<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>::new(rt::zeroed!(hash<i32>).call_i32(key));
        rt::local!(path, array_32);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(MayBeUnequalPersistentMap<PersistentMap<Ptr<Node>, FieldOrElementValue>>))
            .call(old_value, new_value.p())
        {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self.zone.make_zone_map::<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>, less<i32>>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_2(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace_ref_2(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTree<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<Ptr<FocusedTree<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>>()),
        );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTree<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>(),
            FocusedTree::<
                i32,
                PersistentMap<Ptr<Node>, FieldOrElementValue>,
                hash<i32>,
                ZoneMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
            > {
                key_value: <KeyValue<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>::new(key, new_value.p()),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }

    /// Load value from the leaf node on the focused path of {tree}.
    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTree<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>,
        key: Ptr<i32>,
    ) -> Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>> {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.second.p() }
        } else if *key == *tree.key_value.key() {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }
}

impl<Value: Copy> PersistentMap<pair<Ptr<Node>, usize>, Value> {
    #[inline]
    pub unsafe fn get(&self, key: Ptr<pair<Ptr<Node>, usize>>) -> Ptr<Value> {
        let key_hash = <HashValue<pair<Ptr<Node>, usize>, Value>>::new(
            rt::zeroed!(hash<pair<Ptr<Node>, usize>>).call_4::<Ptr<Node>, usize>(key),
        );
        let tree = self.find_hash(key_hash);
        self.get_focused_value(tree, key)
    }

    pub unsafe fn modify(&self, mut key: pair<Ptr<Node>, usize>, f: impl Fn(Ptr<Value>) + Copy)
    where
        unique_ptr_2<
            __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
                >,
            >,
        >: rt::Destroy,
        may_be_unequal<Value>: Call<Value>,
        __tree_2<
            __value_type<pair<Ptr<Node>, usize>, Value>,
            __map_value_compare<
                pair<Ptr<Node>, usize>,
                pair<pair<Ptr<Node>, usize>, Value>,
                less<pair<Ptr<Node>, usize>>,
            >,
            ZoneAllocator<pair<pair<Ptr<Node>, usize>, Value>>,
            ZoneAllocator<
                __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
            >,
        >: CopyConstructTree<
                __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
            > + FindEqualAstRawString<pair<pair<Ptr<Node>, usize>, Value>>,
        pair<pair<Ptr<Node>, usize>, Value>: New<pair<Ptr<Node>, usize>, Ptr<Value>, Ptr<pair<Ptr<Node>, usize>>, Ptr<Value>>
            + New<pair<Ptr<Node>, usize>, Ptr<Value>, pair<Ptr<Node>, usize>, Value>,
    {
        let key_hash = <HashValue<pair<Ptr<Node>, usize>, Value>>::new(
            rt::zeroed!(hash<pair<Ptr<Node>, usize>>).call_4::<Ptr<Node>, usize>(key.p()),
        );
        rt::local!(path, array<Ptr<FocusedTree<pair<Ptr<Node>, usize>, Value>>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMap<pair<Ptr<Node>, usize>, Value, less<pair<Ptr<Node>, usize>>>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !<may_be_unequal<Value> as Call<Value>>::call(
            &Ptr::to(&mut rt::zeroed::<may_be_unequal<Value>>()),
            old_value,
            new_value.p(),
        ) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && eq_node(*old.key_value.key(), key)) {
            more = self.zone.make_zone_map::<pair<Ptr<Node>, usize>, Value, less<pair<Ptr<Node>, usize>>>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                MapPairZoneAllocator::<
                    pair<Ptr<Node>, usize>,
                    Value,
                    less<pair<Ptr<Node>, usize>>,
                    __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
                >::erase_value(&more, old.key_value.key());
                MapPairZoneAllocator::<
                    pair<Ptr<Node>, usize>,
                    Value,
                    less<pair<Ptr<Node>, usize>>,
                    __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
                >::emplace_2(&more, old.key_value.key(), old.key_value.value());
            }
            MapPairZoneAllocator::<
                pair<Ptr<Node>, usize>,
                Value,
                less<pair<Ptr<Node>, usize>>,
                __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
            >::erase_value(&more, key.p());
            MapPairZoneAllocator::<
                pair<Ptr<Node>, usize>,
                Value,
                less<pair<Ptr<Node>, usize>>,
                __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
            >::emplace_ref_2(&more, key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTree<pair<Ptr<Node>, usize>, Value>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<Ptr<FocusedTree<pair<Ptr<Node>, usize>, Value>>>()),
        );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTree<pair<Ptr<Node>, usize>, Value>>(),
            FocusedTree::<
                pair<Ptr<Node>, usize>,
                Value,
                hash<pair<Ptr<Node>, usize>>,
                ZoneMap<pair<Ptr<Node>, usize>, Value, less<pair<Ptr<Node>, usize>>>,
            > {
                key_value: <KeyValue<pair<Ptr<Node>, usize>, Value>>::new::<Ptr<Value>>(key, new_value.p()),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }

    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTree<pair<Ptr<Node>, usize>, Value>>,
        key: Ptr<pair<Ptr<Node>, usize>>,
    ) -> Ptr<Value> {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.arrow().second.p() }
        } else if eq_node(*key, *tree.key_value.key()) {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }
}

impl<Key: Copy, Value: Copy> PersistentMap<Key, Value> {
    #[inline]
    pub unsafe fn get_2(&self, key: Ptr<Key>) -> Ptr<Value>
    where
        Key: HashValueWithId,
        Self: GetFocusedValue<Key, Value>,
    {
        let key_hash = <HashValue<Key, Value>>::new(rt::zeroed::<hash<Key>>().call(*key));
        let tree = self.find_hash(key_hash);
        <Self as GetFocusedValue<Key, Value>>::get_focused_value(self, tree, key)
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool
    where
        Self: Eq,
    {
        !<Self as Eq>::eq(self, other)
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(&self) -> PersistentMapIterator<Key, Value>
    where
        PersistentMapIterator<Key, Value>: Begin<Key, Value, ZoneMap<Key, Value, less<Key>>, T>,
    {
        if self.tree.is_null() {
            return self.end();
        }
        <PersistentMapIterator<Key, Value> as Begin<Key, Value, ZoneMap<Key, Value, less<Key>>, T>>::begin(
            self.tree,
            self.def_value,
        )
    }

    #[inline]
    pub unsafe fn end(&self) -> PersistentMapIterator<Key, Value> { PersistentMapIterator::end(self.def_value) }

    /// Calls {f} with each key that has different values in the two maps and with
    /// both values, in the order of the hash values. {f} returns whether to go on.
    /// Returns false if it was stopped by {f}.
    #[inline]
    // DCHECK(!(def_value != other.def_value));
    pub unsafe fn for_each_difference<T: Copy, U: Copy>(
        &self,
        other: Ptr<Self>,
        f: impl Fn(T, Ptr<U>, Ptr<U>) -> bool + Copy,
    ) -> bool
    where
        Self: ForEachDifference<Key, Value, T, U>,
    {
        <Self as ForEachDifference<Key, Value, T, U>>::for_each_difference(self, self.tree, other.tree, 0, f)
    }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, def_value: Value) -> Self { Self::with_tree(Ptr::null(), zone, def_value) }

    #[inline]
    pub unsafe fn with_tree(tree: Ptr<FocusedTree<Key, Value>>, zone: Ptr<Zone>, def_value: Value) -> Self {
        Self { tree, def_value, zone }
    }

    /// Add or overwrite an existing key-value pair.
    pub unsafe fn set(&self, key: Key, mut new_value: Value)
    where
        Self: Modify<Key, Value>,
    {
        <Self as Modify<Key, Value>>::modify(self, key, {
            let new_value = new_value.p();
            move |value: Ptr<Value>| {
                *value.m() = *new_value;
            }
        });
    }

    /// Find the {FocusedTree} that contains a key-value pair with key hash {hash}.
    pub unsafe fn find_hash(&self, hash: HashValue<Key, Value>) -> Ptr<FocusedTree<Key, Value>> {
        let mut tree = self.tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne(tree.key_hash) {
            while matches!(hash.bitxor(tree.key_hash).index(level_), PersistentMapBit::Left) {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < tree.length as i32 { tree.path(level_) } else { Ptr::null() };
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
        &self,
        hash: HashValue<Key, Value>,
        path: Ptr<array<Ptr<FocusedTree<Key, Value>>, 32>>,
        length: Ptr<i32>,
    ) -> Ptr<FocusedTree<Key, Value>> {
        let mut tree = self.tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne(tree.key_hash) {
            let map_length = tree.length as i32;
            while matches!(hash.bitxor(tree.key_hash).index(level_), PersistentMapBit::Left) {
                *path.index_mut(level_ as usize).m() =
                    if level_ < map_length { tree.path(level_) } else { Ptr::null() };
                level_ = level_.wrapping_add(1);
            }
            *path.index_mut(level_ as usize).m() = tree;
            tree = if level_ < tree.length as i32 { tree.path(level_) } else { Ptr::null() };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < tree.length as i32 {
                *path.index_mut(level_ as usize).m() = tree.path(level_);
                level_ += 1;
            }
        }
        *length.m() = level_;
        tree
    }

    /// Return the {FocusedTree} representing the left (bit==kLeft) or right
    /// (bit==kRight) child of the node on the path of {tree} at tree level
    /// {level}.
    pub unsafe fn get_child(
        tree: Ptr<FocusedTree<Key, Value>>,
        level_: i32,
        bit: PersistentMapBit,
    ) -> Ptr<FocusedTree<Key, Value>> {
        if tree.key_hash.index(level_) == bit {
            tree
        } else if level_ < tree.length as i32 {
            tree.path(level_)
        } else {
            Ptr::null()
        }
    }

    /// Find the leftmost path in the tree, starting at the node at tree level
    /// {level} on the path of {start}. Output the level of the leaf to {level} and
    /// the path to {path}.
    pub unsafe fn find_leftmost(
        start: Ptr<FocusedTree<Key, Value>>,
        level_: Ptr<i32>,
        path: Ptr<array<Ptr<FocusedTree<Key, Value>>, 32>>,
    ) -> Ptr<FocusedTree<Key, Value>> {
        let mut current = start;
        while *level_ < current.length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *path.index_mut(*level_ as usize).m() = Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_.m() = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *path.index_mut(*level_ as usize).m() = Self::get_child(current, *level_, PersistentMapBit::Left);
                    current = right_child;
                    *level_.m() = (*level_).wrapping_add(1);
                } else {
                    unreachable!();
                }
            }
        }
        current
    }
}

impl<Value: Copy> PersistentMap<Ptr<Node>, Value> {
    #[inline]
    pub unsafe fn get(&self, key: Ptr<Ptr<Node>>) -> Ptr<Value> {
        let key_hash = <HashValue<Ptr<Node>, Value>>::new(rt::zeroed!(hash<Ptr<Node>>).call_2(*key));
        let tree = self.find_hash(key_hash);
        self.get_focused_value(tree, key)
    }

    pub unsafe fn modify(&self, mut key: Ptr<Node>, f: impl Fn(Ptr<Value>) + Copy)
    where
        unique_ptr_2<
            __tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>>>,
        >: rt::Destroy,
        may_be_unequal<Value>: CallFieldInfo<Value>,
        __tree_2<
            __value_type<Ptr<Node>, Value>,
            __map_value_compare<Ptr<Node>, pair<Ptr<Node>, Value>, less<Ptr<Node>>>,
            ZoneAllocator<pair<Ptr<Node>, Value>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>>,
        >: CopyConstructTree<__tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>>,
        pair<Ptr<Node>, Value>:
            New<Ptr<Node>, Value, Ptr<Ptr<Node>>, Ptr<Value>> + New<Ptr<Node>, Value, Ptr<Node>, Value>,
    {
        let key_hash = <HashValue<Ptr<Node>, Value>>::new(rt::zeroed!(hash<Ptr<Node>>).call_2(key));
        rt::local!(path, array<Ptr<FocusedTree<Ptr<Node>, Value>>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMap<Ptr<Node>, Value, less<Ptr<Node>>>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !<may_be_unequal<Value> as CallFieldInfo<Value>>::call(
            &Ptr::to(&mut rt::zeroed::<may_be_unequal<Value>>()),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self.zone.make_zone_map::<Ptr<Node>, Value, less<Ptr<Node>>>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_3(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace_ref(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTree<Ptr<Node>, Value>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<Ptr<FocusedTree<Ptr<Node>, Value>>>()),
        );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTree<Ptr<Node>, Value>>(),
            FocusedTree::<Ptr<Node>, Value, hash<Ptr<Node>>, ZoneMap<Ptr<Node>, Value, less<Ptr<Node>>>> {
                key_value: <KeyValue<Ptr<Node>, Value>>::new::<Value>(key, new_value),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }

    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTree<Ptr<Node>, Value>>,
        key: Ptr<Ptr<Node>>,
    ) -> Ptr<Value> {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.arrow().second.p() }
        } else if *key == *tree.key_value.key() {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }
}

impl<Key: Copy, T: Copy> PersistentMap<Key, PersistentMap<Ptr<Node>, T>> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool
    where
        PersistentMap<Ptr<Node>, T>: Eq,
        Self: GetFocusedValue<Key, PersistentMap<Ptr<Node>, T>>,
    {
        if self.tree == other.tree {
            return true;
        }
        if self.def_value.ne(other.def_value.p()) {
            return false;
        }
        self.for_each_difference::<Ptr<Key>, PersistentMap<Ptr<Node>, T>>(
            other,
            |_: Ptr<Key>, _: Ptr<PersistentMap<Ptr<Node>, T>>, _: Ptr<PersistentMap<Ptr<Node>, T>>| -> bool { false },
        )
    }

    /// {ForEachDifference} for the nodes at tree level {level} on the paths of {a}
    /// and {b}. {nullptr} stands for an empty tree.
    pub unsafe fn for_each_difference_focused_tree(
        &self,
        a: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>>>,
        b: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>>>,
        level_: i32,
        f: impl Fn(Ptr<Key>, Ptr<PersistentMap<Ptr<Node>, T>>, Ptr<PersistentMap<Ptr<Node>, T>>) -> bool + Copy,
    ) -> bool
    where
        Self: GetFocusedValue<Key, PersistentMap<Ptr<Node>, T>>,
        PersistentMap<Ptr<Node>, T>: Eq,
    {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value = ForEachDifferenceClosure::<
            Key,
            PersistentMap<Ptr<Node>, T>,
            hash<Key>,
            PersistentMap<Key, PersistentMap<Ptr<Node>, T>>,
        > {
            this_: self.p(),
            _of: PhantomData,
        };
        for_each_value.call(a, move |key: Ptr<Key>, value_a: Ptr<PersistentMap<Ptr<Node>, T>>| -> bool {
            let value_b = <Self as GetFocusedValue<Key, PersistentMap<Ptr<Node>, T>>>::get_focused_value(self, b, key);
            !(*value_a).ne(value_b) || f(key, value_a, value_b)
        }) && for_each_value.call(b, move |key: Ptr<Key>, value_b: Ptr<PersistentMap<Ptr<Node>, T>>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = <Self as GetFocusedValue<Key, PersistentMap<Ptr<Node>, T>>>::get_focused_value(self, a, key);
            (*value_a).ne(self.def_value.p()) || f(key, value_a, value_b)
        })
    }
}

impl PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.tree == other.tree {
            return true;
        }
        if self.def_value.ne(other.def_value) {
            return false;
        }
        self.for_each_difference::<Ptr<Ptr<Node>>, CsaLoadEliminationFieldInfo>(
            other,
            |_: Ptr<Ptr<Node>>, _: Ptr<CsaLoadEliminationFieldInfo>, _: Ptr<CsaLoadEliminationFieldInfo>| -> bool {
                false
            },
        )
    }

    pub unsafe fn set_2(&self, key: Ptr<Node>, mut new_value: CsaLoadEliminationFieldInfo) {
        self.modify(key, {
            let new_value = new_value.p();
            move |value: Ptr<CsaLoadEliminationFieldInfo>| {
                value.assign_move(new_value);
            }
        });
    }

    pub unsafe fn for_each_difference_focused_tree(
        &self,
        a: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
        b: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
        level_: i32,
        f: impl Fn(Ptr<Ptr<Node>>, Ptr<CsaLoadEliminationFieldInfo>, Ptr<CsaLoadEliminationFieldInfo>) -> bool + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value = ForEachDifferenceClosure::<
            Ptr<Node>,
            CsaLoadEliminationFieldInfo,
            hash<Ptr<Node>>,
            PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>,
        > {
            this_: self.p(),
            _of: PhantomData,
        };
        for_each_value.call(a, move |key: Ptr<Ptr<Node>>, value_a: Ptr<CsaLoadEliminationFieldInfo>| -> bool {
            let value_b = self.get_focused_value(b, key);
            !(*value_a).ne(*value_b) || f(key, value_a, value_b)
        }) && for_each_value.call(b, move |key: Ptr<Ptr<Node>>, value_b: Ptr<CsaLoadEliminationFieldInfo>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = self.get_focused_value(a, key);
            (*value_a).ne(self.def_value) || f(key, value_a, value_b)
        })
    }
}

impl PersistentMapNode {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.tree == other.tree {
            return true;
        }
        if self.def_value.ne(other.def_value.p()) {
            return false;
        }
        self.for_each_difference(
            other,
            |_: Ptr<Ptr<Node>>,
             _: Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>,
             _: Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>|
             -> bool { false },
        )
    }

    #[inline]
    pub unsafe fn begin(&self) -> PersistentMapIteratorNode {
        if self.tree.is_null() {
            return self.end();
        }
        PersistentMapIteratorNode::begin::<Self>(self.tree, self.def_value)
    }

    #[inline]
    pub unsafe fn end(&self) -> PersistentMapIteratorNode { PersistentMapIteratorNode::end(self.def_value) }

    #[inline]
    // DCHECK(!(def_value != other.def_value));
    pub unsafe fn for_each_difference(
        &self,
        other: Ptr<Self>,
        f: impl Fn(
            Ptr<Ptr<Node>>,
            Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>,
            Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>,
        ) -> bool
        + Copy,
    ) -> bool {
        self.for_each_difference_focused_tree(self.tree, other.tree, 0, f)
    }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, def_value: PersistentMap<Ptr<Node>, FieldOrElementValue>) -> Self {
        Self::with_tree(Ptr::null(), zone, def_value)
    }

    #[inline]
    pub unsafe fn with_tree(
        tree: Ptr<FocusedTreeNode>,
        zone: Ptr<Zone>,
        def_value: PersistentMap<Ptr<Node>, FieldOrElementValue>,
    ) -> Self {
        Self { tree, def_value, zone }
    }

    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTreeNode>,
        key: Ptr<Ptr<Node>>,
    ) -> Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>> {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.second.p() }
        } else if *key == *tree.key_value.key() {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }

    pub unsafe fn get_child(tree: Ptr<FocusedTreeNode>, level_: i32, bit: PersistentMapBit) -> Ptr<FocusedTreeNode> {
        if tree.key_hash.index(level_) == bit {
            tree
        } else if level_ < tree.length as i32 {
            tree.path(level_)
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn find_leftmost(
        start: Ptr<FocusedTreeNode>,
        level_: Ptr<i32>,
        path: Ptr<array<Ptr<FocusedTreeNode>, 32>>,
    ) -> Ptr<FocusedTreeNode> {
        let mut current = start;
        while *level_ < current.length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *path.index_mut(*level_ as usize).m() = Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_.m() = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *path.index_mut(*level_ as usize).m() = Self::get_child(current, *level_, PersistentMapBit::Left);
                    current = right_child;
                    *level_.m() = (*level_).wrapping_add(1);
                } else {
                    unreachable!();
                }
            }
        }
        current
    }

    pub unsafe fn for_each_difference_focused_tree(
        &self,
        a: Ptr<FocusedTreeNode>,
        b: Ptr<FocusedTreeNode>,
        level_: i32,
        f: impl Fn(
            Ptr<Ptr<Node>>,
            Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>,
            Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>,
        ) -> bool
        + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value = ForEachDifferenceClosureNode { this_: self.p(), _of: PhantomData };
        for_each_value.call(
            a,
            move |key: Ptr<Ptr<Node>>, value_a: Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>| -> bool {
                let value_b = self.get_focused_value(b, key);
                !(*value_a).ne(value_b) || f(key, value_a, value_b)
            },
        ) && for_each_value.call(
            b,
            move |key: Ptr<Ptr<Node>>, value_b: Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>| -> bool {
                // The keys with a value in {a} had their turn above.
                let value_a = self.get_focused_value(a, key);
                (*value_a).ne(self.def_value.p()) || f(key, value_a, value_b)
            },
        )
    }
}

impl PersistentMap<Ptr<Node>, FieldOrElementValue> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.tree == other.tree {
            return true;
        }
        if self.def_value.ne(other.def_value) {
            return false;
        }
        self.for_each_difference::<Ptr<Ptr<Node>>, FieldOrElementValue>(
            other,
            |_: Ptr<Ptr<Node>>, _: Ptr<FieldOrElementValue>, _: Ptr<FieldOrElementValue>| -> bool { false },
        )
    }

    pub unsafe fn for_each_difference_focused_tree(
        &self,
        a: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>,
        b: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>,
        level_: i32,
        f: impl Fn(Ptr<Ptr<Node>>, Ptr<FieldOrElementValue>, Ptr<FieldOrElementValue>) -> bool + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value = ForEachDifferenceClosure::<
            Ptr<Node>,
            FieldOrElementValue,
            hash<Ptr<Node>>,
            PersistentMap<Ptr<Node>, FieldOrElementValue>,
        > {
            this_: self.p(),
            _of: PhantomData,
        };
        for_each_value.call(a, move |key: Ptr<Ptr<Node>>, value_a: Ptr<FieldOrElementValue>| -> bool {
            let value_b = self.get_focused_value(b, key);
            !(*value_a).ne(*value_b) || f(key, value_a, value_b)
        }) && for_each_value.call(b, move |key: Ptr<Ptr<Node>>, value_b: Ptr<FieldOrElementValue>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = self.get_focused_value(a, key);
            (*value_a).ne(self.def_value) || f(key, value_a, value_b)
        })
    }
}

impl PersistentMap<Variable, Ptr<Node>> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.tree == other.tree {
            return true;
        }
        if self.def_value != other.def_value {
            return false;
        }
        self.for_each_difference::<Ptr<Variable>, Ptr<Node>>(
            other,
            |_: Ptr<Variable>, _: Ptr<Ptr<Node>>, _: Ptr<Ptr<Node>>| -> bool { false },
        )
    }

    pub unsafe fn modify(&self, mut key: Variable, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
        let key_hash = <HashValue<Variable, Ptr<Node>>>::new(rt::zeroed!(hash<Variable>).call(key));
        rt::local!(path, array<Ptr<FocusedTree<Variable, Ptr<Node>>>, 32>);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMap<Variable, Ptr<Node>, less<Variable>>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(may_be_unequal<Ptr<Node>>)).call(*old_value, new_value) {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && (*old.key_value.key()).eq(key)) {
            more = self.zone.make_zone_map::<Variable, Ptr<Node>, less<Variable>>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_3(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace_ref(key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTree<Variable, Ptr<Node>>>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<Ptr<FocusedTree<Variable, Ptr<Node>>>>()),
        );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTree<Variable, Ptr<Node>>>(),
            FocusedTree::<Variable, Ptr<Node>, hash<Variable>, ZoneMap<Variable, Ptr<Node>, less<Variable>>> {
                key_value: <KeyValue<Variable, Ptr<Node>>>::new(key, new_value),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }

    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        key: Ptr<Variable>,
    ) -> Ptr<Ptr<Node>> {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.arrow().second.p() }
        } else if (*key).eq(*tree.key_value.key()) {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }

    pub unsafe fn for_each_difference_focused_tree(
        &self,
        a: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        b: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        level_: i32,
        f: impl Fn(Variable, Ptr<Node>, Ptr<Node>) -> bool + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value =
            ForEachDifferenceClosure::<Variable, Ptr<Node>, hash<Variable>, PersistentMap<Variable, Ptr<Node>>> {
                this_: self.p(),
                _of: PhantomData,
            };
        for_each_value.call_variable(a, move |key: Ptr<Variable>, value_a: Ptr<Node>| -> bool {
            let value_b = self.get_focused_value(b, key);
            value_a == *value_b || f(*key, value_a, *value_b)
        }) && for_each_value.call(b, move |key: Ptr<Variable>, value_b: Ptr<Ptr<Node>>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = self.get_focused_value(a, key);
            *value_a != self.def_value || f(*key, *value_a, *value_b)
        })
    }

    pub unsafe fn for_each_difference_focused_tree_variable(
        &self,
        a: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        b: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        level_: i32,
        f: impl Fn(Ptr<Variable>, Ptr<Ptr<Node>>, Ptr<Ptr<Node>>) -> bool + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree_variable(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value =
            ForEachDifferenceClosure::<Variable, Ptr<Node>, hash<Variable>, PersistentMap<Variable, Ptr<Node>>> {
                this_: self.p(),
                _of: PhantomData,
            };
        for_each_value.call(a, move |key: Ptr<Variable>, value_a: Ptr<Ptr<Node>>| -> bool {
            let value_b = self.get_focused_value(b, key);
            *value_a == *value_b || f(key, value_a, value_b)
        }) && for_each_value.call(b, move |key: Ptr<Variable>, value_b: Ptr<Ptr<Node>>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = self.get_focused_value(a, key);
            *value_a != self.def_value || f(key, value_a, value_b)
        })
    }
}

impl<Value: Copy, Hasher: Copy> PersistentMapI32<Value, Hasher> {
    #[inline]
    pub unsafe fn begin(
        &self,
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
        >: BeginI32<Value, Hasher>,
    {
        if self.tree.is_null() {
            return self.end();
        }
        <PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        > as BeginI32<Value, Hasher>>::begin(self.tree, self.def_value)
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    > {
        PersistentMapIterator::end(self.def_value)
    }

    #[inline]
    pub unsafe fn zip(&self, other: Ptr<Self>) -> ZipIterable<Value, Hasher> {
        ZipIterable::<Value, Hasher> { a: *self, b: *other, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, def_value: Value) -> Self { Self::with_tree(Ptr::null(), zone, def_value) }

    #[inline]
    pub unsafe fn with_tree(
        tree: Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>,
        zone: Ptr<Zone>,
        def_value: Value,
    ) -> Self {
        Self { tree, def_value, zone, _of: PhantomData }
    }

    pub unsafe fn set(&self, key: i32, mut new_value: Value)
    where
        Self: ModifyI32<Value>,
    {
        <Self as ModifyI32<Value>>::modify(self, key, {
            let new_value = new_value.p();
            move |value: Ptr<Value>| {
                *value.m() = *new_value;
            }
        });
    }

    pub unsafe fn find_hash(
        &self,
        hash: HashValue<i32, Value, Hasher>,
    ) -> Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>> {
        let mut tree = self.tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne(tree.key_hash) {
            while matches!(hash.bitxor(tree.key_hash).index(level_), PersistentMapBit::Left) {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < tree.length as i32 { tree.path(level_) } else { Ptr::null() };
            level_ = level_.wrapping_add(1);
        }
        tree
    }

    pub unsafe fn find_hash_with_path(
        &self,
        hash: HashValue<i32, Value, Hasher>,
        path: Ptr<array<Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>, 32>>,
        length: Ptr<i32>,
    ) -> Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>> {
        let mut tree = self.tree;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.ne(tree.key_hash) {
            let map_length = tree.length as i32;
            while matches!(hash.bitxor(tree.key_hash).index(level_), PersistentMapBit::Left) {
                *path.index_mut(level_ as usize).m() =
                    if level_ < map_length { tree.path(level_) } else { Ptr::null() };
                level_ = level_.wrapping_add(1);
            }
            *path.index_mut(level_ as usize).m() = tree;
            tree = if level_ < tree.length as i32 { tree.path(level_) } else { Ptr::null() };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < tree.length as i32 {
                *path.index_mut(level_ as usize).m() = tree.path(level_);
                level_ += 1;
            }
        }
        *length.m() = level_;
        tree
    }

    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>,
        key: Ptr<i32>,
    ) -> Ptr<Value>
    where
        __tree_2<
            __value_type<i32, Value>,
            __map_value_compare<i32, pair<i32, Value>, less<i32>>,
            ZoneAllocator<pair<i32, Value>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, Value>, pair<i32, Value>>>,
        >: FindEqualAstRawString<i32>,
    {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.arrow().second.p() }
        } else if *key == *tree.key_value.key() {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }

    pub unsafe fn get_child(
        tree: Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>,
        level_: i32,
        bit: PersistentMapBit,
    ) -> Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>> {
        if tree.key_hash.index(level_) == bit {
            tree
        } else if level_ < tree.length as i32 {
            tree.path(level_)
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn find_leftmost(
        start: Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>,
        level_: Ptr<i32>,
        path: Ptr<array<Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>, 32>>,
    ) -> Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>> {
        let mut current = start;
        while *level_ < current.length as i32 {
            let left_child = Self::get_child(current, *level_, PersistentMapBit::Left);
            if !left_child.is_null() {
                *path.index_mut(*level_ as usize).m() = Self::get_child(current, *level_, PersistentMapBit::Right);
                current = left_child;
                *level_.m() = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::get_child(current, *level_, PersistentMapBit::Right);
                if !right_child.is_null() {
                    *path.index_mut(*level_ as usize).m() = Self::get_child(current, *level_, PersistentMapBit::Left);
                    current = right_child;
                    *level_.m() = (*level_).wrapping_add(1);
                } else {
                    unreachable!();
                }
            }
        }
        current
    }
}

impl PersistentMapI32<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash> {
    #[inline]
    // DCHECK(!(def_value != other.def_value));
    pub unsafe fn for_each_difference<T: Copy>(&self, other: Ptr<Self>, f: impl Fn(T, T, T) -> bool + Copy) -> bool
    where
        Self: ForEachDifference_2<T>,
    {
        <Self as ForEachDifference_2<T>>::for_each_difference(self, self.tree, other.tree, 0, f)
    }

    pub unsafe fn for_each_difference_focused_tree(
        &self,
        a: Ptr<FocusedTreeI32BadHash>,
        b: Ptr<FocusedTreeI32BadHash>,
        level_: i32,
        f: impl Fn(i32, i32, i32) -> bool + Copy,
    ) -> bool {
        if a == b {
            return true;
        }
        if (!a.is_null() && level_ < a.length as i32)
            || (!b.is_null() && level_ < b.length as i32)
            || (!a.is_null() && !b.is_null() && a.key_hash.ne(b.key_hash))
        {
            {
                let mut t = rt::room!([PersistentMapBit; 2]);
                *t.p().cast::<PersistentMapBit>().m() = PersistentMapBit::Left;
                *t.p().cast::<PersistentMapBit>().add(1).m() = PersistentMapBit::Right;
                let range = initializer_list::<PersistentMapBit>::of(t.p().raw());
                for bit in rt::values(range.begin(), range.end()) {
                    if !self.for_each_difference_focused_tree(
                        if !a.is_null() { Self::get_child(a, level_, bit) } else { Ptr::null() },
                        if !b.is_null() { Self::get_child(b, level_, bit) } else { Ptr::null() },
                        level_.wrapping_add(1),
                        f,
                    ) {
                        return false;
                    }
                }
            }
            return true;
        }
        // Both are leaves with the same hash value, or one of them is empty.
        let for_each_value = ForEachDifferenceClosureI32 { this_: self.p(), _of: PhantomData };
        for_each_value.call_focused_tree(a, move |key: Ptr<i32>, value_a: i32| -> bool {
            let value_b = self.get_focused_value(b, key);
            value_a == *value_b || f(*key, value_a, *value_b)
        }) && for_each_value.call(b, move |key: Ptr<i32>, value_b: Ptr<i32>| -> bool {
            // The keys with a value in {a} had their turn above.
            let value_a = self.get_focused_value(a, key);
            *value_a != self.def_value || f(*key, *value_a, *value_b)
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachDifferenceClosure<Key, Value, Hasher = hash<Key>, T = PersistentMap<Key, Value>> {
    pub this_: Ptr<T>,
    pub _of: PhantomData<(Key, Value, Hasher)>,
}

impl ForEachDifferenceClosureI32 {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<FocusedTreeI32BadHash>,
        visit: impl Fn(Ptr<i32>, Ptr<i32>) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return *pair.value() == self.this_.def_value || visit(pair.key(), pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if *value != self.this_.def_value && !visit(key, value) {
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn call_focused_tree(
        &self,
        leaf: Ptr<FocusedTreeI32BadHash>,
        visit: impl Fn(Ptr<i32>, i32) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return *pair.value() == self.this_.def_value || visit(pair.key(), *pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if *value != self.this_.def_value && !visit(key, *value) {
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl<Key: Copy, T: Copy> ForEachDifferenceClosure<Key, PersistentMap<Ptr<Node>, T>> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>>>,
        visit: impl Fn(Ptr<Key>, Ptr<PersistentMap<Ptr<Node>, T>>) -> bool + Copy,
    ) -> bool
    where
        PersistentMap<Ptr<Node>, T>: Eq,
    {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return !(*pair.value()).ne(self.this_.def_value.p()) || visit(pair.key(), pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if (*value).ne(self.this_.def_value.p()) && !visit(key, value) {
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl ForEachDifferenceClosure<Ptr<Node>, CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
        visit: impl Fn(Ptr<Ptr<Node>>, Ptr<CsaLoadEliminationFieldInfo>) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return !(*pair.value()).ne(self.this_.def_value) || visit(pair.key(), pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if (*value).ne(self.this_.def_value) && !visit(key, value) {
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl ForEachDifferenceClosureNode {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<FocusedTreeNode>,
        visit: impl Fn(Ptr<Ptr<Node>>, Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return !(*pair.value()).ne(self.this_.def_value.p()) || visit(pair.key(), pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if (*value).ne(self.this_.def_value.p()) && !visit(key, value) {
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl ForEachDifferenceClosure<Ptr<Node>, FieldOrElementValue> {
    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>,
        visit: impl Fn(Ptr<Ptr<Node>>, Ptr<FieldOrElementValue>) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return !(*pair.value()).ne(self.this_.def_value) || visit(pair.key(), pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if (*value).ne(self.this_.def_value) && !visit(key, value) {
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl ForEachDifferenceClosure<Variable, Ptr<Node>> {
    #[inline]
    pub unsafe fn call_variable(
        &self,
        leaf: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        visit: impl Fn(Ptr<Variable>, Ptr<Node>) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return *pair.value() == self.this_.def_value || visit(pair.key(), *pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if *value != self.this_.def_value && !visit(key, *value) {
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn call(
        &self,
        leaf: Ptr<FocusedTree<Variable, Ptr<Node>>>,
        visit: impl Fn(Ptr<Variable>, Ptr<Ptr<Node>>) -> bool + Copy,
    ) -> bool {
        if leaf.is_null() {
            return true;
        }
        if leaf.more.is_null() {
            let pair = leaf.key_value.p();
            return *pair.value() == self.this_.def_value || visit(pair.key(), pair.value());
        }
        let begin = leaf.more.begin();
        let end = leaf.more.end();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            if *value != self.this_.def_value && !visit(key, value) {
                return false;
            }
            begin.inc();
        }
        true
    }
}

pub trait GetFocusedValue<Key, Value>: Sized {
    unsafe fn get_focused_value(&self, tree: Ptr<FocusedTree<Key, Value>>, key: Ptr<Key>) -> Ptr<Value>;
}

rt::forward!(PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo> as Eq: eq(&self, other: Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>) -> bool = Self::eq);
rt::forward!(PersistentMap<Ptr<Node>, FieldOrElementValue> as Eq: eq(&self, other: Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>) -> bool = Self::eq);
rt::forward!(PersistentMap<Variable, Ptr<Node>> as Eq: eq(&self, other: Ptr<PersistentMap<Variable, Ptr<Node>>>) -> bool = Self::eq);

pub trait Eq: Sized {
    unsafe fn eq(&self, other: Ptr<Self>) -> bool;
}

pub trait BeginI32<Value, Hasher>: Sized {
    unsafe fn begin(tree: Ptr<FocusedTree<i32, Value, Hasher, ZoneMapLess<i32, Value>>>, def_value: Value) -> Self;
}

pub trait Begin<Key, Value, T, U>: Sized {
    unsafe fn begin(tree: Ptr<FocusedTree<Key, Value, hash<Key>, T>>, def_value: Value) -> Self;
}

pub trait ForEachDifference_2<T>: Sized {
    unsafe fn for_each_difference(
        &self,
        a: Ptr<FocusedTreeI32BadHash>,
        b: Ptr<FocusedTreeI32BadHash>,
        level_: i32,
        f: impl Fn(T, T, T) -> bool + Copy,
    ) -> bool;
}

pub trait ForEachDifference<Key, Value, T, U>: Sized {
    unsafe fn for_each_difference(
        &self,
        a: Ptr<FocusedTree<Key, Value>>,
        b: Ptr<FocusedTree<Key, Value>>,
        level_: i32,
        f: impl Fn(T, Ptr<U>, Ptr<U>) -> bool + Copy,
    ) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MayBeUnequalPersistentMap<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> MayBeUnequalPersistentMap<PersistentMap<Ptr<Node>, T>> {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<PersistentMap<Ptr<Node>, T>>, b: Ptr<PersistentMap<Ptr<Node>, T>>) -> bool {
        a.tree != b.tree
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
    pub more: Ptr<T>,
    /// {path_array} has to be the last member: To store an array inline, we
    /// over-allocate memory for this structure and access memory beyond
    /// {path_array}. This corresponds to a flexible array member as defined in
    /// C99.
    pub path_array: [Ptr<FocusedTree<Key, Value, Hasher, T>>; 1],
    pub _of: PhantomData<Hasher>,
}

pub type FocusedTreeI32BadHash_2 =
    FocusedTree<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash, ZoneMapLess<i32, i32>>;

pub type FocusedTreeI32BadHash =
    FocusedTree<i32, i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash, ZoneMapLess<i32, i32>>;

pub type FocusedTreeI32I32 = FocusedTree<i32, i32, hash<i32>, ZoneMapLess<i32, i32>>;

pub type FocusedTreeU32 = FocusedTree<i32, u32, PersistentMapTestZipTestTestBodyBadHash, ZoneMapLess<i32, u32>>;

pub type FocusedTreeNode = FocusedTree<
    Ptr<Node>,
    PersistentMap<Ptr<Node>, FieldOrElementValue>,
    hash<Ptr<Node>>,
    ZoneMapNodeFieldOrElementValue,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy> FocusedTree<Key, Value, Hasher, T> {
    #[inline]
    // DCHECK(i < length);
    pub unsafe fn path_mut(&self, i: i32) -> Ptr<Ptr<Self>> {
        self.p().cast::<u8>().add(core::mem::offset_of!(Self, path_array)).cast::<Ptr<Self>>().offset(i as isize)
    }

    #[inline]
    // DCHECK(i < length);
    pub unsafe fn path(&self, i: i32) -> Ptr<Self> {
        *self.p().cast::<u8>().add(core::mem::offset_of!(Self, path_array)).cast::<Ptr<Self>>().offset(i as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashValue<Key, Value, Hasher = hash<Key>> {
    pub bits: u32,
    pub _of: PhantomData<(Key, Value, Hasher)>,
}

impl<Key: Copy, Value: Copy, Hasher: Copy> HashValue<Key, Value, Hasher> {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits: hash as u32, _of: PhantomData } }

    #[inline]
    pub unsafe fn index(self, pos: i32) -> PersistentMapBit {
        // DCHECK_LT(pos, HASH_BITS);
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
    pub more_iter: __map_const_iterator<__tree_const_iterator<__value_type<Key, Value>, Ptr<T>>>,
    pub current: Ptr<FocusedTree<Key, Value, Hasher, U>>,
    pub path: array<Ptr<FocusedTree<Key, Value, Hasher, U>>, 32>,
    pub def_value: Value,
    pub _of: PhantomData<(Hasher, T)>,
}

pub type PersistentMapIteratorI32BadHash_2 = PersistentMapIterator<
    i32,
    i32,
    PersistentMapTestForEachDifferenceTestTestBodyBadHash,
    TreeNodeI32I32ValueType,
    ZoneMapLess<i32, i32>,
>;

pub type PersistentMapIteratorI32BadHash = PersistentMapIterator<
    i32,
    i32,
    PersistentMapTestIterationOrderTestTestBodyBadHash,
    TreeNodeI32I32ValueType,
    ZoneMapLess<i32, i32>,
>;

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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().level_ = other.level_;
        self.m().more_iter = other.more_iter;
        self.m().current = other.current;
        self.m().path = other.path;
        self.m().def_value = other.def_value;
        self.p()
    }

    #[inline]
    pub unsafe fn lt(&self, other: Ptr<Self>) -> bool {
        if self.is_end() {
            return false;
        }
        if other.is_end() {
            return true;
        }
        if self.current.key_hash.eq(other.current.key_hash) {
            self.deref().first < (*other).deref().first
        } else {
            self.current.key_hash.lt(other.current.key_hash)
        }
    }
}

pub type PersistentMapIteratorI32I32 =
    PersistentMapIterator<i32, i32, hash<i32>, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>;

pub type PersistentMapIteratorU32 =
    PersistentMapIterator<i32, u32, PersistentMapTestZipTestTestBodyBadHash, TreeNodeU32I32, ZoneMapLess<i32, u32>>;

pub type PersistentMapIteratorNode = PersistentMapIterator<
    Ptr<Node>,
    PersistentMap<Ptr<Node>, FieldOrElementValue>,
    hash<Ptr<Node>>,
    TreeNodeNodePersistentMapNodeFieldOrElementValue,
    ZoneMapNodeFieldOrElementValue,
>;

impl<Key: Copy, Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapIterator<Key, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn deref(&self) -> pair<Key, Value>
    where
        __tree_const_iterator<__value_type<Key, Value>, Ptr<T>>: gtest_printers::Deref<pair<Key, Value>>,
    {
        if !self.current.more.is_null() {
            pair::from_pair_copy_2(*self.more_iter.deref())
        } else {
            self.current.key_value.base
        }
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool
    where
        Self: EqPersistentMapIterator,
    {
        !<Self as EqPersistentMapIterator>::eq(self, other)
    }

    #[inline]
    pub unsafe fn is_end(&self) -> bool { self.current.is_null() }

    #[inline]
    pub unsafe fn def_value(&self) -> Ptr<Value> { self.def_value.p() }

    #[inline]
    pub unsafe fn end(def_value: Value) -> Self {
        rt::local!(v = Self::construct(def_value));
        *v
    }

    #[inline]
    pub unsafe fn construct(&self, def_value: Value) {
        self.m().level_ = 0;
        self.m().more_iter = __map_const_iterator::<__tree_const_iterator<__value_type<Key, Value>, Ptr<T>>>::new();
        self.m().current = Ptr::null();
        self.m().def_value = def_value;
    }
}

impl<Key: Copy, Value: Copy, T: Copy>
    PersistentMapIterator<Key, Value, hash<Key>, __tree_node<__value_type<Key, Value>, pair<Key, Value>>, T>
{
    #[inline]
    pub unsafe fn deref_2(&self) -> pair<Key, Value> {
        if !self.current.more.is_null() {
            pair::from_pair_copy_3(self.more_iter.deref())
        } else {
            self.current.key_value.base
        }
    }
}

impl<Hasher: Copy> PersistentMapIterator<i32, i32, Hasher, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        loop {
            if self.current.is_null() {
                // Iterator is past the end.
                return self.p();
            }
            if !self.current.more.is_null() {
                // DCHECK(more_iter != current->more->end());
                self.more_iter.inc();
                if ne_tree_const_iterator(self.more_iter, self.current.more.end()) {
                    return self.p();
                }
            }
            if self.level_ == 0 {
                self.assign_move(Ptr::to(&mut Self::end(self.def_value)));
                return self.p();
            }
            self.m().level_ = self.level_.wrapping_sub(1);
            while matches!(self.current.key_hash.index(self.level_), PersistentMapBit::Right)
                || (*self.path.index_mut(self.level_ as usize)).is_null()
            {
                if self.level_ == 0 {
                    self.assign_move(Ptr::to(&mut Self::end(self.def_value)));
                    return self.p();
                }
                self.m().level_ = self.level_.wrapping_sub(1);
            }
            let first_right_alternative = *self.path.index_mut(self.level_ as usize);
            self.m().level_ = self.level_.wrapping_add(1);
            self.m().current = PersistentMapI32::find_leftmost(first_right_alternative, self.level_.p(), self.path.p());
            if !self.current.more.is_null() {
                self.m().more_iter = self.current.more.begin();
            }
            if self.deref().second != *self.def_value() {
                break;
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn begin(tree: Ptr<FocusedTree<i32, i32, Hasher, ZoneMapLess<i32, i32>>>, def_value: i32) -> Self {
        rt::local!(i = Self::construct(def_value));
        i.m().current = PersistentMapI32::find_leftmost(tree, i.level_.p(), i.path.p());
        if !i.current.more.is_null() {
            i.m().more_iter = i.current.more.begin();
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !i.is_end() && (*i).deref().second == def_value {
            i.inc();
        }
        *i
    }
}

impl<Key: Copy, T: Copy, U: Copy>
    PersistentMapIterator<
        Key,
        PersistentMap<Ptr<Node>, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<Ptr<Node>, T>>, pair<Key, PersistentMap<Ptr<Node>, T>>>,
        U,
    >
{
    #[inline]
    pub unsafe fn inc<V: Copy>(&self) -> Ptr<Self>
    where
        V: FindLeftmost<Key, PersistentMap<Ptr<Node>, T>, U>,
        PersistentMap<Ptr<Node>, T>: Eq,
    {
        loop {
            if self.current.is_null() {
                // Iterator is past the end.
                return self.p();
            }
            if !self.current.more.is_null() {
                // DCHECK(more_iter != current->more->end());
                self.more_iter.inc();
                if ne_tree_const_iterator(
                    self.more_iter,
                    self.current
                        .more
                        .cast::<MapPairZoneAllocator<
                            Key,
                            PersistentMap<Ptr<Node>, T>,
                            less<Key>,
                            __tree_node<
                                __value_type<Key, PersistentMap<Ptr<Node>, T>>,
                                pair<Key, PersistentMap<Ptr<Node>, T>>,
                            >,
                        >>()
                        .end(),
                ) {
                    return self.p();
                }
            }
            if self.level_ == 0 {
                *self.m() = Self::end(self.def_value);
                return self.p();
            }
            self.m().level_ = self.level_.wrapping_sub(1);
            while matches!(self.current.key_hash.index(self.level_), PersistentMapBit::Right)
                || (*self.path.index_mut(self.level_ as usize)).is_null()
            {
                if self.level_ == 0 {
                    *self.m() = Self::end(self.def_value);
                    return self.p();
                }
                self.m().level_ = self.level_.wrapping_sub(1);
            }
            let first_right_alternative = *self.path.index_mut(self.level_ as usize);
            self.m().level_ = self.level_.wrapping_add(1);
            self.m().current = <V as FindLeftmost<Key, PersistentMap<Ptr<Node>, T>, U>>::find_leftmost(
                first_right_alternative,
                self.level_.p(),
                self.path.p(),
            );
            if !self.current.more.is_null() {
                self.m().more_iter = self
                    .current
                    .more
                    .cast::<MapPairZoneAllocator<
                        Key,
                        PersistentMap<Ptr<Node>, T>,
                        less<Key>,
                        __tree_node<
                            __value_type<Key, PersistentMap<Ptr<Node>, T>>,
                            pair<Key, PersistentMap<Ptr<Node>, T>>,
                        >,
                    >>()
                    .begin();
            }
            if self.deref_2().second.ne(self.def_value()) {
                break;
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn begin<V: Copy>(
        tree: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>, hash<Key>, U>>,
        def_value: PersistentMap<Ptr<Node>, T>,
    ) -> Self
    where
        V: FindLeftmost<Key, PersistentMap<Ptr<Node>, T>, U>,
        PersistentMap<Ptr<Node>, T>: Eq,
    {
        rt::local!(i = Self::construct(def_value));
        i.m().current =
            <V as FindLeftmost<Key, PersistentMap<Ptr<Node>, T>, U>>::find_leftmost(tree, i.level_.p(), i.path.p());
        if !i.current.more.is_null() {
            i.m().more_iter = i
                .current
                .more
                .cast::<MapPairZoneAllocator<
                    Key,
                    PersistentMap<Ptr<Node>, T>,
                    less<Key>,
                    __tree_node<__value_type<Key, PersistentMap<Ptr<Node>, T>>, pair<Key, PersistentMap<Ptr<Node>, T>>>,
                >>()
                .begin();
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !i.is_end() && !(*i).deref_2().second.ne(def_value.p()) {
            i.inc::<V>();
        }
        *i
    }
}

impl PersistentMapIterator<Ptr<Node>, CsaLoadEliminationFieldInfo> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        loop {
            if self.current.is_null() {
                // Iterator is past the end.
                return self.p();
            }
            if !self.current.more.is_null() {
                // DCHECK(more_iter != current->more->end());
                self.more_iter.inc();
                if ne_tree_const_iterator(self.more_iter, self.current.more.end()) {
                    return self.p();
                }
            }
            if self.level_ == 0 {
                *self.m() = Self::end(self.def_value);
                return self.p();
            }
            self.m().level_ = self.level_.wrapping_sub(1);
            while matches!(self.current.key_hash.index(self.level_), PersistentMapBit::Right)
                || (*self.path.index_mut(self.level_ as usize)).is_null()
            {
                if self.level_ == 0 {
                    *self.m() = Self::end(self.def_value);
                    return self.p();
                }
                self.m().level_ = self.level_.wrapping_sub(1);
            }
            let first_right_alternative = *self.path.index_mut(self.level_ as usize);
            self.m().level_ = self.level_.wrapping_add(1);
            self.m().current = PersistentMap::find_leftmost(first_right_alternative, self.level_.p(), self.path.p());
            if !self.current.more.is_null() {
                self.m().more_iter = self.current.more.begin();
            }
            if self.deref_2().second.ne(*self.def_value()) {
                break;
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn begin(
        tree: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
        def_value: CsaLoadEliminationFieldInfo,
    ) -> Self {
        rt::local!(i = Self::construct(def_value));
        i.m().current = PersistentMap::find_leftmost(tree, i.level_.p(), i.path.p());
        if !i.current.more.is_null() {
            i.m().more_iter = i.current.more.begin();
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !i.is_end() && !(*i).deref_2().second.ne(def_value) {
            i.inc();
        }
        *i
    }
}

impl PersistentMapIterator<Ptr<Node>, FieldOrElementValue> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        loop {
            if self.current.is_null() {
                // Iterator is past the end.
                return self.p();
            }
            if !self.current.more.is_null() {
                // DCHECK(more_iter != current->more->end());
                self.more_iter.inc();
                if ne_tree_const_iterator(self.more_iter, self.current.more.end()) {
                    return self.p();
                }
            }
            if self.level_ == 0 {
                *self.m() = Self::end(self.def_value);
                return self.p();
            }
            self.m().level_ = self.level_.wrapping_sub(1);
            while matches!(self.current.key_hash.index(self.level_), PersistentMapBit::Right)
                || (*self.path.index_mut(self.level_ as usize)).is_null()
            {
                if self.level_ == 0 {
                    *self.m() = Self::end(self.def_value);
                    return self.p();
                }
                self.m().level_ = self.level_.wrapping_sub(1);
            }
            let first_right_alternative = *self.path.index_mut(self.level_ as usize);
            self.m().level_ = self.level_.wrapping_add(1);
            self.m().current = PersistentMap::find_leftmost(first_right_alternative, self.level_.p(), self.path.p());
            if !self.current.more.is_null() {
                self.m().more_iter = self.current.more.begin();
            }
            if self.deref().second.ne(*self.def_value()) {
                break;
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn begin(
        tree: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>,
        def_value: FieldOrElementValue,
    ) -> Self {
        rt::local!(i = Self::construct(def_value));
        i.m().current = PersistentMap::find_leftmost(tree, i.level_.p(), i.path.p());
        if !i.current.more.is_null() {
            i.m().more_iter = i.current.more.begin();
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !i.is_end() && !(*i).deref().second.ne(def_value) {
            i.inc();
        }
        *i
    }
}

impl PersistentMapIterator<Variable, Ptr<Node>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        loop {
            if self.current.is_null() {
                // Iterator is past the end.
                return self.p();
            }
            if !self.current.more.is_null() {
                // DCHECK(more_iter != current->more->end());
                self.more_iter.inc();
                if ne_tree_const_iterator(self.more_iter, self.current.more.end()) {
                    return self.p();
                }
            }
            if self.level_ == 0 {
                *self.m() = Self::end(self.def_value);
                return self.p();
            }
            self.m().level_ = self.level_.wrapping_sub(1);
            while matches!(self.current.key_hash.index(self.level_), PersistentMapBit::Right)
                || (*self.path.index_mut(self.level_ as usize)).is_null()
            {
                if self.level_ == 0 {
                    *self.m() = Self::end(self.def_value);
                    return self.p();
                }
                self.m().level_ = self.level_.wrapping_sub(1);
            }
            let first_right_alternative = *self.path.index_mut(self.level_ as usize);
            self.m().level_ = self.level_.wrapping_add(1);
            self.m().current = PersistentMap::find_leftmost(first_right_alternative, self.level_.p(), self.path.p());
            if !self.current.more.is_null() {
                self.m().more_iter = self.current.more.begin();
            }
            if self.deref().second != *self.def_value() {
                break;
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.is_end() {
            return other.is_end();
        }
        if other.is_end() {
            return false;
        }
        if self.current.key_hash.ne(other.current.key_hash) {
            false
        } else {
            self.deref().first.eq((*other).deref().first)
        }
    }

    #[inline]
    pub unsafe fn begin(tree: Ptr<FocusedTree<Variable, Ptr<Node>>>, def_value: Ptr<Node>) -> Self {
        rt::local!(i = Self::construct(def_value));
        i.m().current = PersistentMap::find_leftmost(tree, i.level_.p(), i.path.p());
        if !i.current.more.is_null() {
            i.m().more_iter = i.current.more.begin();
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !i.is_end() && (*i).deref().second == def_value {
            i.inc();
        }
        *i
    }
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> PersistentMapIterator<i32, Value, Hasher, T, U> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool
    where
        Self: Deref<i32, Value>,
    {
        if self.is_end() {
            return other.is_end();
        }
        if other.is_end() {
            return false;
        }
        if self.current.key_hash.ne(other.current.key_hash) {
            false
        } else {
            <Self as Deref<i32, Value>>::deref(self).first == <Self as Deref<i32, Value>>::deref(&(*other)).first
        }
    }
}

impl PersistentMapIterator<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.is_end() {
            return other.is_end();
        }
        if other.is_end() {
            return false;
        }
        if self.current.key_hash.ne(other.current.key_hash) {
            false
        } else {
            self.deref_2().first == (*other).deref_2().first
        }
    }
}

impl<Value: Copy, T: Copy>
    PersistentMapIterator<
        Ptr<Node>,
        Value,
        hash<Ptr<Node>>,
        __tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>,
        T,
    >
{
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool
    where
        Self: Deref<Ptr<Node>, Value>,
    {
        if self.is_end() {
            return other.is_end();
        }
        if other.is_end() {
            return false;
        }
        if self.current.key_hash.ne(other.current.key_hash) {
            false
        } else {
            <Self as Deref<Ptr<Node>, Value>>::deref(self).first
                == <Self as Deref<Ptr<Node>, Value>>::deref(&(*other)).first
        }
    }
}

impl<T: Copy> Deref<i32, i32> for PersistentMapIterator<i32, i32, T, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>> {
    #[inline(always)]
    unsafe fn deref(&self) -> pair<i32, i32> {
        PersistentMapIterator::<i32, i32, T, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>::deref(self)
    }
}

rt::forward!(PersistentMapIteratorU32 as Deref<i32, u32>: deref(&self) -> pair<i32, u32> = Self::deref);
rt::forward!(PersistentMapIterator<Ptr<Node>, FieldOrElementValue> as Deref<Ptr<Node>, FieldOrElementValue>: deref(&self) -> pair<Ptr<Node>, FieldOrElementValue> = <PersistentMapIterator<Ptr<Node>, FieldOrElementValue>>::deref);
rt::forward!(PersistentMapIterator<Variable, Ptr<Node>> as Deref<Variable, Ptr<Node>>: deref(&self) -> pair<Variable, Ptr<Node>> = <PersistentMapIterator<Variable, Ptr<Node>>>::deref);

impl<T: Copy, U: Copy, V: Copy> Deref<T, PersistentMap<Ptr<Node>, U>>
    for PersistentMapIterator<
        T,
        PersistentMap<Ptr<Node>, U>,
        hash<T>,
        __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
        V,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> pair<T, PersistentMap<Ptr<Node>, U>> {
        PersistentMapIterator::<
            T,
            PersistentMap<Ptr<Node>, U>,
            hash<T>,
            __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
            V,
        >::deref_2(self)
    }
}

rt::forward!(PersistentMapIterator<Ptr<Node>, CsaLoadEliminationFieldInfo> as Deref<Ptr<Node>, CsaLoadEliminationFieldInfo>: deref(&self) -> pair<Ptr<Node>, CsaLoadEliminationFieldInfo> = <PersistentMapIterator<Ptr<Node>, CsaLoadEliminationFieldInfo>>::deref_2);

pub trait FindLeftmost<Key, Value, T>: Sized {
    unsafe fn find_leftmost(
        start: Ptr<FocusedTree<Key, Value, hash<Key>, T>>,
        level_: Ptr<i32>,
        path: Ptr<array<Ptr<FocusedTree<Key, Value, hash<Key>, T>>, 32>>,
    ) -> Ptr<FocusedTree<Key, Value, hash<Key>, T>>;
}

impl<Hasher: Copy> Inc for PersistentMapIterator<i32, i32, Hasher, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>> {
    #[inline(always)]
    unsafe fn inc(
        &self,
    ) -> Ptr<PersistentMapIterator<i32, i32, Hasher, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>> {
        PersistentMapIterator::<i32, i32, Hasher, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>::inc(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(PersistentMapIteratorU32 as Inc: inc(&self) -> Ptr<PersistentMapIteratorU32> = Self::inc);

pub trait Deref<Key, Value>: Sized {
    unsafe fn deref(&self) -> pair<Key, Value>;
}

impl<Value: Copy, Hasher: Copy, T: Copy, U: Copy> EqPersistentMapIterator
    for PersistentMapIterator<i32, Value, Hasher, T, U>
where
    Self: Deref<i32, Value>,
{
    #[inline(always)]
    unsafe fn eq(&self, other: Ptr<PersistentMapIterator<i32, Value, Hasher, T, U>>) -> bool {
        PersistentMapIterator::<i32, Value, Hasher, T, U>::eq(self, other)
    }
}

rt::forward!(PersistentMapIterator<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> as EqPersistentMapIterator: eq(&self, other: Ptr<PersistentMapIterator<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>) -> bool = Self::eq);

impl<Value: Copy, T: Copy> EqPersistentMapIterator
    for PersistentMapIterator<
        Ptr<Node>,
        Value,
        hash<Ptr<Node>>,
        __tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>,
        T,
    >
where
    Self: Deref<Ptr<Node>, Value>,
{
    #[inline(always)]
    unsafe fn eq(
        &self,
        other: Ptr<
            PersistentMapIterator<
                Ptr<Node>,
                Value,
                hash<Ptr<Node>>,
                __tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>,
                T,
            >,
        >,
    ) -> bool {
        PersistentMapIterator::<
            Ptr<Node>,
            Value,
            hash<Ptr<Node>>,
            __tree_node<__value_type<Ptr<Node>, Value>, pair<Ptr<Node>, Value>>,
            T,
        >::eq(self, other)
    }
}

pub trait EqPersistentMapIterator: Sized {
    unsafe fn eq(&self, other: Ptr<Self>) -> bool;
}

impl<Hasher: Copy> BeginI32<i32, Hasher>
    for PersistentMapIterator<i32, i32, Hasher, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>
{
    #[inline(always)]
    unsafe fn begin(tree: Ptr<FocusedTree<i32, i32, Hasher, ZoneMapLess<i32, i32>>>, def_value: i32) -> Self {
        PersistentMapIterator::<i32, i32, Hasher, TreeNodeI32I32ValueType, ZoneMapLess<i32, i32>>::begin(
            tree, def_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(PersistentMapIteratorU32 as BeginI32<u32, PersistentMapTestZipTestTestBodyBadHash>: begin(tree: Ptr<FocusedTreeU32>, def_value: u32) -> Self = Self::begin);

impl<Key: Copy, T: Copy, U: Copy, V: Copy> Begin<Key, PersistentMap<Ptr<Node>, T>, U, V>
    for PersistentMapIterator<
        Key,
        PersistentMap<Ptr<Node>, T>,
        hash<Key>,
        __tree_node<__value_type<Key, PersistentMap<Ptr<Node>, T>>, pair<Key, PersistentMap<Ptr<Node>, T>>>,
        U,
    >
where
    V: FindLeftmost<Key, PersistentMap<Ptr<Node>, T>, U>,
    PersistentMap<Ptr<Node>, T>: Eq,
{
    #[inline(always)]
    unsafe fn begin(
        tree: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>, hash<Key>, U>>,
        def_value: PersistentMap<Ptr<Node>, T>,
    ) -> Self {
        PersistentMapIterator::<
            Key,
            PersistentMap<Ptr<Node>, T>,
            hash<Key>,
            __tree_node<__value_type<Key, PersistentMap<Ptr<Node>, T>>, pair<Key, PersistentMap<Ptr<Node>, T>>>,
            U,
        >::begin::<V>(tree, def_value)
    }
}

rt::forward!(PersistentMapIterator<Ptr<Node>, CsaLoadEliminationFieldInfo> as Begin<Ptr<Node>, CsaLoadEliminationFieldInfo, ZoneMap<Ptr<Node>, CsaLoadEliminationFieldInfo, less<Ptr<Node>>>, ()>: begin(tree: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>, def_value: CsaLoadEliminationFieldInfo) -> Self = Self::begin);
rt::forward!(PersistentMapIterator<Ptr<Node>, FieldOrElementValue> as Begin<Ptr<Node>, FieldOrElementValue, ZoneMap<Ptr<Node>, FieldOrElementValue, less<Ptr<Node>>>, ()>: begin(tree: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>, def_value: FieldOrElementValue) -> Self = Self::begin);
rt::forward!(PersistentMapIterator<Variable, Ptr<Node>> as Begin<Variable, Ptr<Node>, ZoneMap<Variable, Ptr<Node>, less<Variable>>, ()>: begin(tree: Ptr<FocusedTree<Variable, Ptr<Node>>>, def_value: Ptr<Node>) -> Self = Self::begin);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct double_iterator<Value, Hasher> {
    pub first: PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    >,
    pub second: PersistentMapIterator<
        i32,
        Value,
        Hasher,
        __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
        ZoneMapLess<i32, Value>,
    >,
    pub first_current: bool,
    pub second_current: bool,
    pub _of: PhantomData<Hasher>,
}

impl<Value: Copy, Hasher: Copy> double_iterator<Value, Hasher> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().first = other.first;
        self.m().second = other.second;
        self.m().first_current = other.first_current;
        self.m().second_current = other.second_current;
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> tuple<i32, Value, Value> {
        if self.first_current {
            let pair = self.first.deref();
            make_tuple_with_3_args::<_, _, Value>(
                pair.first,
                pair.second,
                if self.second_current { self.second.deref().second } else { *self.second.def_value() },
            )
        } else {
            // DCHECK(second_current);
            let pair = self.second.deref();
            make_tuple_with_3_args(pair.first, *self.first.def_value(), pair.second)
        }
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >: Inc + Deref<i32, Value>,
    {
        if self.first_current {
            <PersistentMapIterator<
                i32,
                Value,
                Hasher,
                __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
                ZoneMapLess<i32, Value>,
            > as Inc>::inc(&self.first);
            // DCHECK(old_first < first);
        }
        if self.second_current {
            <PersistentMapIterator<
                i32,
                Value,
                Hasher,
                __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
                ZoneMapLess<i32, Value>,
            > as Inc>::inc(&self.second);
            // DCHECK(old_second < second);
        }
        rt::local!(t, Self);
        self.assign_move({
            t.construct(self.first, self.second);
            t
        })
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        first: PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >,
        second: PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >,
    ) where
        PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >: Deref<i32, Value>,
    {
        self.m().first = first;
        self.m().second = second;
        if self.first.eq(self.second.p()) {
            self.m().second_current = true;
            self.m().first_current = true;
        } else if self.first.lt(self.second.p()) {
            self.m().first_current = true;
            self.m().second_current = false;
        } else {
            // DCHECK(second < first);
            self.m().first_current = false;
            self.m().second_current = true;
        }
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool
    where
        PersistentMapIterator<
            i32,
            Value,
            Hasher,
            __tree_node_2<__value_type<i32, Value>, pair<i32, Value>>,
            ZoneMapLess<i32, Value>,
        >: Deref<i32, Value>,
    {
        self.first.ne(other.first.p()) || self.second.ne(other.second.p())
    }
}

pub trait Inc: Sized {
    unsafe fn inc(&self) -> Ptr<Self>;
}

impl PersistentMap<pair<Ptr<Node>, usize>, BranchCondition> {
    pub unsafe fn set_pair(&self, key: pair<Ptr<Node>, usize>, mut new_value: BranchCondition) {
        self.modify(key, {
            let new_value = new_value.p();
            move |value: Ptr<BranchCondition>| {
                value.assign_move(new_value);
            }
        });
    }
}

pub trait ModifyI32<Value>: Sized {
    unsafe fn modify(&self, key: i32, f: impl Fn(Ptr<Value>) + Copy);
}

pub trait Modify<Key, Value>: Sized {
    unsafe fn modify(&self, key: Key, f: impl Fn(Ptr<Value>) + Copy);
}

pub trait Call<T>: Sized {
    unsafe fn call(&self, a: Ptr<T>, b: Ptr<T>) -> bool;
}

pub trait CallFieldInfo<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> bool;
}

impl PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> {
    pub unsafe fn modify(
        &self,
        mut key: u32,
        f: impl Fn(Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>) + Copy,
    ) {
        let key_hash = <HashValue<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>::new(
            rt::zeroed!(hash<u32>).call(key),
        );
        rt::local!(path, array_32_4);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(MayBeUnequalPersistentMap<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>))
            .call(old_value, new_value.p())
        {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self
                .zone
                .make_zone_map::<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>, less<u32>>(self.zone);
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                more.erase_value(old.key_value.key());
                more.emplace_2(old.key_value.key(), old.key_value.value());
            }
            more.erase_value(key.p());
            more.emplace_ref_2(key.p(), new_value.p());
        }
        let size: usize =
            size_of::<FocusedTree<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>().wrapping_add(
                (length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<
                    Ptr<FocusedTree<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
                >()),
            );
        let tree = rt::new_at(
            self.zone.allocate(size).cast::<FocusedTree<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>(),
            FocusedTree::<
                u32,
                PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>,
                hash<u32>,
                ZoneMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
            > {
                key_value: <KeyValue<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>::new(
                    key,
                    new_value.p(),
                ),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }

    pub unsafe fn get_focused_value(
        &self,
        tree: Ptr<FocusedTree<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
        key: Ptr<u32>,
    ) -> Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> {
        if tree.is_null() {
            return self.def_value.p();
        }
        if !tree.more.is_null() {
            let it = tree.more.find(key);
            if eq_tree_const_iterator(it, tree.more.end()) { self.def_value.p() } else { it.second.p() }
        } else if *key == *tree.key_value.key() {
            tree.key_value.value()
        } else {
            self.def_value.p()
        }
    }
}

impl PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> {
    pub unsafe fn modify_node(
        &self,
        mut key: Ptr<Node>,
        f: impl Fn(Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>) + Copy,
    ) {
        let key_hash = <HashValue<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>::new(
            rt::zeroed!(hash<Ptr<Node>>).call_2(key),
        );
        rt::local!(path, array_32_5);
        let mut length: i32 = 0;
        let old = self.find_hash_with_path(key_hash, path, length.p());
        let mut more: Ptr<ZoneMapNodeFieldInfo> = Ptr::null();
        let old_value = self.get_focused_value(old, key.p());
        let mut new_value = *old_value;
        f(new_value.p());
        if !Ptr::to(&mut rt::zeroed!(MayBeUnequalPersistentMap<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>))
            .call(old_value, new_value.p())
        {
            return;
        }
        if !old.is_null() && !(old.more.is_null() && *old.key_value.key() == key) {
            more = self
                .zone
                .make_zone_map::<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>, less<Ptr<Node>>>(
                    self.zone,
                );
            if !old.more.is_null() {
                more.assign(old.more);
            } else {
                MapNodePersistentMapNodeFieldInfo::erase_value(&*more, old.key_value.key());
                MapNodePersistentMapNodeFieldInfo::emplace_2(&*more, old.key_value.key(), old.key_value.value());
            }
            MapNodePersistentMapNodeFieldInfo::erase_value(&*more, key.p());
            MapNodePersistentMapNodeFieldInfo::emplace_ref_2(&*more, key.p(), new_value.p());
        }
        let size: usize = size_of::<FocusedTree<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>()
            .wrapping_add((length.wrapping_sub(1).max(0) as usize).wrapping_mul(size_of::<
                Ptr<FocusedTree<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
            >()));
        let tree = rt::new_at(
            self.zone
                .allocate(size)
                .cast::<FocusedTree<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>(),
            FocusedTree::<
                Ptr<Node>,
                PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>,
                hash<Ptr<Node>>,
                ZoneMapNodeFieldInfo,
            > {
                key_value: <KeyValue<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>::new(
                    key,
                    new_value.p(),
                ),
                length: length as i8,
                key_hash,
                more,
                path_array: [Ptr::null(); 1],
                _of: PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *tree.path_mut(i).m() = *path.index_mut(i as usize);
            i += 1;
        }
        *self.m() = Self::with_tree(tree, self.zone, self.def_value);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(PersistentMapI32<i32, PersistentMapTestIterationOrderTestTestBodyBadHash> as ModifyI32<i32>: modify(&self, key: i32, f: impl Fn(Ptr<i32>) + Copy) = Self::modify);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapI32<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash> as ModifyI32<i32>: modify(&self, key: i32, f: impl Fn(Ptr<i32>) + Copy) = Self::modify);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapI32<i32> as ModifyI32<i32>: modify(&self, key: i32, f: impl Fn(Ptr<i32>) + Copy) = Self::modify);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapI32<u32, PersistentMapTestZipTestTestBodyBadHash> as ModifyI32<u32>: modify(&self, key: i32, f: impl Fn(Ptr<u32>) + Copy) = Self::modify);
rt::forward!(PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>> as Modify<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>: modify(&self, key: i32, f: impl Fn(Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>>) + Copy) = Self::modify);

impl<Value: Copy> Modify<pair<Ptr<Node>, usize>, Value> for PersistentMap<pair<Ptr<Node>, usize>, Value>
where
    unique_ptr_2<
        __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
        __tree_node_destructor<
            ZoneAllocator<
                __tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>,
            >,
        >,
    >: rt::Destroy,
    may_be_unequal<Value>: Call<Value>,
    __tree_2<
        __value_type<pair<Ptr<Node>, usize>, Value>,
        __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, Value>, less<pair<Ptr<Node>, usize>>>,
        ZoneAllocator<pair<pair<Ptr<Node>, usize>, Value>>,
        ZoneAllocator<__tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>>,
    >: CopyConstructTree<__tree_node<__value_type<pair<Ptr<Node>, usize>, Value>, pair<pair<Ptr<Node>, usize>, Value>>>
        + FindEqualAstRawString<pair<pair<Ptr<Node>, usize>, Value>>,
    pair<pair<Ptr<Node>, usize>, Value>: New<pair<Ptr<Node>, usize>, Ptr<Value>, Ptr<pair<Ptr<Node>, usize>>, Ptr<Value>>
        + New<pair<Ptr<Node>, usize>, Ptr<Value>, pair<Ptr<Node>, usize>, Value>,
{
    #[inline(always)]
    unsafe fn modify(&self, key: pair<Ptr<Node>, usize>, f: impl Fn(Ptr<Value>) + Copy) {
        PersistentMap::<pair<Ptr<Node>, usize>, Value>::modify(self, key, f)
    }
}

rt::forward!(PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> as Modify<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>: modify(&self, key: u32, f: impl Fn(Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>) + Copy) = Self::modify);
rt::forward!(PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo> as Modify<Ptr<Node>, CsaLoadEliminationFieldInfo>: modify(&self, key: Ptr<Node>, f: impl Fn(Ptr<CsaLoadEliminationFieldInfo>) + Copy) = Self::modify);
rt::forward!(PersistentMap<Ptr<Node>, FieldOrElementValue> as Modify<Ptr<Node>, FieldOrElementValue>: modify(&self, key: Ptr<Node>, f: impl Fn(Ptr<FieldOrElementValue>) + Copy) = Self::modify);
rt::forward!(PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> as Modify<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>: modify(&self, key: Ptr<Node>, f: impl Fn(Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>) + Copy) = Self::modify_node);
rt::forward!(PersistentMap<Variable, Ptr<Node>> as Modify<Variable, Ptr<Node>>: modify(&self, key: Variable, f: impl Fn(Ptr<Ptr<Node>>) + Copy) = Self::modify);
rt::forward!(PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>> as GetFocusedValue<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>: get_focused_value(&self, tree: Ptr<FocusedTree<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>, key: Ptr<i32>) -> Ptr<PersistentMap<Ptr<Node>, FieldOrElementValue>> = Self::get_focused_value);
rt::forward!(PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> as GetFocusedValue<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>: get_focused_value(&self, tree: Ptr<FocusedTree<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>, key: Ptr<u32>) -> Ptr<PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>> = Self::get_focused_value);

impl<Value: Copy> GetFocusedValue<Ptr<Node>, Value> for PersistentMap<Ptr<Node>, Value> {
    #[inline(always)]
    unsafe fn get_focused_value(&self, tree: Ptr<FocusedTree<Ptr<Node>, Value>>, key: Ptr<Ptr<Node>>) -> Ptr<Value> {
        PersistentMap::<Ptr<Node>, Value>::get_focused_value(self, tree, key)
    }
}

rt::forward!(PersistentMap<Variable, Ptr<Node>> as GetFocusedValue<Variable, Ptr<Node>>: get_focused_value(&self, tree: Ptr<FocusedTree<Variable, Ptr<Node>>>, key: Ptr<Variable>) -> Ptr<Ptr<Node>> = Self::get_focused_value);

impl<Key: Copy, Value: Copy> FindLeftmost<Key, Value, ZoneMap<Key, Value, less<Key>>> for PersistentMap<Key, Value> {
    #[inline(always)]
    unsafe fn find_leftmost(
        start: Ptr<FocusedTree<Key, Value>>,
        level_: Ptr<i32>,
        path: Ptr<array<Ptr<FocusedTree<Key, Value>>, 32>>,
    ) -> Ptr<FocusedTree<Key, Value>> {
        PersistentMap::<Key, Value>::find_leftmost(start, level_, path)
    }
}

rt::forward!(PersistentMapNode as FindLeftmost<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>, ZoneMapNodeFieldOrElementValue>: find_leftmost(start: Ptr<FocusedTreeNode>, level_: Ptr<i32>, path: Ptr<array<Ptr<FocusedTreeNode>, 32>>) -> Ptr<FocusedTreeNode> = Self::find_leftmost);
#[cfg(feature = "unittests")]
rt::forward!(PersistentMapI32<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash> as ForEachDifference_2<Ptr<i32>>: for_each_difference(&self, a: Ptr<FocusedTreeI32BadHash>, b: Ptr<FocusedTreeI32BadHash>, level_: i32, f: impl Fn(Ptr<i32>, Ptr<i32>, Ptr<i32>) -> bool + Copy) -> bool = Self::for_each_difference_focused_tree_i32);

impl ForEachDifference_2<i32> for PersistentMapI32<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash> {
    #[inline(always)]
    unsafe fn for_each_difference(
        &self,
        a: Ptr<FocusedTreeI32BadHash>,
        b: Ptr<FocusedTreeI32BadHash>,
        level_: i32,
        f: impl Fn(i32, i32, i32) -> bool + Copy,
    ) -> bool {
        PersistentMapI32::<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash>::for_each_difference_focused_tree(
            self, a, b, level_, f,
        )
    }
}

impl<Key: Copy, T: Copy> ForEachDifference<Key, PersistentMap<Ptr<Node>, T>, Ptr<Key>, PersistentMap<Ptr<Node>, T>>
    for PersistentMap<Key, PersistentMap<Ptr<Node>, T>>
where
    Self: GetFocusedValue<Key, PersistentMap<Ptr<Node>, T>>,
    PersistentMap<Ptr<Node>, T>: Eq,
{
    #[inline(always)]
    unsafe fn for_each_difference(
        &self,
        a: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>>>,
        b: Ptr<FocusedTree<Key, PersistentMap<Ptr<Node>, T>>>,
        level_: i32,
        f: impl Fn(Ptr<Key>, Ptr<PersistentMap<Ptr<Node>, T>>, Ptr<PersistentMap<Ptr<Node>, T>>) -> bool + Copy,
    ) -> bool {
        PersistentMap::<Key, PersistentMap<Ptr<Node>, T>>::for_each_difference_focused_tree(self, a, b, level_, f)
    }
}

rt::forward!(PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo> as ForEachDifference<Ptr<Node>, CsaLoadEliminationFieldInfo, Ptr<Ptr<Node>>, CsaLoadEliminationFieldInfo>: for_each_difference(&self, a: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>, b: Ptr<FocusedTree<Ptr<Node>, CsaLoadEliminationFieldInfo>>, level_: i32, f: impl Fn(Ptr<Ptr<Node>>, Ptr<CsaLoadEliminationFieldInfo>, Ptr<CsaLoadEliminationFieldInfo>) -> bool + Copy) -> bool = Self::for_each_difference_focused_tree);
rt::forward!(PersistentMap<Ptr<Node>, FieldOrElementValue> as ForEachDifference<Ptr<Node>, FieldOrElementValue, Ptr<Ptr<Node>>, FieldOrElementValue>: for_each_difference(&self, a: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>, b: Ptr<FocusedTree<Ptr<Node>, FieldOrElementValue>>, level_: i32, f: impl Fn(Ptr<Ptr<Node>>, Ptr<FieldOrElementValue>, Ptr<FieldOrElementValue>) -> bool + Copy) -> bool = Self::for_each_difference_focused_tree);
rt::forward!(PersistentMap<Variable, Ptr<Node>> as ForEachDifference<Variable, Ptr<Node>, Variable, Node>: for_each_difference(&self, a: Ptr<FocusedTree<Variable, Ptr<Node>>>, b: Ptr<FocusedTree<Variable, Ptr<Node>>>, level_: i32, f: impl Fn(Variable, Ptr<Node>, Ptr<Node>) -> bool + Copy) -> bool = Self::for_each_difference_focused_tree);
rt::forward!(PersistentMap<Variable, Ptr<Node>> as ForEachDifference<Variable, Ptr<Node>, Ptr<Variable>, Ptr<Node>>: for_each_difference(&self, a: Ptr<FocusedTree<Variable, Ptr<Node>>>, b: Ptr<FocusedTree<Variable, Ptr<Node>>>, level_: i32, f: impl Fn(Ptr<Variable>, Ptr<Ptr<Node>>, Ptr<Ptr<Node>>) -> bool + Copy) -> bool = Self::for_each_difference_focused_tree_variable);

pub type ForEachDifferenceClosureNode = ForEachDifferenceClosure<
    Ptr<Node>,
    PersistentMap<Ptr<Node>, FieldOrElementValue>,
    hash<Ptr<Node>>,
    PersistentMapNode,
>;

pub type ForEachDifferenceClosureI32 = ForEachDifferenceClosure<
    i32,
    i32,
    PersistentMapTestForEachDifferenceTestTestBodyBadHash,
    PersistentMapI32<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash>,
>;
