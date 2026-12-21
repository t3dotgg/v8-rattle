// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use std::marker::PhantomData;
use crate::lib::bit::{countr_zero, popcount};
use crate::lib::memory::{New, allocator};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::hashing::hash;
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// A persistent (immutable) Hash Array Mapped Trie (HAMT).
///
/// Characteristics:
/// - Persistent: Insertions return a new tree sharing structure with the
///              old one.
/// - Zone-allocated: Nodes are allocated efficiently in a specific memory zone.
/// - Structure: Uses 5-bit chunks of the hash to index into 32-way Branch nodes.
/// - Compression: Branch nodes use a bitmap to store only present children
///               (dense array).
/// - Collisions: Leaf nodes use a linked list for hash collisions.
///              Note that the collision only happens if 60 bits are the same!
///              (30 bits for 32-bit systems).
///
/// API & Complexity:
///
/// const Value* find(const Key& key) const
/// - Time:  O(log32 N)
/// - Space: O(1)
/// - Description: Returns a pointer to the value associated with the key,
/// or nullptr if the key is not present.
///
/// HAMT insert(Key key, Value value) const
/// - Time:  O(log32 N)
/// - Space: O(log32 N) (Due to path copying)
/// - Description: Returns a new tree with the key inserted.
/// - Note on existing keys: If the key already exists, the value is updated
/// in the new tree. If the new value is identical to the existing value,
/// the operation is a no-op and the existing structure is returned.
///
/// HAMT merge_into(Zone* zone, const HAMT& other, Func&& f) const
/// - Time:  O(N) (worst case; subtrees shared by pointer are skipped)
/// - Space: O(C * log32 N), where C is the number of values changed by 'f'
/// - Description: Returns a new tree where values in 'this' are updated
/// using values from 'other' via the functor 'f'. This operation only
/// affects keys present in 'this' (left join).
/// - Note on sharing: Like insert, merging is copy-on-write. Only nodes on
/// the path to a changed value are copied. If 'f' changes no value, the
/// operation is a no-op and the existing structure is returned.
///
/// HAMT intersect(Zone* zone, const HAMT& other, Func&& f) const
/// - Description: Like merge_into, but drops keys absent from either tree.
///
/// Data Structure Diagram:
///
/// Hash (size_t)
/// +-----+- ... -------+-------+-------+
/// | X X |   ...       | Lvl 1 | Lvl 0 |  <-- 5 bits per level
/// +-----+- ... -------+-------+-------+
/// |   |
/// |   +-> Last 4 bits are unused. After that we consider a hash collision.
/// v
/// [ Branch (Lvl 0, Shift 0)]
/// +---------------------------+
/// | Bitmap: 0..010010 (32bit) |  <-- Indicates which indexes exist
/// +---------------------------+
/// | Children[] (Dense Array)  |
/// | [0]: Node ----------------------> [ Leaf ]
/// | [1]: Node --+             |       +-----------------------+
/// +--------------|------------+       | Key: "A", Value: 1    |
///               |                    | Next: nullptr         |
///               v                    +-----------------------+
///              [ Branch (Lvl 1, Shift 5) ]
///              +-------------------------+
///              | Bitmap: ...             |
///              +-------------------------+
///              | ...                     |
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMT<Key, Value> {
    pub root: HAMTNode<Key, Value>,
    pub _of: PhantomData<(Key, Value)>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HAMTNodeType {
    Leaf,
    Branch,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTNode<Key, Value> {
    pub payload: PointerWithPayload<(), HAMTNodeType, 1>,
    pub _of: PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMTNode<Key, Value> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            payload: PointerWithPayload::with_pointer_and_payload::<rt::c_void>(Ptr::null(), HAMTNodeType::Leaf),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_leaf(leaf: Ptr<HAMTLeaf<Key, Value>>) -> Self {
        Self {
            payload: PointerWithPayload::with_pointer_and_payload::<rt::c_void>(leaf.cast(), HAMTNodeType::Leaf),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_branch(branch: Ptr<HAMTBranch<Key, Value>>) -> Self {
        Self {
            payload: PointerWithPayload::with_pointer_and_payload::<rt::c_void>(branch.cast(), HAMTNodeType::Branch),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.payload.raw() == other.payload.raw() }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.payload.raw() == 0 }

    #[inline]
    // DCHECK_EQ(type(), Leaf);
    pub unsafe fn as_leaf(self) -> Ptr<HAMTLeaf<Key, Value>> {
        self.payload.get_pointer_with_known_payload(HAMTNodeType::Leaf).cast()
    }

    #[inline]
    // DCHECK_EQ(type(), kBranch);
    pub unsafe fn as_branch(self) -> Ptr<HAMTBranch<Key, Value>> {
        self.payload.get_pointer_with_known_payload(HAMTNodeType::Branch).cast()
    }
}

impl HAMTNode<Ptr<ValueNode>, Range> {
    #[inline]
    // DCHECK(!is_null());
    pub unsafe fn type_(self) -> HAMTNodeType { self.payload.get_payload_node_type() }
}

/// Branch nodes contain a bitmap and array of nodes (allocated after the
/// struct). The bitmap indicates which of the kBits of the hashed key is in
/// the array of nodes. The array of nodes is dense (no holes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTBranch<Key, Value> {
    pub bitmap: u32,
    pub children: [HAMTNode<Key, Value>; 0],
    pub _of: PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMTBranch<Key, Value> {
    #[inline]
    pub unsafe fn new(bitmap: u32) -> Self {
        Self { bitmap, children: rt::room::<[HAMTNode<Key, Value>; 0]>(), _of: PhantomData }
    }

    /// Number of nodes in this branch level.
    #[inline]
    pub unsafe fn size(&self) -> i32 { popcount(self.bitmap) }

    #[inline]
    pub unsafe fn has_child_in_bit(&self, bit: i32) -> bool { (self.bitmap & 1u32.wrapping_shl(bit as u32)) != 0 }

    #[inline]
    pub unsafe fn get_index(&self, bit: i32) -> i32 {
        popcount(self.bitmap & 1u32.wrapping_shl(bit as u32).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn get_child(&self, idx: i32) -> HAMTNode<Key, Value> {
        *self.children.p().cast::<HAMTNode<Key, Value>>().offset(idx as isize)
    }

    #[inline]
    pub unsafe fn get_child_mut(&self, idx: i32) -> HAMTNode<Key, Value> {
        *self.children.p().cast::<HAMTNode<Key, Value>>().offset(idx as isize)
    }

    #[inline]
    pub unsafe fn set_child(&self, idx: i32, node: HAMTNode<Key, Value>) {
        *self.children.p().cast::<HAMTNode<Key, Value>>().offset(idx as isize).m() = node;
    }
}

/// Leaf nodes contain a key/value pair.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTLeaf<Key, Value> {
    pub key: Key,
    pub value: Value,
    pub hash: usize,
    /// Chaining for hash collisions.
    pub next: Ptr<HAMTLeaf<Key, Value>>,
}

impl<Key: Copy, Value: Copy> HAMTLeaf<Key, Value> {
    #[inline]
    pub unsafe fn new(key: Key, value: Value, hash: usize, next: Ptr<Self>) -> Self { Self { key, value, hash, next } }
}

/// Iterator for traversing all entries in the HAMT.
///
/// Iteration Strategy:
/// This iterator implements a non-recursive Depth-First Search (DFS)
/// traversal.
/// - It maintains a `stack` of `Branch` nodes representing the path from the
/// root down to the current level.
/// - Each stack entry tracks the current index being visited within that
/// branch's dense child array.
/// - Hash Collisions: When a Leaf is encountered, `current` iterates through
/// the linked list of collisions (if any) before the iterator backtracks
/// to the parent branch to find the next sibling.
///
/// Ordering Note:
/// Iteration order is determined by the hash layout (implementation detail),
/// NOT by insertion order or key sorting. It should be considered
/// unpredictable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTIterator<Key, Value> {
    pub current: Ptr<HAMTLeaf<Key, Value>>,
    pub stack: vector<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorStackEntry<Key, Value> {
    pub node: Ptr<HAMTBranch<Key, Value>>,
    /// Current child index in the dense array.
    pub idx: i32,
    pub _of: PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMTIterator<Key, Value> {
    #[inline]
    pub unsafe fn new(root: HAMTNode<Key, Value>) -> Self
    where
        __split_buffer<IteratorStackEntry<Key, Value>>: rt::Destroy,
        HAMTNode<Key, Value>: Type,
    {
        let this = Self { current: Ptr::null(), stack: vector::new() };
        this.push(root);
        this
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(&self)
    where
        __split_buffer<IteratorStackEntry<Key, Value>>: rt::Destroy,
        HAMTNode<Key, Value>: Type,
    {
        if self.current.is_null() {
            return;
        }
        // Move to next collision in chain.
        if !self.current.next.is_null() {
            self.m().current = self.current.next;
            return;
        }
        // Backtrack up the tree.
        while !self.stack.empty() {
            let entry = self.stack.back_mut();
            entry.m().idx = entry.idx.wrapping_add(1);
            if entry.idx < entry.node.size() {
                // Found a sibling, descend.
                self.push(entry.node.get_child_mut(entry.idx));
                return;
            }
            self.stack.pop_back();
        }
        // Done.
        self.m().current = Ptr::null();
    }

    #[inline]
    pub unsafe fn deref(&self) -> pair<Key, Value> { pair::with_t1(self.current.key, self.current.value) }

    #[inline]
    pub unsafe fn push(&self, mut node: HAMTNode<Key, Value>)
    where
        __split_buffer<IteratorStackEntry<Key, Value>>: rt::Destroy,
        HAMTNode<Key, Value>: Type,
    {
        while !node.is_null() {
            if matches!(<HAMTNode<Key, Value> as Type>::type_(&node), HAMTNodeType::Leaf) {
                self.m().current = node.as_leaf();
                return;
            }
            // DCHECK_EQ(node.type(), kBranch);
            let branch = node.as_branch();
            self.stack.push_back_move(IteratorStackEntry::<Key, Value> { node: branch, idx: 0, _of: PhantomData });
            node = branch.get_child_mut(0);
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.stack.destroy(); }
}

impl<Key: Copy, Value: Copy> rt::Destroy for HAMTIterator<Key, Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut HAMTIterator<Key, Value>) { HAMTIterator::<Key, Value>::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MergeMode {
    LeftJoin,
    Intersect,
}

impl HAMTNodeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw_value_node(number: u8) -> Self {
        if number > Self::Branch as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<Key: Copy, Value: Copy> HAMT<Key, Value> {
    #[inline]
    pub unsafe fn new() -> Self { Self { root: HAMTNode::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn begin(self, ret: Ptr<HAMTIterator<Key, Value>>)
    where
        __split_buffer<IteratorStackEntry<Key, Value>>: rt::Destroy,
        HAMTNode<Key, Value>: Type,
    {
        *ret.m() = HAMTIterator::<Key, Value>::new(self.root);
    }

    #[inline]
    pub unsafe fn end(self, ret: Ptr<HAMTIterator<Key, Value>>)
    where
        __split_buffer<IteratorStackEntry<Key, Value>>: rt::Destroy,
        HAMTNode<Key, Value>: Type,
    {
        *ret.m() = HAMTIterator::<Key, Value>::new(HAMTNode::<Key, Value>::new());
    }

    /// WARNING: This is not symmetrical.
    /// Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    /// resolve the conflict: f(this_value, other_value).
    #[inline]
    pub unsafe fn merge_into<const N: i32>(
        &self,
        zone: Ptr<Zone>,
        other: Self,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> Self
    where
        HAMTNode<Key, Value>: Type,
        Self: MergeCollisionLists<Key, Value, { MergeMode::LeftJoin as i32 }>
            + MergeIntoLeaf<Key, Value, { MergeMode::LeftJoin as i32 }>,
    {
        if self.root.eq(other.root) {
            return *self;
        }
        if self.root.is_null() {
            return *self;
        }
        if other.root.is_null() {
            return *self;
        }
        Self::with_root(self.merge_into_rec::<N>(zone, self.root, other.root, 0, f))
    }

    /// Intersects 'this' and 'other'. Only keys present in both trees are kept,
    /// with their values combined via f(this_value, other_value). Shared subtrees
    /// are reused without calling 'f', so f(v, v) must be v.
    #[inline]
    pub unsafe fn intersect(&self, zone: Ptr<Zone>, other: Self, f: impl Fn(Value, Value) -> Value + Copy) -> Self
    where
        Self: MergeIntoRec<Key, Value>,
    {
        if self.root.eq(other.root) {
            return *self;
        }
        if self.root.is_null() || other.root.is_null() {
            return Self::new();
        }
        Self::with_root(<Self as MergeIntoRec<Key, Value>>::merge_into_rec(self, zone, self.root, other.root, 0, f))
    }

    #[inline]
    pub unsafe fn with_root(root: HAMTNode<Key, Value>) -> Self { Self { root, _of: PhantomData } }

    #[inline]
    pub unsafe fn new_leaf(
        self,
        zone: Ptr<Zone>,
        key: Key,
        value: Value,
        hash: usize,
        next: Ptr<HAMTLeaf<Key, Value>>,
    ) -> Ptr<HAMTLeaf<Key, Value>> {
        zone.make(HAMTLeaf::new(key, value, hash, next))
    }

    #[inline]
    pub unsafe fn new_branch(self, zone: Ptr<Zone>, bitmap: u32, count: i32) -> Ptr<HAMTBranch<Key, Value>> {
        // DCHECK_EQ(count, std::popcount(bitmap));
        let total_bytes: usize = size_of::<HAMTBranch<Key, Value>>()
            .wrapping_add((count as usize).wrapping_mul(size_of::<HAMTNode<Key, Value>>()));
        let branch = zone.allocate(total_bytes);
        rt::new_at(branch.cast::<HAMTBranch<Key, Value>>(), HAMTBranch::<Key, Value>::new(bitmap))
    }

    #[inline]
    pub unsafe fn clone_branch(
        self,
        zone: Ptr<Zone>,
        old_branch: Ptr<HAMTBranch<Key, Value>>,
    ) -> Ptr<HAMTBranch<Key, Value>> {
        let new_branch = self.new_branch(zone, old_branch.bitmap, old_branch.size());
        rt::memcpy(
            new_branch.children.p().cast::<rt::c_void>(),
            old_branch.children.p().cast::<rt::c_void>(),
            (old_branch.size() as usize).wrapping_mul(size_of::<HAMTNode<Key, Value>>()),
        );
        new_branch
    }

    #[inline]
    pub unsafe fn insert_rec<const N: i32>(
        &self,
        zone: Ptr<Zone>,
        node: HAMTNode<Key, Value>,
        key: Ptr<Key>,
        value: Ptr<Value>,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<Key, Value>
    where
        HAMTNode<Key, Value>: Type,
        Self: InsertInLeaf<Key, Value>,
    {
        if node.is_null() {
            return HAMTNode::with_leaf(self.new_leaf(zone, *key, *value, hash, Ptr::null()));
        }
        if matches!(<HAMTNode<Key, Value> as Type>::type_(&node), HAMTNodeType::Leaf) {
            return <Self as InsertInLeaf<Key, Value>>::insert_in_leaf(
                self,
                zone,
                node.as_leaf(),
                key,
                value,
                hash,
                shift,
            );
        }
        // Branch case.
        // DCHECK_EQ(node.type(), kBranch);
        let branch = node.as_branch();
        let bit = hash.wrapping_shr(shift as u32) as i32 & N;
        let idx = branch.get_index(bit);
        if branch.has_child_in_bit(bit) {
            // Child already exits at this bit.
            let existing_child = branch.get_child_mut(idx);
            let new_child = self.insert_rec::<N>(zone, existing_child, key, value, hash, shift.wrapping_add(HAMT_BITS));
            // No change.
            if existing_child.eq(new_child) {
                return HAMTNode::with_branch(branch);
            }
            let copy = self.clone_branch(zone, branch);
            copy.set_child(idx, new_child);
            return HAMTNode::with_branch(copy);
        }
        // New bit. Add a new leaf and insert into a new copy of a branch node.
        let new_child = HAMTNode::with_leaf(self.new_leaf(zone, *key, *value, hash, Ptr::null()));
        let new_map = branch.bitmap | (1 << bit);
        let old_count = branch.size();
        let copy = self.new_branch(zone, new_map, old_count.wrapping_add(1));
        // DCHECK_EQ(std::popcount(new_map), old_count + 1);
        let src = branch.children.p().cast::<HAMTNode<Key, Value>>();
        let dst = copy.children.p().cast::<HAMTNode<Key, Value>>();
        // Memcpy split around idx.
        if idx > 0 {
            rt::memcpy(
                dst.cast::<rt::c_void>(),
                src.cast::<rt::c_void>(),
                (idx as usize).wrapping_mul(size_of::<HAMTNode<Key, Value>>()),
            );
        }
        *dst.offset(idx as isize).m() = new_child;
        if idx < old_count {
            rt::memcpy(
                dst.offset(idx as isize).add(1).cast::<rt::c_void>(),
                src.offset(idx as isize).cast::<rt::c_void>(),
                (old_count.wrapping_sub(idx) as usize).wrapping_mul(size_of::<HAMTNode<Key, Value>>()),
            );
        }
        HAMTNode::with_branch(copy)
    }

    #[inline]
    pub unsafe fn find_helper<const N: i32>(
        self,
        mut node: HAMTNode<Key, Value>,
        key: Ptr<Key>,
        hash: usize,
        mut shift: i32,
    ) -> Ptr<Value>
    where
        HAMTNode<Key, Value>: Type,
        Self: FindInCollisionList<Key, Value>,
    {
        while !node.is_null() {
            if matches!(<HAMTNode<Key, Value> as Type>::type_(&node), HAMTNodeType::Leaf) {
                return <Self as FindInCollisionList<Key, Value>>::find_in_collision_list(&self, node.as_leaf(), *key);
            }
            // DCHECK_EQ(node.type(), kBranch);
            let branch = node.as_branch();
            let bit = hash.wrapping_shr(shift as u32) as i32 & N;
            if !branch.has_child_in_bit(bit) {
                return Ptr::null();
            }
            let idx = branch.get_index(bit);
            node = branch.get_child(idx);
            shift = shift.wrapping_add(HAMT_BITS);
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn has_single_hash(leaf: Ptr<HAMTLeaf<Key, Value>>) -> bool {
        let mut c = leaf.next;
        while !c.is_null() {
            if c.hash != leaf.hash {
                return false;
            }
            c = c.next;
        }
        true
    }

    #[inline]
    pub unsafe fn merge_into_branch<const N: i32>(
        &self,
        zone: Ptr<Zone>,
        branch: Ptr<HAMTBranch<Key, Value>>,
        leaf: Ptr<HAMTLeaf<Key, Value>>,
        shift: i32,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> HAMTNode<Key, Value>
    where
        Self: MergeIntoRec<Key, Value>,
    {
        let bit = leaf.hash.wrapping_shr(shift as u32) as i32 & N;
        if !branch.has_child_in_bit(bit) {
            return if MergeMode::Intersect == MergeMode::LeftJoin {
                HAMTNode::with_branch(branch)
            } else {
                HAMTNode::<Key, Value>::new()
            };
        }
        let idx = branch.get_index(bit);
        let merged = <Self as MergeIntoRec<Key, Value>>::merge_into_rec(
            self,
            zone,
            branch.get_child_mut(idx),
            HAMTNode::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn merge_into_branch_left_join_zone<const N: i32>(
        &self,
        zone: Ptr<Zone>,
        branch: Ptr<HAMTBranch<Key, Value>>,
        leaf: Ptr<HAMTLeaf<Key, Value>>,
        shift: i32,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> HAMTNode<Key, Value>
    where
        HAMTNode<Key, Value>: Type,
        Self: MergeCollisionLists<Key, Value, { MergeMode::LeftJoin as i32 }>
            + MergeIntoLeaf<Key, Value, { MergeMode::LeftJoin as i32 }>,
    {
        let bit = leaf.hash.wrapping_shr(shift as u32) as i32 & N;
        if !branch.has_child_in_bit(bit) {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin {
                HAMTNode::with_branch(branch)
            } else {
                HAMTNode::<Key, Value>::new()
            };
        }
        let idx = branch.get_index(bit);
        let merged = self.merge_into_rec::<N>(
            zone,
            branch.get_child_mut(idx),
            HAMTNode::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        if branch.get_child_mut(idx).eq(merged) {
            return HAMTNode::with_branch(branch);
        }
        let new_branch = self.clone_branch(zone, branch);
        new_branch.set_child(idx, merged);
        HAMTNode::with_branch(new_branch)
    }

    #[inline]
    pub unsafe fn merge_into_rec<const N: i32>(
        &self,
        zone: Ptr<Zone>,
        a: HAMTNode<Key, Value>,
        b: HAMTNode<Key, Value>,
        shift: i32,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> HAMTNode<Key, Value>
    where
        HAMTNode<Key, Value>: Type,
        Self: MergeCollisionLists<Key, Value, { MergeMode::LeftJoin as i32 }>
            + MergeIntoLeaf<Key, Value, { MergeMode::LeftJoin as i32 }>,
    {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin { a } else { HAMTNode::<Key, Value>::new() };
        }
        if matches!(<HAMTNode<Key, Value> as Type>::type_(&a), HAMTNodeType::Leaf)
            && matches!(<HAMTNode<Key, Value> as Type>::type_(&b), HAMTNodeType::Leaf)
        {
            return HAMTNode::with_leaf(
                <Self as MergeCollisionLists<Key, Value, { MergeMode::LeftJoin as i32 }>>::merge_collision_lists(
                    self,
                    zone,
                    a.as_leaf(),
                    b.as_leaf(),
                    f,
                ),
            );
        }
        if matches!(<HAMTNode<Key, Value> as Type>::type_(&a), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(
                <Self as MergeIntoLeaf<Key, Value, { MergeMode::LeftJoin as i32 }>>::merge_into_leaf(
                    self,
                    zone,
                    a.as_leaf(),
                    b.as_branch(),
                    shift,
                    f,
                ),
            );
        }
        if matches!(<HAMTNode<Key, Value> as Type>::type_(&b), HAMTNodeType::Leaf) {
            return self.merge_into_branch_left_join_zone::<N>(zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = br_a.bitmap & br_b.bitmap;
        let mut res: Ptr<HAMTBranch<Key, Value>> = Ptr::null();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero(bits);
                let idx = br_a.get_index(bit);
                let old_child = br_a.get_child_mut(idx);
                let child = self.merge_into_rec::<N>(
                    zone,
                    old_child,
                    br_b.get_child_mut(br_b.get_index(bit)),
                    shift.wrapping_add(HAMT_BITS),
                    f,
                );
                if child.eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = self.clone_branch(zone, br_a);
                }
                res.set_child(idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMTNode::with_branch(res) }
    }
}

impl HAMT<Ptr<ValueNode>, Range> {
    #[inline]
    pub unsafe fn insert(&self, zone: Ptr<Zone>, key: Ptr<ValueNode>, value: Range) -> Self {
        let hash = rt::zeroed!(hash<Ptr<ValueNode>>).call_2(key);
        Self::with_root(self.insert_rec::<{ Self::MASK }>(zone, self.root, key.p(), value.p(), hash, 0))
    }

    #[inline]
    pub unsafe fn find(&self, key: Ptr<Ptr<ValueNode>>) -> Ptr<Range> {
        let hash = rt::zeroed!(hash<Ptr<ValueNode>>).call_2(*key);
        self.find_helper::<{ Self::MASK }>(self.root, key, hash, 0)
    }

    pub const WIDTH: i32 = 1 << HAMT_BITS;

    pub const MASK: i32 = Self::WIDTH - 1;

    /// Max shift done by the last level (max tree height).
    pub const MAX_SHIFT: i32 = (size_of::<usize>() as i32).wrapping_mul(8).wrapping_sub(HAMT_BITS);

    #[inline]
    pub unsafe fn insert_in_collision_list_rec(
        &self,
        zone: Ptr<Zone>,
        leaf: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        key: Ptr<Ptr<ValueNode>>,
        value: Ptr<Range>,
        hash: usize,
    ) -> Ptr<HAMTLeaf<Ptr<ValueNode>, Range>> {
        if leaf.is_null() {
            return self.new_leaf(zone, *key, *value, hash, Ptr::null());
        }
        if leaf.key == *key {
            if leaf.value.eq(*value) {
                return leaf;
            }
            return self.new_leaf(zone, *key, *value, hash, leaf.next);
        }
        let new_next = self.insert_in_collision_list_rec(zone, leaf.next, key, value, hash);
        if new_next == leaf.next {
            return leaf;
        }
        self.new_leaf(zone, leaf.key, leaf.value, leaf.hash, new_next)
    }

    #[inline]
    pub unsafe fn insert_in_leaf(
        &self,
        zone: Ptr<Zone>,
        leaf: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        key: Ptr<Ptr<ValueNode>>,
        value: Ptr<Range>,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<Ptr<ValueNode>, Range> {
        // Same key.
        if leaf.key == *key {
            if leaf.value.eq(*value) {
                return HAMTNode::with_leaf(leaf);
            }
            return HAMTNode::with_leaf(self.new_leaf(zone, *key, *value, hash, leaf.next));
        }
        // Hash collision or max depth.
        if leaf.hash == hash || shift > Self::MAX_SHIFT {
            return HAMTNode::with_leaf(self.insert_in_collision_list_rec(zone, leaf, key, value, hash));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit = leaf.hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        let new_bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf = self.new_leaf(zone, *key, *value, hash, Ptr::null());
            let bitmap: u32 = (1 << old_bit) | (1 << new_bit);
            let branch = self.new_branch(zone, bitmap, 2);
            branch.set_child(
                0,
                HAMTNode::<Ptr<ValueNode>, Range>::with_leaf(if old_bit < new_bit { leaf } else { new_leaf }),
            );
            branch.set_child(
                1,
                HAMTNode::<Ptr<ValueNode>, Range>::with_leaf(if old_bit < new_bit { new_leaf } else { leaf }),
            );
            return HAMTNode::with_branch(branch);
        }
        // Bitmaps are the same. Recurse.
        let child =
            self.insert_rec::<{ Self::MASK }>(zone, HAMTNode::with_leaf(leaf), key, value, hash, shift + HAMT_BITS);
        let branch = self.new_branch(zone, 1 << old_bit, 1);
        branch.set_child(0, child);
        HAMTNode::with_branch(branch)
    }

    #[inline]
    pub unsafe fn find_in_collision_list(
        self,
        list: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        key: Ptr<ValueNode>,
    ) -> Ptr<Range> {
        let mut cur = list;
        while !cur.is_null() {
            if cur.key == key {
                return cur.value.p();
            }
            cur = cur.next;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn merge_into_rec_value_node(
        &self,
        zone: Ptr<Zone>,
        a: HAMTNode<Ptr<ValueNode>, Range>,
        b: HAMTNode<Ptr<ValueNode>, Range>,
        shift: i32,
        f: impl Fn(Range, Range) -> Range + Copy,
    ) -> HAMTNode<Ptr<ValueNode>, Range> {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::Intersect == MergeMode::LeftJoin {
                a
            } else {
                HAMTNode::<Ptr<ValueNode>, Range>::new()
            };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(self.merge_collision_lists::<{ MergeMode::Intersect as i32 }>(
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(self.merge_into_leaf::<{ MergeMode::Intersect as i32 }>(
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return self.merge_into_branch::<{ Self::MASK }>(zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = br_a.bitmap & br_b.bitmap;
        rt::local!(new_children, [HAMTNode<Ptr<ValueNode>, Range>; Self::WIDTH as usize]);
        rt::construct_array(new_children.cast::<HAMTNode<Ptr<ValueNode>, Range>>(), rt::len(new_children), |e_1| {
            *e_1.m() = HAMTNode::<Ptr<ValueNode>, Range>::new()
        });
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a = shared_bits == br_a.bitmap;
        let mut same_as_b = shared_bits == br_b.bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero(bits);
            let child_a = br_a.get_child_mut(br_a.get_index(bit));
            let child_b = br_b.get_child_mut(br_b.get_index(bit));
            let child = self.merge_into_rec_value_node(zone, child_a, child_b, shift.wrapping_add(HAMT_BITS), f);
            same_as_a &= child.eq(child_a);
            same_as_b &= child.eq(child_b);
            if !child.is_null() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *new_children.cast::<HAMTNode<Ptr<ValueNode>, Range>>().offset(new_count as isize).m() = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMTNode::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1
            && matches!(new_children[0].type_(), HAMTNodeType::Leaf)
            && Self::has_single_hash(new_children[0].as_leaf())
        {
            return new_children[0];
        }
        let res = self.new_branch(zone, new_bitmap, new_count);
        rt::memcpy(
            res.children.p().cast::<rt::c_void>(),
            new_children.cast::<rt::c_void>(),
            (new_count as usize).wrapping_mul(size_of::<HAMTNode<Ptr<ValueNode>, Range>>()),
        );
        HAMTNode::with_branch(res)
    }
}

/// Each level uses 5 bits from the hash.
pub const HAMT_BITS: i32 = 5;

impl MergeMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::LeftJoin as i32 || number > Self::Intersect as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HAMT<i32, i32> {
    /// Merges list2 into list1, i.e. keys that are only in list2 are dropped.
    /// A leaf is only reallocated if its value, or the value of a leaf behind it
    /// in the chain, actually changes.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_collision_lists<const MODE: i32>(
        &self,
        zone: Ptr<Zone>,
        list1: Ptr<HAMTLeaf<i32, i32>>,
        list2: Ptr<HAMTLeaf<i32, i32>>,
        f: impl Fn(i32, i32) -> i32 + Copy,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        if list1.is_null() {
            return Ptr::null();
        }
        let new_next = self.merge_collision_lists::<MODE>(zone, list1.next, list2, f);
        let value = self.find_in_collision_list(list2, list1.key);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { f(list1.value, *value) } else { list1.value };
        if new_next == list1.next && merged == list1.value {
            return list1;
        }
        self.new_leaf(zone, list1.key, merged, list1.hash, new_next)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_collision_lists_fn<const MODE: i32>(
        &self,
        zone: Ptr<Zone>,
        list1: Ptr<HAMTLeaf<i32, i32>>,
        list2: Ptr<HAMTLeaf<i32, i32>>,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        if list1.is_null() {
            return Ptr::null();
        }
        let new_next = self.merge_collision_lists_fn::<MODE>(zone, list1.next, list2, f);
        let value = self.find_in_collision_list(list2, list1.key);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)(list1.value, *value) } else { list1.value };
        if new_next == list1.next && merged == list1.value {
            return list1;
        }
        self.new_leaf(zone, list1.key, merged, list1.hash, new_next)
    }

    /// Merges the entries of branch into the collision chain list. Leaves are
    /// reused unless their value changes.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_leaf<const MODE: i32>(
        &self,
        zone: Ptr<Zone>,
        list: Ptr<HAMTLeaf<i32, i32>>,
        branch: Ptr<HAMTBranch<i32, i32>>,
        shift: i32,
        f: impl Fn(i32, i32) -> i32 + Copy,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        if list.is_null() {
            return Ptr::null();
        }
        let new_next = self.merge_into_leaf::<MODE>(zone, list.next, branch, shift, f);
        let value = self.find_helper::<{ HAMT::<i32, i32>::MASK }>(
            HAMTNode::with_branch(branch),
            list.key.p(),
            list.hash,
            shift,
        );
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { f(list.value, *value) } else { list.value };
        if new_next == list.next && merged == list.value {
            return list;
        }
        self.new_leaf(zone, list.key, merged, list.hash, new_next)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_leaf_fn<const MODE: i32>(
        &self,
        zone: Ptr<Zone>,
        list: Ptr<HAMTLeaf<i32, i32>>,
        branch: Ptr<HAMTBranch<i32, i32>>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        if list.is_null() {
            return Ptr::null();
        }
        let new_next = self.merge_into_leaf_fn::<MODE>(zone, list.next, branch, shift, f);
        let value = self.find_helper::<{ HAMT::<i32, i32>::MASK }>(
            HAMTNode::with_branch(branch),
            list.key.p(),
            list.hash,
            shift,
        );
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)(list.value, *value) } else { list.value };
        if new_next == list.next && merged == list.value {
            return list;
        }
        self.new_leaf(zone, list.key, merged, list.hash, new_next)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_rec_zone(
        &self,
        zone: Ptr<Zone>,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: impl Fn(i32, i32) -> i32 + Copy,
    ) -> HAMTNode<i32, i32> {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::Intersect == MergeMode::LeftJoin { a } else { HAMTNode::<i32, i32>::new() };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(self.merge_collision_lists::<{ MergeMode::Intersect as i32 }>(
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(self.merge_into_leaf::<{ MergeMode::Intersect as i32 }>(
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return self.merge_into_branch::<{ HAMT::<i32, i32>::MASK }>(zone, a.as_branch(), b.as_leaf(), shift, f);
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = br_a.bitmap & br_b.bitmap;
        rt::local!(new_children, [HAMTNode<i32, i32>; HAMT::<i32, i32>::WIDTH as usize]);
        rt::construct_array(new_children.cast::<HAMTNode<i32, i32>>(), rt::len(new_children), |e_1| {
            *e_1.m() = HAMTNode::<i32, i32>::new()
        });
        let mut new_bitmap: u32 = 0;
        let mut new_count: i32 = 0;
        let mut same_as_a = shared_bits == br_a.bitmap;
        let mut same_as_b = shared_bits == br_b.bitmap;
        let mut bits = shared_bits;
        while bits != 0 {
            let bit = countr_zero(bits);
            let child_a = br_a.get_child_mut(br_a.get_index(bit));
            let child_b = br_b.get_child_mut(br_b.get_index(bit));
            let child = self.merge_into_rec_zone(zone, child_a, child_b, shift.wrapping_add(HAMT_BITS), f);
            same_as_a &= child.eq(child_a);
            same_as_b &= child.eq(child_b);
            if !child.is_null() {
                new_bitmap |= 1u32.wrapping_shl(bit as u32);
                *new_children.cast::<HAMTNode<i32, i32>>().offset(new_count as isize).m() = child;
                new_count = new_count.wrapping_add(1);
            }
            bits &= bits.wrapping_sub(1);
        }
        if new_count == 0 {
            return HAMTNode::new();
        }
        if same_as_a {
            return a;
        }
        if same_as_b {
            return b;
        }
        if new_count == 1
            && matches!(new_children[0].type_(), HAMTNodeType::Leaf)
            && Self::has_single_hash(new_children[0].as_leaf())
        {
            return new_children[0];
        }
        let res = self.new_branch(zone, new_bitmap, new_count);
        rt::memcpy(
            res.children.p().cast::<rt::c_void>(),
            new_children.cast::<rt::c_void>(),
            (new_count as usize).wrapping_mul(size_of::<HAMTNode<i32, i32>>()),
        );
        HAMTNode::with_branch(res)
    }
}

impl HAMT<Ptr<ValueNode>, Range> {
    #[inline]
    pub unsafe fn merge_collision_lists<const MODE: i32>(
        &self,
        zone: Ptr<Zone>,
        list1: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        list2: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        f: impl Fn(Range, Range) -> Range + Copy,
    ) -> Ptr<HAMTLeaf<Ptr<ValueNode>, Range>> {
        if list1.is_null() {
            return Ptr::null();
        }
        let new_next = self.merge_collision_lists::<MODE>(zone, list1.next, list2, f);
        let value = self.find_in_collision_list(list2, list1.key);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: Range = if !value.is_null() { f(list1.value, *value) } else { list1.value };
        if new_next == list1.next && merged.eq(list1.value) {
            return list1;
        }
        self.new_leaf(zone, list1.key, merged, list1.hash, new_next)
    }

    #[inline]
    pub unsafe fn merge_into_leaf<const MODE: i32>(
        &self,
        zone: Ptr<Zone>,
        list: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        branch: Ptr<HAMTBranch<Ptr<ValueNode>, Range>>,
        shift: i32,
        f: impl Fn(Range, Range) -> Range + Copy,
    ) -> Ptr<HAMTLeaf<Ptr<ValueNode>, Range>> {
        if list.is_null() {
            return Ptr::null();
        }
        let new_next = self.merge_into_leaf::<MODE>(zone, list.next, branch, shift, f);
        let value = self.find_helper::<{ HAMT::<Ptr<ValueNode>, Range>::MASK }>(
            HAMTNode::with_branch(branch),
            list.key.p(),
            list.hash,
            shift,
        );
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: Range = if !value.is_null() { f(list.value, *value) } else { list.value };
        if new_next == list.next && merged.eq(list.value) {
            return list;
        }
        self.new_leaf(zone, list.key, merged, list.hash, new_next)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HAMTNode<i32, i32> as Type: type_(self) -> HAMTNodeType = Self::type_);
rt::forward!(HAMTNode<Ptr<ValueNode>, Range> as Type: type_(self) -> HAMTNodeType = Self::type_);

impl<Key: Copy, Value: Copy> New for HAMT<Key, Value> {
    #[inline(always)]
    unsafe fn new() -> Self { HAMT::<Key, Value>::new() }
}

pub trait MergeIntoRec<Key, Value>: Sized {
    unsafe fn merge_into_rec(
        &self,
        zone: Ptr<Zone>,
        a: HAMTNode<Key, Value>,
        b: HAMTNode<Key, Value>,
        shift: i32,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> HAMTNode<Key, Value>;
}

pub trait Type: Sized {
    unsafe fn type_(&self) -> HAMTNodeType;
}

#[cfg(feature = "unittests")]
rt::forward!(HAMT<i32, i32> as InsertInLeaf<i32, i32>: insert_in_leaf(&self, zone: Ptr<Zone>, leaf: Ptr<HAMTLeaf<i32, i32>>, key: Ptr<i32>, value: Ptr<i32>, hash: usize, shift: i32) -> HAMTNode<i32, i32> = Self::insert_in_leaf);
rt::forward!(HAMT<Ptr<ValueNode>, Range> as InsertInLeaf<Ptr<ValueNode>, Range>: insert_in_leaf(&self, zone: Ptr<Zone>, leaf: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>, key: Ptr<Ptr<ValueNode>>, value: Ptr<Range>, hash: usize, shift: i32) -> HAMTNode<Ptr<ValueNode>, Range> = Self::insert_in_leaf);

pub trait InsertInLeaf<Key, Value>: Sized {
    unsafe fn insert_in_leaf(
        &self,
        zone: Ptr<Zone>,
        leaf: Ptr<HAMTLeaf<Key, Value>>,
        key: Ptr<Key>,
        value: Ptr<Value>,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<Key, Value>;
}

pub trait FindInCollisionList<Key, Value>: Sized {
    unsafe fn find_in_collision_list(&self, list: Ptr<HAMTLeaf<Key, Value>>, key: Key) -> Ptr<Value>;
}

#[cfg(feature = "unittests")]
rt::forward!(HAMT<i32, i32> as FindInCollisionList<i32, i32>: find_in_collision_list(self, list: Ptr<HAMTLeaf<i32, i32>>, key: i32) -> Ptr<i32> = Self::find_in_collision_list);
rt::forward!(HAMT<Ptr<ValueNode>, Range> as FindInCollisionList<Ptr<ValueNode>, Range>: find_in_collision_list(self, list: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>, key: Ptr<ValueNode>) -> Ptr<Range> = Self::find_in_collision_list);

#[cfg(feature = "unittests")]
impl<const MODE: i32> MergeCollisionLists<i32, i32, MODE> for HAMT<i32, i32> {
    #[inline(always)]
    unsafe fn merge_collision_lists(
        &self,
        zone: Ptr<Zone>,
        list1: Ptr<HAMTLeaf<i32, i32>>,
        list2: Ptr<HAMTLeaf<i32, i32>>,
        f: impl Fn(i32, i32) -> i32 + Copy,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        HAMT::<i32, i32>::merge_collision_lists::<MODE>(self, zone, list1, list2, f)
    }
}

impl<const MODE: i32> MergeCollisionLists<Ptr<ValueNode>, Range, MODE> for HAMT<Ptr<ValueNode>, Range> {
    #[inline(always)]
    unsafe fn merge_collision_lists(
        &self,
        zone: Ptr<Zone>,
        list1: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        list2: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        f: impl Fn(Range, Range) -> Range + Copy,
    ) -> Ptr<HAMTLeaf<Ptr<ValueNode>, Range>> {
        HAMT::<Ptr<ValueNode>, Range>::merge_collision_lists::<MODE>(self, zone, list1, list2, f)
    }
}

#[cfg(feature = "unittests")]
impl<const MODE: i32> MergeIntoLeaf<i32, i32, MODE> for HAMT<i32, i32> {
    #[inline(always)]
    unsafe fn merge_into_leaf(
        &self,
        zone: Ptr<Zone>,
        list: Ptr<HAMTLeaf<i32, i32>>,
        branch: Ptr<HAMTBranch<i32, i32>>,
        shift: i32,
        f: impl Fn(i32, i32) -> i32 + Copy,
    ) -> Ptr<HAMTLeaf<i32, i32>> {
        HAMT::<i32, i32>::merge_into_leaf::<MODE>(self, zone, list, branch, shift, f)
    }
}

impl<const MODE: i32> MergeIntoLeaf<Ptr<ValueNode>, Range, MODE> for HAMT<Ptr<ValueNode>, Range> {
    #[inline(always)]
    unsafe fn merge_into_leaf(
        &self,
        zone: Ptr<Zone>,
        list: Ptr<HAMTLeaf<Ptr<ValueNode>, Range>>,
        branch: Ptr<HAMTBranch<Ptr<ValueNode>, Range>>,
        shift: i32,
        f: impl Fn(Range, Range) -> Range + Copy,
    ) -> Ptr<HAMTLeaf<Ptr<ValueNode>, Range>> {
        HAMT::<Ptr<ValueNode>, Range>::merge_into_leaf::<MODE>(self, zone, list, branch, shift, f)
    }
}

pub trait MergeCollisionLists<Key, Value, const MODE: i32>: Sized {
    unsafe fn merge_collision_lists(
        &self,
        zone: Ptr<Zone>,
        list1: Ptr<HAMTLeaf<Key, Value>>,
        list2: Ptr<HAMTLeaf<Key, Value>>,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> Ptr<HAMTLeaf<Key, Value>>;
}

pub trait MergeIntoLeaf<Key, Value, const MODE: i32>: Sized {
    unsafe fn merge_into_leaf(
        &self,
        zone: Ptr<Zone>,
        list: Ptr<HAMTLeaf<Key, Value>>,
        branch: Ptr<HAMTBranch<Key, Value>>,
        shift: i32,
        f: impl Fn(Value, Value) -> Value + Copy,
    ) -> Ptr<HAMTLeaf<Key, Value>>;
}

#[cfg(feature = "unittests")]
impl MergeIntoRec<i32, i32> for HAMT<i32, i32> {
    #[inline(always)]
    unsafe fn merge_into_rec(
        &self,
        zone: Ptr<Zone>,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: impl Fn(i32, i32) -> i32 + Copy,
    ) -> HAMTNode<i32, i32> {
        HAMT::<i32, i32>::merge_into_rec_zone(self, zone, a, b, shift, f)
    }
}

rt::forward!(HAMT<Ptr<ValueNode>, Range> as MergeIntoRec<Ptr<ValueNode>, Range>: merge_into_rec(&self, zone: Ptr<Zone>, a: HAMTNode<Ptr<ValueNode>, Range>, b: HAMTNode<Ptr<ValueNode>, Range>, shift: i32, f: impl Fn(Range, Range) -> Range + Copy) -> HAMTNode<Ptr<ValueNode>, Range> = Self::merge_into_rec_value_node);
